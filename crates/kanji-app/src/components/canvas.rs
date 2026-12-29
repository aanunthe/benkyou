use dioxus::prelude::*;
use kanji_core::{StrokeData, WritingScaffold};
use serde::{Deserialize, Serialize};

/// Pure JS 120Hz canvas controller booted once via `document::eval`.
/// Captures coalesced pointer events locally without crossing WebView-Rust IPC on `pointermove`.
/// Emits `{ kind: "stroke_end", points: [[x, y], ...] }` ONLY on `pointerup`.
pub const CANVAS_CONTROLLER_JS: &str = r##"
await (async () => {
  const state = {
    canvas: null,
    canvasId: null,
    ctx: null,
    dpr: 1,
    activePointerId: null,
    currentPoints: [],
    completedStrokes: [],
    guideStrokes: [],
    scaffold: "trace",
    expectedIdx: 0,
    rejectStroke: null,
    rejectUntil: 0,
    animRaf: null,
    mountRaf: null,
    mountAttempts: 0,
    resizeObserver: null,
    inputAbort: null,
    running: true
  };

  function colors() {
    return {
      bg: "#141414",
      grid: "rgba(255, 255, 255, 0.14)",
      trace: "rgba(255, 255, 255, 0.20)",
      ink: "#EDEDED",
      accent: "#C94A3F",
      hint: "rgba(201, 74, 63, 0.92)"
    };
  }

  function resize() {
    const c = state.canvas;
    if (!c) return;
    const rect = c.getBoundingClientRect();
    const dpr = Math.min(window.devicePixelRatio || 1, 3);
    const w = Math.max(1, Math.round(rect.width * dpr));
    const h = Math.max(1, Math.round(rect.height * dpr));
    if (c.width !== w || c.height !== h) {
      c.width = w;
      c.height = h;
    }
    state.dpr = dpr;
    render();
  }

  function drawGrid(ctx, w, h, col) {
    ctx.save();
    ctx.strokeStyle = col.grid;
    ctx.lineWidth = Math.max(1, 1.25 * state.dpr);
    ctx.setLineDash([6 * state.dpr, 6 * state.dpr]);
    ctx.beginPath();
    ctx.moveTo(w / 2, 0);
    ctx.lineTo(w / 2, h);
    ctx.moveTo(0, h / 2);
    ctx.lineTo(w, h / 2);
    ctx.stroke();

    ctx.lineWidth = Math.max(0.75, 0.9 * state.dpr);
    ctx.globalAlpha = 0.45;
    ctx.beginPath();
    ctx.moveTo(0, 0);
    ctx.lineTo(w, h);
    ctx.moveTo(w, 0);
    ctx.lineTo(0, h);
    ctx.stroke();
    ctx.restore();
  }

  function drawCubicStroke(ctx, segs, w, h, strokeStyle, widthPx, tLimit) {
    if (!segs || segs.length === 0) return;
    ctx.save();
    ctx.strokeStyle = strokeStyle;
    ctx.lineWidth = widthPx;
    ctx.lineCap = "round";
    ctx.lineJoin = "round";
    ctx.beginPath();
    const total = segs.length;
    const scaled = Math.max(0, Math.min(1, tLimit)) * total;
    for (let i = 0; i < total; i++) {
      const s = segs[i];
      if (i === 0) {
        ctx.moveTo(s[0][0] * w, s[0][1] * h);
      }
      if (scaled >= i + 1) {
        ctx.bezierCurveTo(
          s[1][0] * w, s[1][1] * h,
          s[2][0] * w, s[2][1] * h,
          s[3][0] * w, s[3][1] * h
        );
      } else if (scaled > i) {
        // De Casteljau split for crisp animated KanjiVG stroke drawing.
        const t = scaled - i;
        const p0 = s[0], p1 = s[1], p2 = s[2], p3 = s[3];
        const lerp = (a, b) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        const p01 = lerp(p0, p1);
        const p12 = lerp(p1, p2);
        const p23 = lerp(p2, p3);
        const p012 = lerp(p01, p12);
        const p123 = lerp(p12, p23);
        const p0123 = lerp(p012, p123);
        ctx.bezierCurveTo(
          p01[0] * w, p01[1] * h,
          p012[0] * w, p012[1] * h,
          p0123[0] * w, p0123[1] * h
        );
        break;
      } else {
        break;
      }
    }
    ctx.stroke();
    ctx.restore();
  }

  function drawPolyline(ctx, pts, w, h, strokeStyle, widthPx) {
    if (!pts || pts.length === 0) return;
    ctx.save();
    ctx.strokeStyle = strokeStyle;
    ctx.fillStyle = strokeStyle;
    ctx.lineWidth = widthPx;
    ctx.lineCap = "round";
    ctx.lineJoin = "round";
    if (pts.length === 1) {
      ctx.beginPath();
      ctx.arc(pts[0][0] * w, pts[0][1] * h, widthPx * 0.55, 0, Math.PI * 2);
      ctx.fill();
      ctx.restore();
      return;
    }
    ctx.beginPath();
    ctx.moveTo(pts[0][0] * w, pts[0][1] * h);
    for (let i = 1; i < pts.length - 1; i++) {
      const mx = ((pts[i][0] + pts[i + 1][0]) * 0.5) * w;
      const my = ((pts[i][1] + pts[i + 1][1]) * 0.5) * h;
      ctx.quadraticCurveTo(pts[i][0] * w, pts[i][1] * h, mx, my);
    }
    const last = pts[pts.length - 1];
    ctx.lineTo(last[0] * w, last[1] * h);
    ctx.stroke();
    ctx.restore();
  }

  function render() {
    const c = state.canvas;
    const ctx = state.ctx;
    if (!c || !ctx) return;
    const w = c.width;
    const h = c.height;
    const col = colors();

    ctx.fillStyle = col.bg;
    ctx.fillRect(0, 0, w, h);
    drawGrid(ctx, w, h, col);

    const inkW = Math.max(6, Math.round(w * 0.048));
    const guideW = Math.max(4, Math.round(w * 0.036));

    // Guide overlay according to scaffold (zero hints in BlankRecall).
    if (state.scaffold === "trace") {
      for (let i = 0; i < state.guideStrokes.length; i++) {
        drawCubicStroke(ctx, state.guideStrokes[i], w, h, col.trace, guideW, 1);
      }
      if (state.expectedIdx < state.guideStrokes.length) {
        const s0 = state.guideStrokes[state.expectedIdx][0][0];
        ctx.save();
        ctx.fillStyle = col.hint;
        ctx.beginPath();
        ctx.arc(s0[0] * w, s0[1] * h, Math.max(5, w * 0.019), 0, Math.PI * 2);
        ctx.fill();
        ctx.restore();
      }
    } else if (state.scaffold === "start_hint") {
      if (state.expectedIdx < state.guideStrokes.length) {
        const s0 = state.guideStrokes[state.expectedIdx][0][0];
        ctx.save();
        ctx.fillStyle = col.hint;
        ctx.beginPath();
        ctx.arc(s0[0] * w, s0[1] * h, Math.max(5, w * 0.018), 0, Math.PI * 2);
        ctx.fill();
        ctx.restore();
      }
    }

    // Completed canonical strokes (crisp sumi ink).
    for (let i = 0; i < state.completedStrokes.length; i++) {
      drawCubicStroke(ctx, state.completedStrokes[i], w, h, col.ink, inkW, 1);
    }

    // Rejected stroke vermilion flash.
    if (state.rejectStroke && performance.now() < state.rejectUntil) {
      drawPolyline(ctx, state.rejectStroke, w, h, col.accent, Math.round(inkW * 0.85));
    }

    // Live active stroke.
    if (state.currentPoints.length > 0) {
      drawPolyline(ctx, state.currentPoints, w, h, col.ink, inkW);
    }
  }

  function stopAnim() {
    if (state.animRaf !== null) {
      cancelAnimationFrame(state.animRaf);
      state.animRaf = null;
    }
  }

  function animateStrokes(indices) {
    stopAnim();
    if (!indices || indices.length === 0) return;
    let pos = 0;
    let strokeStart = performance.now();
    const durationPerStroke = 480;
    const pauseMs = 140;

    function tick(now) {
      if (!state.running) return;
      render();
      const c = state.canvas;
      const ctx = state.ctx;
      if (!c || !ctx) return;
      const w = c.width;
      const h = c.height;
      const col = colors();
      const inkW = Math.max(6, Math.round(w * 0.052));

      for (let k = 0; k < pos; k++) {
        drawCubicStroke(ctx, state.guideStrokes[indices[k]], w, h, col.accent, inkW, 1);
      }
      const elapsed = now - strokeStart;
      const progress = Math.min(1, elapsed / durationPerStroke);
      drawCubicStroke(ctx, state.guideStrokes[indices[pos]], w, h, col.accent, inkW, progress);

      if (elapsed >= durationPerStroke + pauseMs) {
        pos += 1;
        strokeStart = now;
        if (pos >= indices.length) {
          state.animRaf = null;
          setTimeout(() => { if (state.running) render(); }, 320);
          return;
        }
      }
      state.animRaf = requestAnimationFrame(tick);
    }
    state.animRaf = requestAnimationFrame(tick);
  }

  function normPoint(evt) {
    const rect = state.canvas.getBoundingClientRect();
    const x = Math.max(0, Math.min(1, (evt.clientX - rect.left) / Math.max(1, rect.width)));
    const y = Math.max(0, Math.min(1, (evt.clientY - rect.top) / Math.max(1, rect.height)));
    return [Number(x.toFixed(4)), Number(y.toFixed(4))];
  }

  function detachListeners() {
    if (state.inputAbort) {
      try { state.inputAbort.abort(); } catch (_) {}
      state.inputAbort = null;
    }
    if (state.resizeObserver) {
      try { state.resizeObserver.disconnect(); } catch (_) {}
      state.resizeObserver = null;
    }
  }

  function startStroke(id, pt) {
    const c = state.canvas;
    if (c && (c.width <= 1 || c.height <= 1)) {
      resize();
    }
    stopAnim();
    state.activePointerId = id;
    state.currentPoints = [pt];
    render();
  }

  function appendPoint(pt) {
    const last = state.currentPoints[state.currentPoints.length - 1];
    if (!last || Math.hypot(pt[0] - last[0], pt[1] - last[1]) >= 0.004) {
      state.currentPoints.push(pt);
    }
  }

  function finishStroke() {
    state.activePointerId = null;
    const pts = state.currentPoints.slice();
    state.currentPoints = [];
    if (pts.length > 0) {
      dioxus.send({ kind: "stroke_end", points: pts });
    }
    render();
  }

  function attachToCanvas(c) {
    if (c._benkyouAbort) {
      try { c._benkyouAbort.abort(); } catch (_) {}
    }
    detachListeners();
    state.inputAbort = new AbortController();
    c._benkyouAbort = state.inputAbort;
    state.canvas = c;
    state.ctx = c.getContext("2d");
    const sig = state.inputAbort.signal;

    if (typeof window.PointerEvent === "function") {
      const onDown = (e) => {
        if (e.pointerType === "mouse" && e.button !== 0) return;
        if (state.activePointerId !== null && !e.isPrimary) return;
        if (state.activePointerId !== null) {
          state.activePointerId = null;
          state.currentPoints = [];
        }
        e.preventDefault();
        try { c.setPointerCapture(e.pointerId); } catch (_) {}
        startStroke(e.pointerId, normPoint(e));
      };
      const onMove = (e) => {
        if (state.activePointerId === null || e.pointerId !== state.activePointerId) return;
        e.preventDefault();
        const raw = typeof e.getCoalescedEvents === "function" ? e.getCoalescedEvents() : null;
        const events = raw && raw.length > 0 ? raw : [e];
        for (const ev of events) {
          appendPoint(normPoint(ev));
        }
        render();
      };
      const onUp = (e) => {
        if (state.activePointerId === null || e.pointerId !== state.activePointerId) return;
        e.preventDefault();
        try { c.releasePointerCapture(e.pointerId); } catch (_) {}
        finishStroke();
      };
      const blockTouchMove = (e) => e.preventDefault();

      c.addEventListener("pointerdown", onDown, { passive: false, signal: sig });
      window.addEventListener("pointermove", onMove, { passive: false, signal: sig });
      window.addEventListener("pointerup", onUp, { passive: false, signal: sig });
      window.addEventListener("pointercancel", onUp, { passive: false, signal: sig });
      c.addEventListener("touchmove", blockTouchMove, { passive: false, signal: sig });
    } else {
      const findTouch = (list, id) => {
        for (let i = 0; i < list.length; i++) {
          if (list[i].identifier === id) return list[i];
        }
        return null;
      };
      const onTouchStart = (e) => {
        if (!e.changedTouches || e.changedTouches.length === 0) return;
        if (state.activePointerId !== null) {
          state.activePointerId = null;
          state.currentPoints = [];
        }
        const t = e.changedTouches[0];
        e.preventDefault();
        startStroke(t.identifier, normPoint(t));
      };
      const onTouchMove = (e) => {
        if (state.activePointerId === null || !e.changedTouches) return;
        const t = findTouch(e.changedTouches, state.activePointerId);
        if (!t) return;
        e.preventDefault();
        appendPoint(normPoint(t));
        render();
      };
      const onTouchEnd = (e) => {
        if (state.activePointerId === null || !e.changedTouches) return;
        const t = findTouch(e.changedTouches, state.activePointerId);
        if (!t) return;
        e.preventDefault();
        finishStroke();
      };

      c.addEventListener("touchstart", onTouchStart, { passive: false, signal: sig });
      window.addEventListener("touchmove", onTouchMove, { passive: false, signal: sig });
      window.addEventListener("touchend", onTouchEnd, { passive: false, signal: sig });
      window.addEventListener("touchcancel", onTouchEnd, { passive: false, signal: sig });
    }

    window.addEventListener("resize", resize, { signal: sig });
    if (typeof ResizeObserver === "function") {
      state.resizeObserver = new ResizeObserver(() => resize());
      state.resizeObserver.observe(c);
    }
    resize();
    requestAnimationFrame(() => { if (state.running) resize(); });
  }

  function ensureMounted() {
    if (state.canvas && state.canvas.isConnected && (!state.canvasId || state.canvas.id === state.canvasId)) {
      return true;
    }
    if (!state.canvasId) return false;
    const c = document.getElementById(state.canvasId);
    if (c) {
      if (state.mountRaf !== null) {
        cancelAnimationFrame(state.mountRaf);
        state.mountRaf = null;
      }
      state.mountAttempts = 0;
      attachToCanvas(c);
      return true;
    }
    if (state.running && state.mountRaf === null && state.mountAttempts < 120) {
      state.mountAttempts += 1;
      state.mountRaf = requestAnimationFrame(() => {
        state.mountRaf = null;
        if (state.running) ensureMounted();
      });
    }
    return false;
  }

  function handleCmd(cmd) {
    if (!cmd || !cmd.kind) return;
    switch (cmd.kind) {
      case "mount":
        state.canvasId = cmd.canvas_id;
        state.mountAttempts = 0;
        ensureMounted();
        break;
      case "load":
        stopAnim();
        state.guideStrokes = cmd.strokes || [];
        state.completedStrokes = state.guideStrokes.slice(0, cmd.completed_count || 0);
        state.expectedIdx = cmd.completed_count || 0;
        state.scaffold = cmd.scaffold || "trace";
        state.currentPoints = [];
        state.rejectStroke = null;
        if (ensureMounted()) render();
        break;
      case "accept":
        state.completedStrokes = state.guideStrokes.slice(0, cmd.completed_count);
        state.expectedIdx = cmd.completed_count;
        state.rejectStroke = null;
        if (ensureMounted()) render();
        break;
      case "reject":
        state.rejectStroke = cmd.points || null;
        state.rejectUntil = performance.now() + 520;
        if (ensureMounted()) render();
        setTimeout(() => { if (state.running) render(); }, 560);
        break;
      case "animate_all": {
        const idxs = [];
        for (let i = 0; i < state.guideStrokes.length; i++) idxs.push(i);
        if (ensureMounted()) animateStrokes(idxs);
        break;
      }
      case "animate_stroke":
        if (typeof cmd.index === "number" && cmd.index >= 0 && cmd.index < state.guideStrokes.length && ensureMounted()) {
          animateStrokes([cmd.index]);
        }
        break;
      case "destroy":
        state.running = false;
        if (state.mountRaf !== null) {
          cancelAnimationFrame(state.mountRaf);
          state.mountRaf = null;
        }
        stopAnim();
        detachListeners();
        break;
    }
  }

  while (state.running) {
    try {
      const cmd = await dioxus.recv();
      handleCmd(cmd);
    } catch (_) {
      break;
    }
  }
})();
"##;

#[derive(Deserialize)]
#[serde(tag = "kind")]
enum JsToRust {
    #[serde(rename = "stroke_end")]
    StrokeEnd { points: Vec<[f32; 2]> },
}

#[derive(Serialize)]
#[serde(tag = "kind")]
enum RustToJs {
    #[serde(rename = "mount")]
    Mount { canvas_id: String },
    #[serde(rename = "load")]
    Load {
        strokes: Vec<Vec<[[f32; 2]; 4]>>,
        completed_count: usize,
        scaffold: String,
    },
    #[serde(rename = "accept")]
    Accept { completed_count: usize },
    #[serde(rename = "reject")]
    Reject { points: Vec<[f32; 2]> },
    #[serde(rename = "animate_all")]
    AnimateAll,
    #[serde(rename = "animate_stroke")]
    AnimateStroke { index: usize },
    #[serde(rename = "destroy")]
    Destroy,
}

fn strokes_to_js(strokes: &[StrokeData]) -> Vec<Vec<[[f32; 2]; 4]>> {
    strokes
        .iter()
        .map(|s| {
            s.segments
                .iter()
                .map(|c| {
                    let (p0, p1, p2, p3) = c.to_norm();
                    [p0, p1, p2, p3]
                })
                .collect()
        })
        .collect()
}

fn scaffold_str(s: WritingScaffold) -> &'static str {
    match s {
        WritingScaffold::Trace => "trace",
        WritingScaffold::StartHint => "start_hint",
        WritingScaffold::BlankRecall => "blank",
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct KanjiCanvasProps {
    pub canvas_id: String,
    /// Changing this key reloads the canvas guide strokes & resets completed state.
    pub glyph_key: String,
    pub strokes: Vec<StrokeData>,
    pub completed_count: usize,
    pub scaffold: WritingScaffold,
    /// Increment to trigger a full KanjiVG stroke animation.
    #[props(default = 0)]
    pub animate_all_nonce: u32,
    /// Increment `(nonce, stroke_index)` to animate one specific stroke.
    #[props(default = (0, 0))]
    pub animate_stroke_req: (u32, usize),
    /// Increment with last rejected stroke points to flash vermilion feedback.
    #[props(default = (0, Vec::new()))]
    pub reject_req: (u32, Vec<[f32; 2]>),
    pub on_stroke: EventHandler<Vec<[f32; 2]>>,
}

#[component]
pub fn KanjiCanvas(props: KanjiCanvasProps) -> Element {
    let mut eval_handle = use_signal(|| Option::<document::Eval>::None);
    let mut last_glyph = use_signal(String::new);
    let mut last_completed = use_signal(|| 0usize);
    let mut last_anim_all = use_signal(|| 0u32);
    let mut last_anim_one = use_signal(|| 0u32);
    let mut last_reject = use_signal(|| 0u32);

    let canvas_id_boot = props.canvas_id.clone();
    let latest_on_stroke = use_hook(|| std::rc::Rc::new(std::cell::RefCell::new(props.on_stroke)));
    *latest_on_stroke.borrow_mut() = props.on_stroke;
    let on_stroke_recv = latest_on_stroke.clone();

    use_effect(move || {
        if eval_handle.read().is_some() {
            return;
        }
        let mut eval = document::eval(CANVAS_CONTROLLER_JS);
        let _ = eval.send(RustToJs::Mount {
            canvas_id: canvas_id_boot.clone(),
        });
        eval_handle.set(Some(eval));
        let on_stroke_cb = on_stroke_recv.clone();
        spawn(async move {
            while let Ok(msg) = eval.recv::<JsToRust>().await {
                match msg {
                    JsToRust::StrokeEnd { points } => {
                        let cb = *on_stroke_cb.borrow();
                        cb.call(points);
                    }
                }
            }
        });
    });

    // Send updated glyph/strokes/scaffold reactively inside effects (never mutate signals during render).
    let current_key = format!("{}:{}", props.glyph_key, scaffold_str(props.scaffold));
    let strokes_sync = props.strokes.clone();
    let completed_sync = props.completed_count;
    let scaffold_sync = props.scaffold;
    let anim_all_sync = props.animate_all_nonce;
    let anim_one_sync = props.animate_stroke_req;
    let reject_sync = props.reject_req.clone();

    use_effect(use_reactive!(
        |(current_key, strokes_sync, completed_sync, scaffold_sync)| {
            let Some(eval) = eval_handle.read().as_ref().cloned() else {
                return;
            };
            if *last_glyph.read() != current_key {
                let _ = eval.send(RustToJs::Load {
                    strokes: strokes_to_js(&strokes_sync),
                    completed_count: completed_sync,
                    scaffold: scaffold_str(scaffold_sync).to_string(),
                });
                last_glyph.set(current_key);
                last_completed.set(completed_sync);
            } else if *last_completed.read() != completed_sync {
                let _ = eval.send(RustToJs::Accept {
                    completed_count: completed_sync,
                });
                last_completed.set(completed_sync);
            }
        }
    ));

    use_effect(use_reactive!(|(anim_all_sync,)| {
        if anim_all_sync == *last_anim_all.read() {
            return;
        }
        if let Some(eval) = eval_handle.read().as_ref().cloned() {
            let _ = eval.send(RustToJs::AnimateAll);
            last_anim_all.set(anim_all_sync);
        }
    }));

    use_effect(use_reactive!(|(anim_one_sync,)| {
        if anim_one_sync.0 == *last_anim_one.read() {
            return;
        }
        if let Some(eval) = eval_handle.read().as_ref().cloned() {
            let _ = eval.send(RustToJs::AnimateStroke {
                index: anim_one_sync.1,
            });
            last_anim_one.set(anim_one_sync.0);
        }
    }));

    use_effect(use_reactive!(|(reject_sync,)| {
        if reject_sync.0 == *last_reject.read() {
            return;
        }
        if let Some(eval) = eval_handle.read().as_ref().cloned() {
            let _ = eval.send(RustToJs::Reject {
                points: reject_sync.1,
            });
            last_reject.set(reject_sync.0);
        }
    }));

    use_drop(move || {
        if let Some(eval) = eval_handle.read().as_ref() {
            let _ = eval.send(RustToJs::Destroy);
        }
    });

    rsx! {
        div { class: "canvas-frame",
            canvas {
                id: "{props.canvas_id}",
                class: "kanji-pad",
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CANVAS_CONTROLLER_JS;

    #[test]
    fn canvas_controller_awaits_event_loop_and_guards_empty_coalesced_events() {
        assert!(
            CANVAS_CONTROLLER_JS.trim_start().starts_with("await (async () =>"),
            "CANVAS_CONTROLLER_JS must await its async loop at top level so Dioxus does not close the eval channel immediately"
        );
        assert!(CANVAS_CONTROLLER_JS.contains("raw.length > 0"));
    }
}
