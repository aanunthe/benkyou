use crate::components::canvas::KanjiCanvas;
use crate::components::sentence::ContextualSentenceView;
use crate::state::{AppRoute, AppState};
use dioxus::prelude::*;
use kanji_core::{evaluate_stroke, ItemId, JlptLevel, SessionCardKind, WritingScaffold};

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
    let mut anim_all_nonce = use_signal(|| 0u32);
    let mut reject_req = use_signal(|| (0u32, Vec::<[f32; 2]>::new()));
    let mut feedback = use_signal(|| (String::new(), false));

    if *active_item_key.read() != item_id.raw() {
        active_item_key.set(item_id.raw());
        completed_strokes.set(0);
        feedback.set((String::new(), false));
    }

    let Some(item) = item_opt else {
        return rsx! {
            section { class: "section stack-sm",
                p { class: "body-sm muted", style: "margin: 0;", "Loading character..." }
                button {
                    r#type: "button",
                    class: "btn-text",
                    onclick: move |_| state.route.set(AppRoute::Dashboard),
                    "Close"
                }
            }
        };
    };

    let has_writing = item.has_writing_track();
    let total_strokes = item.strokes.len();
    let done_count = *completed_strokes.read();
    let can_finish = !has_writing || done_count >= total_strokes;
    let stage_name = if item.stage.level() == JlptLevel::N5 {
        format!("N5 {}", item.stage.label())
    } else {
        item.stage.label().to_string()
    };

    let strokes_clone = item.strokes.clone();
    let item_for_complete = item.clone();
    let glyph_key = format!("learn-{}", item.id.raw());

    rsx! {
        div { class: "stack-md",
            div { class: "focus-bar",
                button {
                    r#type: "button",
                    class: "btn-text",
                    onclick: move |_| {
                        if in_session {
                            state.active_session.set(None);
                        }
                        state.route.set(AppRoute::Dashboard);
                    },
                    "Close"
                }
                span { class: "caption muted", "{stage_name}" }
            }

            // Compact dictionary header directly on the notebook sheet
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
                        if item.radical.is_some() || !item.components.is_empty() {
                            div { class: "caption quiet jp", lang: "ja",
                                if let Some(rad) = &item.radical {
                                    "Radical {rad}"
                                    if let Some(n) = item.radical_number {
                                        " ({n})"
                                    }
                                }
                                if item.radical.is_some() && !item.components.is_empty() {
                                    "  "
                                }
                                if !item.components.is_empty() {
                                    "{item.components.iter().take(6).cloned().collect::<Vec<_>>().join(\" \")}"
                                }
                            }
                        }
                    }
                }
            }

            if let Some(note) = &item.confusable_notes {
                div { class: "notice", "{note}" }
            }

            // Canonical KanjiVG trace walkthrough inside the masu square
            if has_writing {
                div { class: "canvas-stage",
                    KanjiCanvas {
                        canvas_id: "learn-canvas".to_string(),
                        glyph_key,
                        strokes: item.strokes.clone(),
                        completed_count: done_count,
                        scaffold: WritingScaffold::Trace,
                        theme: *state.theme.read(),
                        animate_all_nonce: *anim_all_nonce.read(),
                        reject_req: reject_req.read().clone(),
                        on_stroke: move |pts: Vec<[f32; 2]>| {
                            let expected = *completed_strokes.read();
                            if expected >= strokes_clone.len() {
                                return;
                            }
                            let eval = evaluate_stroke(
                                &pts,
                                &strokes_clone,
                                expected,
                                WritingScaffold::Trace,
                            );
                            if eval.accepted {
                                let next = expected + 1;
                                completed_strokes.set(next);
                                if next >= strokes_clone.len() {
                                    feedback.set(("All strokes traced.".into(), false));
                                } else {
                                    feedback.set((format!("Stroke {} accepted.", expected + 1), false));
                                }
                            } else {
                                let msg = eval
                                    .error
                                    .map(|e| e.message())
                                    .unwrap_or_else(|| "Follow the guide and try again.".into());
                                feedback.set((msg, true));
                                let n = reject_req.read().0 + 1;
                                reject_req.set((n, pts));
                            }
                        },
                    }

                    div { class: "canvas-meta tabular",
                        span {
                            if done_count >= total_strokes {
                                "{total_strokes} of {total_strokes} traced"
                            } else {
                                "Stroke {done_count + 1} of {total_strokes}"
                            }
                        }
                        div { class: "canvas-actions",
                            button {
                                r#type: "button",
                                class: "btn-text accent",
                                onclick: move |_| {
                                    let n = *anim_all_nonce.read() + 1;
                                    anim_all_nonce.set(n);
                                },
                                "Replay"
                            }
                            if done_count > 0 {
                                button {
                                    r#type: "button",
                                    class: "btn-text",
                                    onclick: move |_| {
                                        completed_strokes.set(0);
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
                }
            }

            // Contextual sentence example
            if let Some(sent) = item.sentences.first() {
                div { class: "stack-xs",
                    ContextualSentenceView {
                        sentence: sent.clone(),
                        reveal_target: true,
                    }
                    div { class: "body-sm muted", style: "text-align: center;",
                        span { class: "jp", lang: "ja", style: "font-weight: 600; color: var(--ink);", "{sent.target_reading}" }
                        "  {sent.en_text}"
                    }
                }
            }

            button {
                r#type: "button",
                class: "btn btn-primary btn-block",
                disabled: !can_finish,
                onclick: move |_| {
                    state.complete_learn(&item_for_complete);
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
                                    state.route.set(AppRoute::Learn {
                                        item_id: next_card.item_id,
                                        in_session: true,
                                    });
                                }
                                SessionCardKind::Review(_) => {
                                    state.route.set(AppRoute::Practice { single_item: None });
                                }
                            }
                        } else {
                            state.active_session.set(None);
                            state.route.set(AppRoute::Practice {
                                single_item: Some((
                                    item_for_complete.id,
                                    kanji_core::SkillTrack::ContextReading,
                                )),
                            });
                        }
                    } else {
                        state.route.set(AppRoute::Practice {
                            single_item: Some((
                                item_for_complete.id,
                                if item_for_complete.has_writing_track() {
                                    kanji_core::SkillTrack::Writing
                                } else {
                                    kanji_core::SkillTrack::ContextReading
                                },
                            )),
                        });
                    }
                },
                if can_finish {
                    "Continue to practice"
                } else {
                    "Trace all strokes to continue"
                }
            }
        }
    }
}
