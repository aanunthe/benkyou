use crate::components::progress_bar::ProgressBar;
use crate::state::{AppRoute, AppState};
use chrono::Utc;
use dioxus::prelude::*;
use kanji_core::{summarize_level, JlptLevel};

#[component]
pub fn LevelsView(mut state: AppState) -> Element {
    let mut query = use_signal(String::new);
    let selected_level = *state.selected_level.read();

    let Some(manifest) = state.manifest.read().clone() else {
        return rsx! {
            section { class: "section",
                p { class: "body-sm muted", style: "margin: 0;", "Loading curriculum..." }
            }
        };
    };
    let snapshot = state.snapshot.read().clone();
    let now = Utc::now();
    let summary = summarize_level(&manifest, &snapshot, selected_level, now);
    let summary_pct = summary.readiness * 100.0;
    let q = query.read().trim().to_ascii_lowercase();

    rsx! {
        div { class: "stack-md",
            section { class: "section stack-sm",
                div { class: "index-bar",
                    for lvl in JlptLevel::ALL {
                        button {
                            key: "{lvl}",
                            r#type: "button",
                            class: if selected_level == lvl { "index-tab active" } else { "index-tab" },
                            onclick: move |_| {
                                state.selected_level.set(lvl);
                                state.ensure_pack_async(lvl);
                            },
                            "{lvl}"
                        }
                    }
                }

                div { class: "row-line tabular",
                    h1 { class: "page-title", "{selected_level}: {summary_pct:.1}% ready" }
                    span { class: "caption muted",
                        "{summary.retained_count}/{summary.total_items} retained"
                    }
                }
                ProgressBar {
                    retained_ratio: summary.retained_count as f32 / summary.total_items.max(1) as f32,
                    learning_ratio: summary.learning_count as f32 / summary.total_items.max(1) as f32,
                    show_gate_label: true,
                    slim: true,
                }
            }

            input {
                class: "input",
                placeholder: "Search character, reading, or meaning",
                value: "{query}",
                oninput: move |e| query.set(e.value()),
            }

            for st in &summary.stages {
                {
                    let stage = st.stage;
                    let entries = manifest.entries_in_stage(stage);
                    let filtered: Vec<_> = entries
                        .into_iter()
                        .filter(|e| {
                            q.is_empty()
                                || e.literal.contains(&q)
                                || e.primary_reading.to_lowercase().contains(&q)
                                || e.primary_meaning.to_lowercase().contains(&q)
                        })
                        .cloned()
                        .collect();
                    let locked = !st.is_unlocked;
                    let st_pct = st.readiness * 100.0;
                    let prereq_stage = stage.prerequisite().unwrap_or(stage);
                    let prereq_label = if prereq_stage.level() == JlptLevel::N5 {
                        format!("N5 {}", prereq_stage.label())
                    } else {
                        prereq_stage.label().to_string()
                    };

                    rsx! {
                        section { key: "{stage.code()}", class: "section",
                            div { class: "row-line",
                                div {
                                    span { style: "font-weight: 600; font-size: 1rem;", "{stage.label()}" }
                                    if locked {
                                        span { class: "state-note", style: "margin-left: 8px;", "Locked" }
                                    }
                                }
                                span { class: "caption muted tabular",
                                    "{st.retained_count}/{st.total_items} retained, {st_pct:.1}%"
                                }
                            }

                            if locked {
                                p { class: "body-sm muted", style: "margin: 0;",
                                    "Reach 80% in {prereq_label} to unlock this stage."
                                }
                            } else {
                                {
                                    let char_items: Vec<_> = filtered
                                        .iter()
                                        .filter(|e| {
                                            !matches!(
                                                e.kind,
                                                kanji_core::ItemKind::Grammar
                                                    | kanji_core::ItemKind::Vocab
                                            )
                                        })
                                        .cloned()
                                        .collect();
                                    let vocab_items: Vec<_> = filtered
                                        .iter()
                                        .filter(|e| e.kind == kanji_core::ItemKind::Vocab)
                                        .cloned()
                                        .collect();
                                    let grammar_items: Vec<_> = filtered
                                        .iter()
                                        .filter(|e| e.kind == kanji_core::ItemKind::Grammar)
                                        .cloned()
                                        .collect();
                                    rsx! {
                                        if !char_items.is_empty() {
                                            div { class: "char-grid",
                                                for entry in char_items.iter().take(120) {
                                                    {
                                                        let r = snapshot.entry_readiness(entry);
                                                        let cls = if r >= 0.85 {
                                                            "char-cell retained"
                                                        } else if r > 0.0 {
                                                            "char-cell learning"
                                                        } else {
                                                            "char-cell"
                                                        };
                                                        let item_id = entry.id;
                                                        let is_learned = snapshot.is_item_learned(entry);
                                                        let has_w = entry.has_writing_track();
                                                        let primary_t = entry.primary_track();
                                                        rsx! {
                                                            button {
                                                                key: "{entry.id.raw()}",
                                                                r#type: "button",
                                                                class: cls,
                                                                onclick: move |_| {
                                                                    state.ensure_pack_async(stage.level());
                                                                    if is_learned {
                                                                        state.route.set(AppRoute::Practice {
                                                                            single_item: Some((
                                                                                item_id,
                                                                                if has_w {
                                                                                    kanji_core::SkillTrack::Writing
                                                                                } else {
                                                                                    primary_t
                                                                                },
                                                                            )),
                                                                        });
                                                                    } else {
                                                                        state.route.set(AppRoute::Learn {
                                                                            item_id,
                                                                            in_session: false,
                                                                        });
                                                                    }
                                                                },
                                                                span { class: "glyph", lang: "ja", "{entry.literal}" }
                                                                span { class: "sub", "{entry.primary_reading}" }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            if char_items.len() > 120 {
                                                div { class: "caption quiet",
                                                    "Showing 120 of {char_items.len()} characters. Search above to narrow down."
                                                }
                                            }
                                        }
                                        if !vocab_items.is_empty() {
                                            div { class: "stack-xs", style: "margin-top: 8px;",
                                                h3 { class: "section-heading", "Vocabulary ({vocab_items.len()})" }
                                                div { class: "grammar-list",
                                                    for entry in vocab_items.iter().take(120) {
                                                        {
                                                            let r = snapshot.entry_readiness(entry);
                                                            let cls = if r >= 0.85 {
                                                                "grammar-row retained"
                                                            } else if r > 0.0 {
                                                                "grammar-row learning"
                                                            } else {
                                                                "grammar-row"
                                                            };
                                                            let item_id = entry.id;
                                                            let is_learned = snapshot.is_item_learned(entry);
                                                            rsx! {
                                                                button {
                                                                    key: "{entry.id.raw()}",
                                                                    r#type: "button",
                                                                    class: cls,
                                                                    onclick: move |_| {
                                                                        state.ensure_pack_async(stage.level());
                                                                        if is_learned {
                                                                            state.route.set(AppRoute::Practice {
                                                                                single_item: Some((
                                                                                    item_id,
                                                                                    kanji_core::SkillTrack::ContextReading,
                                                                                )),
                                                                            });
                                                                        } else {
                                                                            state.route.set(AppRoute::Learn {
                                                                                item_id,
                                                                                in_session: false,
                                                                            });
                                                                        }
                                                                    },
                                                                    div { class: "row-line",
                                                                        span { class: "jp", lang: "ja", style: "font-weight: 600;", "{entry.literal}" }
                                                                        span { class: "caption quiet jp", lang: "ja", "{entry.primary_reading}" }
                                                                    }
                                                                    span { class: "caption muted", "{entry.primary_meaning}" }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        if !grammar_items.is_empty() {
                                            div { class: "stack-xs", style: "margin-top: 8px;",
                                                h3 { class: "section-heading", "Grammar ({grammar_items.len()})" }
                                                div { class: "grammar-list",
                                                    for entry in grammar_items.iter() {
                                                        {
                                                            let r = snapshot.entry_readiness(entry);
                                                            let cls = if r >= 0.85 {
                                                                "grammar-row retained"
                                                            } else if r > 0.0 {
                                                                "grammar-row learning"
                                                            } else {
                                                                "grammar-row"
                                                            };
                                                            let item_id = entry.id;
                                                            let is_learned = snapshot.is_item_learned(entry);
                                                            rsx! {
                                                                button {
                                                                    key: "{entry.id.raw()}",
                                                                    r#type: "button",
                                                                    class: cls,
                                                                    onclick: move |_| {
                                                                        state.ensure_pack_async(stage.level());
                                                                        if is_learned {
                                                                            state.route.set(AppRoute::Practice {
                                                                                single_item: Some((
                                                                                    item_id,
                                                                                    kanji_core::SkillTrack::Grammar,
                                                                                )),
                                                                            });
                                                                        } else {
                                                                            state.route.set(AppRoute::Learn {
                                                                                item_id,
                                                                                in_session: false,
                                                                            });
                                                                        }
                                                                    },
                                                                    span { class: "jp", lang: "ja", style: "font-weight: 600;", "{entry.literal}" }
                                                                    span { class: "caption muted", "{entry.primary_meaning}" }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
