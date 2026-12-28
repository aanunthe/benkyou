use crate::model::StrokeData;
use crate::srs::WritingScaffold;
use crate::stroke::bezier::{
    banded_dtw_cost, discrete_frechet, dist, dot, resample_stroke, resample_user_polyline,
    ResampledStroke, StrokeShapeClass,
};
use serde::{Deserialize, Serialize};

/// Actionable diagnostic returned when a user stroke is rejected.
/// There is intentionally NO leniency toggle — canonical stroke order & direction are enforced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StrokeErrorKind {
    TooShort,
    TooLong,
    WrongDirection,
    WrongOrder {
        expected_index: usize,
        matched_index: usize,
    },
    WrongPosition,
    OffPath,
}

impl StrokeErrorKind {
    pub fn message(self) -> String {
        match self {
            StrokeErrorKind::TooShort => "Stroke too short — follow the full path.".into(),
            StrokeErrorKind::TooLong => "Stroke too long — stop cleanly at the end point.".into(),
            StrokeErrorKind::WrongDirection => {
                "Wrong direction — draw from the canonical start point to the end.".into()
            }
            StrokeErrorKind::WrongOrder {
                expected_index,
                matched_index,
            } => format!(
                "Wrong stroke order — expected stroke #{}, that matched stroke #{}.",
                expected_index + 1,
                matched_index + 1
            ),
            StrokeErrorKind::WrongPosition => {
                "Wrong position — place the stroke accurately within the grid.".into()
            }
            StrokeErrorKind::OffPath => {
                "Off path — check the stroke shape and curve before retrying.".into()
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StrokeEvaluation {
    pub accepted: bool,
    pub error: Option<StrokeErrorKind>,
    /// Similarity score in `[0.0, 1.0]` for diagnostics & FSRS quality telemetry.
    pub score: f32,
}

#[derive(Debug, Clone, Copy)]
struct EvalThresholds {
    endpoint_tol: f32,
    mean_drift_tol: f32,
    frechet_tol: f32,
    mean_dot_min: f32,
    dtw_tol: f32,
    dot_centroid_tol: f32,
}

fn thresholds_for(scaffold: WritingScaffold) -> EvalThresholds {
    // Zero leniency bypass: only slight global anchor slack when no guide is shown.
    match scaffold {
        WritingScaffold::Trace => EvalThresholds {
            endpoint_tol: 0.20,
            mean_drift_tol: 0.22,
            frechet_tol: 0.30,
            mean_dot_min: 0.44,
            dtw_tol: 0.34,
            dot_centroid_tol: 0.15,
        },
        WritingScaffold::StartHint => EvalThresholds {
            endpoint_tol: 0.24,
            mean_drift_tol: 0.25,
            frechet_tol: 0.32,
            mean_dot_min: 0.42,
            dtw_tol: 0.36,
            dot_centroid_tol: 0.16,
        },
        WritingScaffold::BlankRecall => EvalThresholds {
            endpoint_tol: 0.27,
            mean_drift_tol: 0.28,
            frechet_tol: 0.34,
            mean_dot_min: 0.40,
            dtw_tol: 0.38,
            dot_centroid_tol: 0.17,
        },
    }
}

fn mean_tangent_dot(u: &ResampledStroke, r: &ResampledStroke) -> f32 {
    let n = u.tangents.len().min(r.tangents.len());
    if n == 0 {
        return 0.0;
    }
    let mut sum = 0.0f32;
    for i in 0..n {
        sum += dot(u.tangents[i], r.tangents[i]);
    }
    sum / (n as f32)
}

fn mean_point_drift(u: &ResampledStroke, r: &ResampledStroke) -> f32 {
    let n = u.points.len().min(r.points.len());
    if n == 0 {
        return f32::INFINITY;
    }
    let mut sum = 0.0f32;
    for i in 0..n {
        sum += dist(u.points[i], r.points[i]);
    }
    sum / (n as f32)
}

fn sample_count_for(reference: &StrokeData) -> usize {
    let probe = resample_stroke(reference, 32);
    match probe.shape_class {
        StrokeShapeClass::LoopingCurve => 48,
        StrokeShapeClass::ClosedLoop => 36,
        _ => 32,
    }
}

fn evaluate_single(
    user: &ResampledStroke,
    reference: &ResampledStroke,
    th: EvalThresholds,
) -> (bool, Option<StrokeErrorKind>, f32) {
    match reference.shape_class {
        StrokeShapeClass::Dot => evaluate_dot(user, reference, th),
        StrokeShapeClass::ClosedLoop => evaluate_closed_loop(user, reference, th),
        StrokeShapeClass::LoopingCurve => evaluate_looping_curve(user, reference, th),
        StrokeShapeClass::Standard => evaluate_standard(user, reference, th),
    }
}

fn evaluate_dot(
    user: &ResampledStroke,
    reference: &ResampledStroke,
    th: EvalThresholds,
) -> (bool, Option<StrokeErrorKind>, f32) {
    // Use bbox span rather than raw jitter-inflated arc length so finger tremors on short dots pass cleanly.
    let max_span = (2.8 * reference.bbox_span()).max(0.18);
    if user.bbox_span() > max_span || user.arc_length > (3.2 * reference.arc_length).max(0.28) {
        return (false, Some(StrokeErrorKind::TooLong), 0.15);
    }
    let c_dist = dist(user.centroid, reference.centroid);
    if c_dist > th.dot_centroid_tol {
        return (
            false,
            Some(StrokeErrorKind::WrongPosition),
            (1.0 - c_dist * 3.0).clamp(0.0, 0.5),
        );
    }
    // Check rough direction only when the user actually drew a short stroke (not a pure tap).
    if user.arc_length >= 0.08 && reference.arc_length >= 0.05 {
        let u_dir = [
            user.points[user.points.len() - 1][0] - user.points[0][0],
            user.points[user.points.len() - 1][1] - user.points[0][1],
        ];
        let r_dir = [
            reference.points[reference.points.len() - 1][0] - reference.points[0][0],
            reference.points[reference.points.len() - 1][1] - reference.points[0][1],
        ];
        let ul = (u_dir[0] * u_dir[0] + u_dir[1] * u_dir[1]).sqrt();
        let rl = (r_dir[0] * r_dir[0] + r_dir[1] * r_dir[1]).sqrt();
        if ul > 1e-4 && rl > 1e-4 {
            let cos = (u_dir[0] * r_dir[0] + u_dir[1] * r_dir[1]) / (ul * rl);
            if cos < -0.35 {
                return (false, Some(StrokeErrorKind::WrongDirection), 0.2);
            }
        }
    }
    let score = (1.0 - c_dist / th.dot_centroid_tol * 0.35).clamp(0.65, 1.0);
    (true, None, score)
}

fn evaluate_closed_loop(
    user: &ResampledStroke,
    reference: &ResampledStroke,
    th: EvalThresholds,
) -> (bool, Option<StrokeErrorKind>, f32) {
    if user.arc_length < 0.05 {
        return (false, Some(StrokeErrorKind::TooShort), 0.1);
    }
    if user.arc_length > (reference.arc_length * 2.6).max(0.40) {
        return (false, Some(StrokeErrorKind::TooLong), 0.15);
    }
    let c_dist = dist(user.centroid, reference.centroid);
    if c_dist > th.dot_centroid_tol {
        return (false, Some(StrokeErrorKind::WrongPosition), 0.2);
    }
    let gap = dist(user.points[0], user.points[user.points.len() - 1]);
    if gap >= 0.55 * user.arc_length {
        return (false, Some(StrokeErrorKind::OffPath), 0.3);
    }
    let score = (1.0 - c_dist / th.dot_centroid_tol * 0.3).clamp(0.65, 1.0);
    (true, None, score)
}

fn evaluate_looping_curve(
    user: &ResampledStroke,
    reference: &ResampledStroke,
    th: EvalThresholds,
) -> (bool, Option<StrokeErrorKind>, f32) {
    let ratio = if reference.arc_length > 1e-4 {
        user.arc_length / reference.arc_length
    } else {
        0.0
    };
    if ratio < 0.45 {
        return (false, Some(StrokeErrorKind::TooShort), 0.15);
    }
    if ratio > 1.85 {
        return (false, Some(StrokeErrorKind::TooLong), 0.15);
    }

    let drift = mean_point_drift(user, reference);
    let mean_dot = mean_tangent_dot(user, reference);
    let frechet = discrete_frechet(&user.normalized_shape(), &reference.normalized_shape());
    let ref_turn = reference.signed_turning_angle();
    let user_turn = user.signed_turning_angle();
    let chirality_ok = ref_turn.abs() < 1.2 || user_turn * ref_turn > 0.0;

    if mean_dot >= th.mean_dot_min - 0.04
        && frechet <= th.frechet_tol
        && drift <= th.mean_drift_tol
        && chirality_ok
    {
        let score = (0.45 * (1.0 - frechet) + 0.35 * mean_dot.max(0.0) + 0.20 * (1.0 - drift))
            .clamp(0.65, 1.0);
        return (true, None, score);
    }

    // Check reversed stroke for diagnostic clarity.
    let rev = user.reversed();
    let rev_dot = mean_tangent_dot(&rev, reference);
    let rev_frechet = discrete_frechet(&rev.normalized_shape(), &reference.normalized_shape());
    if rev_dot >= th.mean_dot_min - 0.04 && rev_frechet <= th.frechet_tol + 0.05 {
        return (false, Some(StrokeErrorKind::WrongDirection), 0.25);
    }

    if drift > th.mean_drift_tol && frechet <= th.frechet_tol + 0.04 {
        return (false, Some(StrokeErrorKind::WrongPosition), 0.3);
    }

    (false, Some(StrokeErrorKind::OffPath), 0.2)
}

fn evaluate_standard(
    user: &ResampledStroke,
    reference: &ResampledStroke,
    th: EvalThresholds,
) -> (bool, Option<StrokeErrorKind>, f32) {
    let ratio = if reference.arc_length > 1e-4 {
        user.arc_length / reference.arc_length
    } else {
        0.0
    };
    if ratio < 0.45 {
        return (false, Some(StrokeErrorKind::TooShort), 0.1);
    }
    if ratio > 1.85 {
        return (false, Some(StrokeErrorKind::TooLong), 0.1);
    }

    let start_d = dist(user.points[0], reference.points[0]);
    let end_d = dist(
        user.points[user.points.len() - 1],
        reference.points[reference.points.len() - 1],
    );
    let mean_dot = mean_tangent_dot(user, reference);
    let drift = mean_point_drift(user, reference);
    let frechet = discrete_frechet(&user.normalized_shape(), &reference.normalized_shape());
    let dtw = banded_dtw_cost(user, reference, 5);

    if start_d <= th.endpoint_tol
        && end_d <= th.endpoint_tol
        && mean_dot >= th.mean_dot_min
        && drift <= th.mean_drift_tol
        && frechet <= th.frechet_tol
        && dtw <= th.dtw_tol
    {
        let score = (0.35 * (1.0 - frechet)
            + 0.30 * mean_dot.max(0.0)
            + 0.20 * (1.0 - drift)
            + 0.15 * (1.0 - dtw))
            .clamp(0.65, 1.0);
        return (true, None, score);
    }

    // Check reversed stroke explicitly.
    let rev = user.reversed();
    let rev_start = dist(rev.points[0], reference.points[0]);
    let rev_end = dist(
        rev.points[rev.points.len() - 1],
        reference.points[reference.points.len() - 1],
    );
    let rev_dot = mean_tangent_dot(&rev, reference);
    if rev_start <= th.endpoint_tol + 0.04
        && rev_end <= th.endpoint_tol + 0.04
        && rev_dot >= th.mean_dot_min - 0.05
    {
        return (false, Some(StrokeErrorKind::WrongDirection), 0.25);
    }

    // Check if the shape itself is accurate but translated off its canonical position.
    if frechet <= th.frechet_tol && mean_dot >= th.mean_dot_min && drift > th.mean_drift_tol {
        return (false, Some(StrokeErrorKind::WrongPosition), 0.30);
    }

    (false, Some(StrokeErrorKind::OffPath), 0.20)
}

/// Strictly evaluates a user-drawn stroke (`[x, y]` in normalized `[0.0, 1.0]^2` canvas space)
/// against `expected_strokes[expected_idx]`.
pub fn evaluate_stroke(
    user_points: &[[f32; 2]],
    expected_strokes: &[StrokeData],
    expected_idx: usize,
    scaffold: WritingScaffold,
) -> StrokeEvaluation {
    let Some(target) = expected_strokes.get(expected_idx) else {
        return StrokeEvaluation {
            accepted: false,
            error: Some(StrokeErrorKind::OffPath),
            score: 0.0,
        };
    };

    let sample_n = sample_count_for(target);
    let Some(user) = resample_user_polyline(user_points, sample_n) else {
        return StrokeEvaluation {
            accepted: false,
            error: Some(StrokeErrorKind::TooShort),
            score: 0.0,
        };
    };
    let reference = resample_stroke(target, sample_n);
    let th = thresholds_for(scaffold);

    let (accepted, primary_err, score) = evaluate_single(&user, &reference, th);
    if accepted {
        return StrokeEvaluation {
            accepted: true,
            error: None,
            score,
        };
    }

    // Diagnose wrong stroke order against remaining uncompleted strokes.
    if !matches!(primary_err, Some(StrokeErrorKind::WrongDirection)) {
        for (idx, candidate) in expected_strokes.iter().enumerate().skip(expected_idx + 1) {
            let cn = sample_count_for(candidate);
            if let Some(u_alt) = resample_user_polyline(user_points, cn) {
                let r_alt = resample_stroke(candidate, cn);
                let (ok, _, alt_score) = evaluate_single(&u_alt, &r_alt, th);
                if ok && alt_score >= 0.72 {
                    return StrokeEvaluation {
                        accepted: false,
                        error: Some(StrokeErrorKind::WrongOrder {
                            expected_index: expected_idx,
                            matched_index: idx,
                        }),
                        score: 0.25,
                    };
                }
            }
        }
    }

    StrokeEvaluation {
        accepted: false,
        error: primary_err,
        score,
    }
}
