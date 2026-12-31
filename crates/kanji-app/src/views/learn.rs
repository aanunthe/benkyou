use crate::components::canvas::KanjiCanvas;
use crate::components::sentence::ContextualSentenceView;
use crate::state::{AppRoute, AppState};
use chrono::Utc;
use dioxus::prelude::*;
use kanji_core::{
    evaluate_stroke, kana_breakdown_for, normalize_reading, ItemId, ItemKind, JlptLevel,
    SessionCardKind, SkillTrack, StudyItem, WritingScaffold,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum LearnPhase {
    Trace,
    Recall,
}

fn advance_from_learn(
    mut state: AppState,
    item: &StudyItem,
    in_session: bool,
    graduate_writing: bool,
    duration_ms: u32,
) {
    if graduate_writing {
        state.complete_learn_good_to_go(item, duration_ms);
    } else {
        state.complete_learn(item);
    }
    if in_session {
        let next_idx = *state.session_index.read() + 1;
        let maybe_next = state
            .active_session
            .read()
            .as_ref()
            .and_then(|s| s.cards.get(next_idx).copied());
        if let Some(next_card) = maybe_next {
            state.session_index.set(next_idx);
            match next_card.kind {
                SessionCardKind::Learn => {
                    state.replace_route(AppRoute::Learn {
                        item_id: next_card.item_id,
                        in_session: true,
                    });
                }
                SessionCardKind::Review(_) => {
                    state.replace_route(AppRoute::Practice { single_item: None });
                }
            }
        } else {
            state.session_index.set(next_idx);
            state.replace_route(AppRoute::Practice { single_item: None });
        }
    } else {
        state.replace_route(AppRoute::Practice {
            single_item: Some((
                item.id,
                if item.has_writing_track() && !graduate_writing {
                    SkillTrack::Writing
                } else {
                    item.primary_track()
                },
            )),
        });
    }
}

#[component]
pub fn LearnView(mut state: AppState, item_id: ItemId, in_session: bool) -> Element {
    let entry_opt = state
        .manifest
        .read()
        .as_ref()
        .and_then(|m| m.entry_by_id(item_id).cloned());

    if let Some(ref e) = entry_opt {
        state.ensure_pack_async(e.stage.level());
    }

    let item_opt = state.item_by_id(item_id);

    let mut completed_strokes = use_signal(|| 0usize);
    let mut active_item_key = use_signal(|| 0u32);
    let mut phase = use_signal(|| LearnPhase::Trace);
    let mut recall_mistakes = use_signal(|| 0u32);
    let mut sentence_idx = use_signal(|| 0usize);
    let mut recall_started_at = use_signal(Utc::now);
    let mut anim_all_nonce = use_signal(|| 0u32);
    let mut reject_req = use_signal(|| (0u32, Vec::<[f32; 2]>::new()));
    let mut feedback = use_signal(|| (String::new(), false));

    if *active_item_key.read() != item_id.raw() {
        active_item_key.set(item_id.raw());
        completed_strokes.set(0);
        phase.set(LearnPhase::Trace);
        recall_mistakes.set(0);
        sentence_idx.set(0);
        recall_started_at.set(Utc::now());
        feedback.set((String::new(), false));
    }

    let Some(item) = item_opt else {
        return rsx! {
            section { class: "section stack-sm",
                p { class: "body-sm muted", style: "margin: 0;", "Loading character..." }
                button {
                    r#type: "button",
                    class: "btn-text",
                    onclick: move |_| {
                        let _ = state.go_back();
                    },
                    "Close"
                }
            }
        };
    };

    let has_writing = item.has_writing_track();
    let total_strokes = item.strokes.len();
    let done_count = *completed_strokes.read();
    let cur_phase = *phase.read();
    let miss_count = *recall_mistakes.read();
    let recall_done = cur_phase == LearnPhase::Recall && done_count >= total_strokes;
    let stage_name = if item.stage.level() == JlptLevel::N5 {
        format!("N5 {}", item.stage.label())
    } else {
        item.stage.label().to_string()
    };

    let example_count = item.sentences.len().min(6);
    let active_sent_idx = (*sentence_idx.read()).min(example_count.saturating_sub(1));
    let active_sentence = item.sentences.get(active_sent_idx).cloned();
    let distinct_readings = {
        let mut seen = Vec::new();
        for s in item.sentences.iter().take(example_count) {
            let n = normalize_reading(&s.target_reading);
            if !n.is_empty() && !seen.contains(&n) {
                seen.push(n);
            }
        }
        seen.len()
    };
    let context_label = if item.kind == ItemKind::Kanji && distinct_readings >= 2 {
        format!("Context · {distinct_readings} readings")
    } else {
        "Example in context".to_string()
    };

    let strokes_clone = item.strokes.clone();
    let item_good = item.clone();
    let item_light = item.clone();
    let item_fallback = item.clone();
    let item_nowrite = item.clone();

    let (glyph_key, scaffold) = match cur_phase {
        LearnPhase::Trace => (
            format!("learn-trace-{}", item.id.raw()),
            WritingScaffold::Trace,
        ),
        LearnPhase::Recall => (
            format!("learn-recall-{}", item.id.raw()),
            WritingScaffold::BlankRecall,
        ),
    };

    rsx! {
        div { class: "stack-md",
            div { class: "focus-bar",
                button {
                    r#type: "button",
                    class: "btn-text",
                    "data-kbd": "esc",
                    onclick: move |_| {
                        if in_session {
                            state.active_session.set(None);
                        }
                        let _ = state.go_back();
                    },
                    "Close"
                }
                span { class: "caption muted", "{stage_name}" }
            }

            if has_writing {
                div { class: "focus-split",
                    div { class: "area-prompt stack-sm",
                        // 2-step first-try drill indicator
                        div { class: "step-track",
                            span {
                                class: if cur_phase == LearnPhase::Trace { "step-pill active" } else { "step-pill done" },
                                "1. Trace"
                            }
                            span {
                                class: if recall_done {
                                    "step-pill done"
                                } else if cur_phase == LearnPhase::Recall {
                                    "step-pill active"
                                } else {
                                    "step-pill"
                                },
                                "2. Write from memory"
                            }
                        }

                        // Compact dictionary header directly on the matte sheet
                        div { class: "dict-head",
                            div { class: "dict-glyph", lang: "ja", "{item.literal}" }
                            div { class: "dict-info",
                                div { class: "dict-meaning", "{item.meanings.join(\", \")}" }
                                div { class: "dict-readings",
                                    if !item.kunyomi.is_empty() {
                                        div { class: "jp", lang: "ja",
                                            span { class: "quiet", style: "margin-right: 6px; font-family: var(--font-ui);", "kun" }
                                            "{item.kunyomi.join(\", \")}"
                                        }
                                    }
                                    if !item.onyomi.is_empty() {
                                        div { class: "jp", lang: "ja",
                                            span { class: "quiet", style: "margin-right: 6px; font-family: var(--font-ui);", "on" }
                                            "{item.onyomi.join(\", \")}"
                                        }
                                    }
                                    if let Some(rad_line) = kanji_core::format_radical_summary(
                                        item.radical_number,
                                        item.radical.as_deref(),
                                    ) {
                                        div { class: "caption quiet jp", lang: "ja",
                                            "{rad_line}"
                                        }
                                    }
                                    if !item.components.is_empty() {
                                        div { class: "caption quiet jp", lang: "ja",
                                            "Parts: {item.components.iter().take(6).cloned().collect::<Vec<_>>().join(\" \")}"
                                        }
                                    }
                                }
                            }
                        }

                        if let Some(note) = item
                            .confusable_notes
                            .clone()
                            .or_else(|| kanji_core::confusable_tip(&item.literal))
                        {
                            div { class: "notice", "{note}" }
                        }
                    }

                    // KanjiVG Trace -> Blank Recall canvas
                    div { class: "area-canvas canvas-stage",
                        KanjiCanvas {
                            canvas_id: "learn-canvas".to_string(),
                            glyph_key,
                            strokes: item.strokes.clone(),
                            completed_count: done_count,
                            scaffold,
                            animate_all_nonce: *anim_all_nonce.read(),
                            reject_req: reject_req.read().clone(),
                            on_stroke: move |pts: Vec<[f32; 2]>| {
                                let expected = *completed_strokes.read();
                                if expected >= strokes_clone.len() {
                                    return;
                                }
                                let active_phase = *phase.read();
                                let eval_scaffold = match active_phase {
                                    LearnPhase::Trace => WritingScaffold::Trace,
                                    LearnPhase::Recall => WritingScaffold::BlankRecall,
                                };
                                let eval = evaluate_stroke(
                                    &pts,
                                    &strokes_clone,
                                    expected,
                                    eval_scaffold,
                                );
                                if eval.accepted {
                                    let next = expected + 1;
                                    if active_phase == LearnPhase::Trace && next >= strokes_clone.len() {
                                        phase.set(LearnPhase::Recall);
                                        completed_strokes.set(0);
                                        recall_mistakes.set(0);
                                        recall_started_at.set(Utc::now());
                                        feedback.set(("Now write it once from memory — no guide.".into(), false));
                                    } else {
                                        completed_strokes.set(next);
                                        if active_phase == LearnPhase::Recall && next >= strokes_clone.len() {
                                            if *recall_mistakes.read() == 0 {
                                                feedback.set(("Clean recall. Zero hints unlocked.".into(), false));
                                            } else {
                                                feedback.set(("Finished with misses. Retry clean or keep light hints.".into(), false));
                                            }
                                        } else {
                                            feedback.set((format!("Stroke {} accepted.", expected + 1), false));
                                        }
                                    }
                                } else {
                                    if active_phase == LearnPhase::Recall {
                                        let m = *recall_mistakes.read() + 1;
                                        recall_mistakes.set(m);
                                    }
                                    let msg = eval
                                        .error
                                        .map(|e| e.message())
                                        .unwrap_or_else(|| "Follow stroke order and try again.".into());
                                    feedback.set((msg, true));
                                    let n = reject_req.read().0 + 1;
                                    reject_req.set((n, pts));
                                }
                            },
                        }

                        div { class: "stroke-pips", "aria-hidden": "true",
                            for i in 0..total_strokes {
                                span {
                                    key: "{i}",
                                    class: if i < done_count { "stroke-pip done" } else { "stroke-pip" },
                                }
                            }
                        }
                    }

                    div { class: "area-controls stack-sm",
                        div { class: "canvas-meta tabular",
                            span {
                                if cur_phase == LearnPhase::Trace {
                                    "Trace stroke {done_count.min(total_strokes).saturating_add(1).min(total_strokes)} of {total_strokes}"
                                } else if recall_done {
                                    if miss_count == 0 {
                                        "Memory recall clean"
                                    } else {
                                        "Memory recall ({miss_count} miss)"
                                    }
                                } else {
                                    "Recall stroke {done_count + 1} of {total_strokes}"
                                }
                            }
                            div { class: "canvas-actions",
                                if cur_phase == LearnPhase::Trace {
                                    button {
                                        r#type: "button",
                                        class: "btn-text accent",
                                        onclick: move |_| {
                                            let n = *anim_all_nonce.read() + 1;
                                            anim_all_nonce.set(n);
                                        },
                                        "Replay"
                                    }
                                } else {
                                    button {
                                        r#type: "button",
                                        class: "btn-text accent",
                                        onclick: move |_| {
                                            phase.set(LearnPhase::Trace);
                                            completed_strokes.set(0);
                                            recall_mistakes.set(0);
                                            feedback.set(("Trace the guide, then retry from memory.".into(), false));
                                        },
                                        "Peek guide"
                                    }
                                }
                                if done_count > 0 {
                                    button {
                                        r#type: "button",
                                        class: "btn-text",
                                        onclick: move |_| {
                                            completed_strokes.set(0);
                                            if *phase.read() == LearnPhase::Recall {
                                                recall_mistakes.set(0);
                                                recall_started_at.set(Utc::now());
                                            }
                                            feedback.set((String::new(), false));
                                        },
                                        "Clear"
                                    }
                                }
                            }
                        }

                        if !feedback.read().0.is_empty() {
                            div {
                                class: if feedback.read().1 { "stroke-feedback error" } else { "stroke-feedback ok" },
                                "{feedback.read().0}"
                            }
                        }

                        // Real contextual vocab / sentence examples switcher
                        if let Some(sent) = active_sentence {
                            div { class: "stack-xs",
                                if example_count > 1 {
                                    div { class: "row-between",
                                        span { class: "caption quiet", "{context_label}" }
                                        div { class: "example-tabs",
                                            for ei in 0..example_count {
                                                button {
                                                    key: "{ei}",
                                                    r#type: "button",
                                                    class: if ei == active_sent_idx { "example-tab active tabular" } else { "example-tab tabular" },
                                                    onclick: move |_| sentence_idx.set(ei),
                                                    "{ei + 1}"
                                                }
                                            }
                                        }
                                    }
                                }
                                ContextualSentenceView {
                                    sentence: sent.clone(),
                                    reveal_target: true,
                                }
                                {
                                    let target_surface = sent
                                        .tokens
                                        .iter()
                                        .find(|t| t.is_target)
                                        .map(|t| t.surface.as_str())
                                        .unwrap_or(&sent.jp_text);
                                    let kana_parts =
                                        kana_breakdown_for(target_surface, &sent.target_reading);
                                    rsx! {
                                        div { class: "body-sm muted", style: "text-align: center;",
                                            span { class: "jp", lang: "ja", style: "font-weight: 600; color: var(--ink);", "{sent.target_reading}" }
                                            "  {sent.en_text}"
                                        }
                                        if !kana_parts.is_empty() {
                                            div { class: "caption quiet jp", lang: "ja", style: "text-align: center;", "{kana_parts}" }
                                        }
                                    }
                                }
                            }
                        }

                        if recall_done && miss_count == 0 {
                            div { class: "stack-xs",
                                button {
                                    r#type: "button",
                                    class: "btn btn-primary btn-block",
                                    onclick: move |_| {
                                        let elapsed_ms = (Utc::now() - *recall_started_at.read())
                                            .num_milliseconds()
                                            .clamp(0, 120_000) as u32;
                                        advance_from_learn(state, &item_good, in_session, true, elapsed_ms);
                                    },
                                    "Mark good to go"
                                }
                                p { class: "caption quiet", style: "margin: 0; text-align: center;",
                                    "Future practice will have no hints."
                                }
                                button {
                                    r#type: "button",
                                    class: "btn-text",
                                    style: "align-self: center;",
                                    onclick: move |_| {
                                        advance_from_learn(state, &item_light, in_session, false, 0);
                                    },
                                    "Keep light hints next time"
                                }
                            }
                        } else if recall_done {
                            div { class: "stack-xs",
                                button {
                                    r#type: "button",
                                    class: "btn btn-primary btn-block",
                                    onclick: move |_| {
                                        completed_strokes.set(0);
                                        recall_mistakes.set(0);
                                        recall_started_at.set(Utc::now());
                                        feedback.set(("Write all strokes cleanly with no misses.".into(), false));
                                    },
                                    "Retry clean recall"
                                }
                                button {
                                    r#type: "button",
                                    class: "btn btn-block",
                                    onclick: move |_| {
                                        advance_from_learn(state, &item_fallback, in_session, false, 0);
                                    },
                                    "Continue with light hints"
                                }
                            }
                        } else {
                            button {
                                r#type: "button",
                                class: "btn btn-primary btn-block",
                                disabled: true,
                                if cur_phase == LearnPhase::Trace {
                                    "Trace all strokes first"
                                } else {
                                    "Finish writing from memory"
                                }
                            }
                        }
                    }
                }
            } else {
                div { class: "stack-md",
                    div { class: "dict-head",
                        div { class: "dict-glyph", lang: "ja", "{item.literal}" }
                        div { class: "dict-info",
                            div { class: "dict-meaning", "{item.meanings.join(\", \")}" }
                            div { class: "dict-readings",
                                if !item.kunyomi.is_empty() {
                                    div { class: "jp", lang: "ja",
                                        span { class: "quiet", style: "margin-right: 6px; font-family: var(--font-ui);", "kun" }
                                        "{item.kunyomi.join(\", \")}"
                                    }
                                }
                                if !item.onyomi.is_empty() {
                                    div { class: "jp", lang: "ja",
                                        span { class: "quiet", style: "margin-right: 6px; font-family: var(--font-ui);", "on" }
                                        "{item.onyomi.join(\", \")}"
                                    }
                                }
                                if matches!(item.kind, ItemKind::KanaDrill | ItemKind::Vocab) {
                                    {
                                        let header_kana_parts =
                                            kana_breakdown_for(&item.literal, &item.primary_reading());
                                        if !header_kana_parts.is_empty() {
                                            rsx! {
                                                div { class: "caption muted jp", lang: "ja", "{header_kana_parts}" }
                                            }
                                        } else {
                                            rsx! {}
                                        }
                                    }
                                }
                                if let Some(rad_line) = kanji_core::format_radical_summary(
                                    item.radical_number,
                                    item.radical.as_deref(),
                                ) {
                                    div { class: "caption quiet jp", lang: "ja",
                                        "{rad_line}"
                                    }
                                }
                                if !item.components.is_empty() {
                                    div { class: "caption quiet jp", lang: "ja",
                                        "Parts: {item.components.iter().take(6).cloned().collect::<Vec<_>>().join(\" \")}"
                                    }
                                }
                            }
                        }
                    }

                    if let Some(formation) = &item.formation {
                        div { class: "formation-box",
                            span { class: "caption quiet", "Pattern" }
                            div { class: "jp", lang: "ja", style: "font-weight: 600; color: var(--ink);", "{formation}" }
                        }
                    }

                    if let Some(note) = item
                        .confusable_notes
                        .clone()
                        .or_else(|| kanji_core::confusable_tip(&item.literal))
                    {
                        div { class: "notice", "{note}" }
                    }

                    if let Some(sent) = active_sentence {
                        div { class: "stack-xs",
                            if example_count > 1 {
                                div { class: "row-between",
                                    span { class: "caption quiet", "Example in context" }
                                    div { class: "example-tabs",
                                        for ei in 0..example_count {
                                            button {
                                                key: "{ei}",
                                                r#type: "button",
                                                class: if ei == active_sent_idx { "example-tab active tabular" } else { "example-tab tabular" },
                                                onclick: move |_| sentence_idx.set(ei),
                                                "{ei + 1}"
                                            }
                                        }
                                    }
                                }
                            }
                            ContextualSentenceView {
                                sentence: sent.clone(),
                                reveal_target: true,
                            }
                            {
                                let target_surface = sent
                                    .tokens
                                    .iter()
                                    .find(|t| t.is_target)
                                    .map(|t| t.surface.as_str())
                                    .unwrap_or(&sent.jp_text);
                                let kana_parts =
                                    kana_breakdown_for(target_surface, &sent.target_reading);
                                rsx! {
                                    div { class: "body-sm muted", style: "text-align: center;",
                                        span { class: "jp", lang: "ja", style: "font-weight: 600; color: var(--ink);", "{sent.target_reading}" }
                                        "  {sent.en_text}"
                                    }
                                    if !kana_parts.is_empty() {
                                        div { class: "caption quiet jp", lang: "ja", style: "text-align: center;", "{kana_parts}" }
                                    }
                                }
                            }
                        }
                    }

                    button {
                        r#type: "button",
                        class: "btn btn-primary btn-block",
                        onclick: move |_| {
                            let elapsed_ms = (Utc::now() - *recall_started_at.read())
                                .num_milliseconds()
                                .clamp(0, 120_000) as u32;
                            advance_from_learn(state, &item_nowrite, in_session, false, elapsed_ms);
                        },
                        "Continue to practice"
                    }
                }
            }
        }
    }
}
