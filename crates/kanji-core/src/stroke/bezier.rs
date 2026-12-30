use crate::model::StrokeData;
use kurbo::{CubicBez, ParamCurve, ParamCurveArclen, ParamCurveDeriv, Point};

/// Shape classification for specialized KanjiVG stroke grading geometry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrokeShapeClass {
    /// Very short strokes, dots, ten, dakuten (`L_ref < 0.14`).
    Dot,
    /// Small closed or near-closed circles such as handakuten `゜`.
    ClosedLoop,
    /// Long looping/self-intersecting curves such as `あ`, `ぬ`, `め`, `を`, `ね`, `れ`, `わ`, `む`, `す`.
    LoopingCurve,
    /// Standard kanji/kana stroke.
    Standard,
}

/// Uniformly arc-length resampled stroke in normalized `[0.0, 1.0]^2` canvas space.
#[derive(Debug, Clone)]
pub struct ResampledStroke {
    pub points: Vec<[f32; 2]>,
    pub tangents: Vec<[f32; 2]>,
    pub arc_length: f32,
    pub min_xy: [f32; 2],
    pub max_xy: [f32; 2],
    pub centroid: [f32; 2],
    pub shape_class: StrokeShapeClass,
}

impl ResampledStroke {
    pub fn bbox_span(&self) -> f32 {
        let w = self.max_xy[0] - self.min_xy[0];
        let h = self.max_xy[1] - self.min_xy[1];
        w.max(h)
    }

    pub fn reversed(&self) -> Self {
        let mut points = self.points.clone();
        points.reverse();
        let tangents = compute_tangents(&points);
        Self {
            points,
            tangents,
            arc_length: self.arc_length,
            min_xy: self.min_xy,
            max_xy: self.max_xy,
            centroid: self.centroid,
            shape_class: self.shape_class,
        }
    }

    /// Centers and aspect-ratio-preservingly scales points into a unit square,
    /// guarding thin strokes (`一`, `丨`) with a minimum span of `0.20` so noise doesn't amplify.
    pub fn normalized_shape(&self) -> Vec<[f32; 2]> {
        let span = self.bbox_span().max(0.20);
        let cx = (self.min_xy[0] + self.max_xy[0]) * 0.5;
        let cy = (self.min_xy[1] + self.max_xy[1]) * 0.5;
        self.points
            .iter()
            .map(|p| [(p[0] - cx) / span, (p[1] - cy) / span])
            .collect()
    }

    /// Cumulative signed turning angle in radians (used to validate loop chirality in `あ`/`ぬ`/`を`).
    pub fn signed_turning_angle(&self) -> f32 {
        if self.tangents.len() < 2 {
            return 0.0;
        }
        let mut total = 0.0f32;
        for w in self.tangents.windows(2) {
            let [ax, ay] = w[0];
            let [bx, by] = w[1];
            let cross = ax * by - ay * bx;
            let dot = ax * bx + ay * by;
            total += cross.atan2(dot);
        }
        total
    }
}

pub fn dist(a: [f32; 2], b: [f32; 2]) -> f32 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    (dx * dx + dy * dy).sqrt()
}

pub fn dot(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

fn compute_stats(points: &[[f32; 2]]) -> ([f32; 2], [f32; 2], [f32; 2]) {
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    let mut sx = 0.0f32;
    let mut sy = 0.0f32;
    for &p in points {
        min_x = min_x.min(p[0]);
        min_y = min_y.min(p[1]);
        max_x = max_x.max(p[0]);
        max_y = max_y.max(p[1]);
        sx += p[0];
        sy += p[1];
    }
    let n = points.len().max(1) as f32;
    ([min_x, min_y], [max_x, max_y], [sx / n, sy / n])
}

fn compute_tangents(points: &[[f32; 2]]) -> Vec<[f32; 2]> {
    if points.len() < 2 {
        return Vec::new();
    }
    let mut tangents = Vec::with_capacity(points.len() - 1);
    for w in points.windows(2) {
        let dx = w[1][0] - w[0][0];
        let dy = w[1][1] - w[0][1];
        let len = (dx * dx + dy * dy).sqrt();
        if len > 1e-6 {
            tangents.push([dx / len, dy / len]);
        } else {
            tangents.push([0.0, 0.0]);
        }
    }
    tangents
}

pub fn classify_shape(arc_length: f32, start: [f32; 2], end: [f32; 2]) -> StrokeShapeClass {
    let endpoint_gap = dist(start, end);
    if (0.08..0.30).contains(&arc_length) && endpoint_gap < 0.35 * arc_length {
        StrokeShapeClass::ClosedLoop
    } else if arc_length < 0.14 {
        StrokeShapeClass::Dot
    } else if endpoint_gap < 0.45 * arc_length {
        StrokeShapeClass::LoopingCurve
    } else {
        StrokeShapeClass::Standard
    }
}

/// Resamples a canonical KanjiVG stroke into `sample_count` uniformly arc-length-spaced points.
pub fn resample_stroke(stroke: &StrokeData, sample_count: usize) -> ResampledStroke {
    let sample_count = sample_count.max(8);
    let cubics: Vec<CubicBez> = stroke
        .segments
        .iter()
        .map(|s| {
            let (p0, p1, p2, p3) = s.to_norm();
            CubicBez::new(
                Point::new(p0[0] as f64, p0[1] as f64),
                Point::new(p1[0] as f64, p1[1] as f64),
                Point::new(p2[0] as f64, p2[1] as f64),
                Point::new(p3[0] as f64, p3[1] as f64),
            )
        })
        .collect();

    if cubics.is_empty() {
        let p = stroke.start_hint_norm();
        return ResampledStroke {
            points: vec![p; sample_count],
            tangents: vec![[0.0, 0.0]; sample_count - 1],
            arc_length: 0.0,
            min_xy: p,
            max_xy: p,
            centroid: p,
            shape_class: StrokeShapeClass::Dot,
        };
    }

    let mut seg_lengths = Vec::with_capacity(cubics.len());
    let mut cumulative = Vec::with_capacity(cubics.len());
    let mut total_len = 0.0f64;
    for c in &cubics {
        let len = c.arclen(1e-3);
        seg_lengths.push(len);
        total_len += len;
        cumulative.push(total_len);
    }

    if total_len < 1e-6 {
        let p = [cubics[0].p0.x as f32, cubics[0].p0.y as f32];
        return ResampledStroke {
            points: vec![p; sample_count],
            tangents: vec![[0.0, 0.0]; sample_count - 1],
            arc_length: 0.0,
            min_xy: p,
            max_xy: p,
            centroid: p,
            shape_class: StrokeShapeClass::Dot,
        };
    }

    let mut points = Vec::with_capacity(sample_count);
    let mut analytic_tangents = Vec::with_capacity(sample_count - 1);
    let mut seg_idx = 0usize;

    for i in 0..sample_count {
        let target_s = total_len * (i as f64) / ((sample_count - 1) as f64);
        while seg_idx + 1 < cubics.len() && target_s > cumulative[seg_idx] {
            seg_idx += 1;
        }
        let seg_start = if seg_idx == 0 {
            0.0
        } else {
            cumulative[seg_idx - 1]
        };
        let local_s = (target_s - seg_start).clamp(0.0, seg_lengths[seg_idx]);
        let t = if seg_lengths[seg_idx] > 1e-6 {
            cubics[seg_idx].inv_arclen(local_s, 1e-3).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let pt = cubics[seg_idx].eval(t);
        points.push([pt.x as f32, pt.y as f32]);
        if i + 1 < sample_count {
            let d = cubics[seg_idx].deriv().eval(t);
            let mag = (d.x * d.x + d.y * d.y).sqrt();
            if mag > 1e-6 {
                analytic_tangents.push([(d.x / mag) as f32, (d.y / mag) as f32]);
            } else {
                analytic_tangents.push([0.0, 0.0]);
            }
        }
    }

    // Use finite-difference tangents when analytic derivative hit a zero-speed cusp.
    let fd_tangents = compute_tangents(&points);
    for (at, ft) in analytic_tangents.iter_mut().zip(fd_tangents.iter()) {
        if at[0] == 0.0 && at[1] == 0.0 {
            *at = *ft;
        }
    }

    let (min_xy, max_xy, centroid) = compute_stats(&points);
    let shape_class = classify_shape(
        total_len as f32,
        points[0],
        points[points.len() - 1],
    );

    ResampledStroke {
        points,
        tangents: analytic_tangents,
        arc_length: total_len as f32,
        min_xy,
        max_xy,
        centroid,
        shape_class,
    }
}

/// Filters pointer jitter (< 0.004) and resamples a raw user polyline uniformly by arc length.
pub fn resample_user_polyline(raw: &[[f32; 2]], sample_count: usize) -> Option<ResampledStroke> {
    if raw.is_empty() {
        return None;
    }
    let sample_count = sample_count.max(8);

    // Start from the first finite coordinate so a glitchy NaN start point cannot poison the whole stroke.
    let first_idx = raw
        .iter()
        .position(|p| p[0].is_finite() && p[1].is_finite())?;
    let mut cleaned: Vec<[f32; 2]> = Vec::with_capacity(raw.len() - first_idx);
    cleaned.push(raw[first_idx]);
    for &pt in &raw[first_idx + 1..] {
        if !pt[0].is_finite() || !pt[1].is_finite() {
            continue;
        }
        if dist(*cleaned.last().unwrap(), pt) >= 0.004 {
            cleaned.push(pt);
        }
    }
    if let Some(&last) = raw.last() {
        if last[0].is_finite()
            && last[1].is_finite()
            && dist(*cleaned.last().unwrap(), last) > 1e-5
        {
            cleaned.push(last);
        }
    }

    // Compute cumulative arc length.
    let mut cumulative = Vec::with_capacity(cleaned.len());
    cumulative.push(0.0f32);
    let mut total_len = 0.0f32;
    for w in cleaned.windows(2) {
        total_len += dist(w[0], w[1]);
        cumulative.push(total_len);
    }

    if total_len < 1e-4 {
        // Pure tap/dot at a single coordinate.
        let p = cleaned[0];
        let (min_xy, max_xy, centroid) = (p, p, p);
        return Some(ResampledStroke {
            points: vec![p; sample_count],
            tangents: vec![[0.0, 0.0]; sample_count - 1],
            arc_length: 0.0,
            min_xy,
            max_xy,
            centroid,
            shape_class: StrokeShapeClass::Dot,
        });
    }

    let mut points = Vec::with_capacity(sample_count);
    let mut seg = 0usize;
    for i in 0..sample_count {
        let target = total_len * (i as f32) / ((sample_count - 1) as f32);
        while seg + 2 < cleaned.len() && target > cumulative[seg + 1] {
            seg += 1;
        }
        let s0 = cumulative[seg];
        let s1 = cumulative[seg + 1];
        let t = if s1 - s0 > 1e-6 {
            ((target - s0) / (s1 - s0)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let a = cleaned[seg];
        let b = cleaned[seg + 1];
        points.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
    }

    let tangents = compute_tangents(&points);
    let (min_xy, max_xy, centroid) = compute_stats(&points);
    let shape_class = classify_shape(total_len, points[0], points[points.len() - 1]);

    Some(ResampledStroke {
        points,
        tangents,
        arc_length: total_len,
        min_xy,
        max_xy,
        centroid,
        shape_class,
    })
}

/// Computes the Discrete Fréchet distance between two normalized point sequences.
pub fn discrete_frechet(a: &[[f32; 2]], b: &[[f32; 2]]) -> f32 {
    let n = a.len();
    let m = b.len();
    if n == 0 || m == 0 {
        return f32::INFINITY;
    }
    let mut prev = vec![0.0f32; m];
    let mut curr = vec![0.0f32; m];
    for (i, &ai) in a.iter().enumerate() {
        for (j, &bj) in b.iter().enumerate() {
            let d = dist(ai, bj);
            curr[j] = if i == 0 && j == 0 {
                d
            } else if i == 0 {
                prev_or(&curr, j - 1).max(d)
            } else if j == 0 {
                prev[0].max(d)
            } else {
                prev[j].min(prev[j - 1]).min(curr[j - 1]).max(d)
            };
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[m - 1]
}

#[inline]
fn prev_or(v: &[f32], idx: usize) -> f32 {
    v[idx]
}

/// Computes Sakoe-Chiba banded DTW average cost combining point proximity and tangent angle.
pub fn banded_dtw_cost(user: &ResampledStroke, reference: &ResampledStroke, band: usize) -> f32 {
    let n = user.points.len().min(reference.points.len());
    if n == 0 {
        return f32::INFINITY;
    }
    let u_shape = user.normalized_shape();
    let r_shape = reference.normalized_shape();
    let mut dp = vec![vec![f32::INFINITY; n + 1]; n + 1];
    dp[0][0] = 0.0;
    for i in 1..=n {
        let j_start = i.saturating_sub(band).max(1);
        let j_end = (i + band).min(n);
        for j in j_start..=j_end {
            let pt_cost = dist(u_shape[i - 1], r_shape[j - 1]);
            let t_idx_u = (i - 1).min(user.tangents.len().saturating_sub(1));
            let t_idx_r = (j - 1).min(reference.tangents.len().saturating_sub(1));
            let angle_cost = if !user.tangents.is_empty() && !reference.tangents.is_empty() {
                (1.0 - dot(user.tangents[t_idx_u], reference.tangents[t_idx_r])) * 0.5
            } else {
                0.0
            };
            let local = 0.65 * pt_cost + 0.35 * angle_cost;
            let best_prev = dp[i - 1][j].min(dp[i][j - 1]).min(dp[i - 1][j - 1]);
            dp[i][j] = best_prev + local;
        }
    }
    dp[n][n] / (n as f32)
}
