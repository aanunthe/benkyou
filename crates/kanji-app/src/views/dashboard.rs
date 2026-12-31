use crate::components::progress_bar::ProgressBar;
use crate::state::{AppRoute, AppState};
use chrono::Utc;
use dioxus::prelude::*;
use kanji_core::{
    build_adaptive_session, build_intensive_drill, build_weak_spot_gauntlet,
    build_word_of_day_pool, kana_breakdown_for, pick_word_for_time, summarize_all_levels, CardKey,
    DailySessionPlan, ItemId, JlptLevel, SessionCardKind, SkillTrack, GATE_THRESHOLD,
};

fn launch_session(mut state: AppState, session: DailySessionPlan, fallback_level: JlptLevel) {
    if let Some(first) = session.cards.first().copied() {
        for lvl in [first.stage.level(), fallback_level] {
            state.ensure_pack_async(lvl);
        }
        state.active_session.set(Some(session));
        state.session_index.set(0);
        match first.kind {
            SessionCardKind::Learn => {
                state.navigate_to(AppRoute::Learn {
                    item_id: first.item_id,
                    in_session: true,
                });
            }
            SessionCardKind::Review(_) => {
                state.navigate_to(AppRoute::Practice { single_item: None });
            }
        }
    }
}

#[component]
pub fn DashboardView(mut state: AppState) -> Element {
    let mut wotd_offset = use_signal(|| 0usize);

    // Recompute full-corpus summaries & pools only when manifest, progress, adaptive state, or exam goal changes.
    let cached = use_memo(move || {
        let manifest = state.manifest.read().clone()?;
        let snapshot = state.snapshot.read();
        let adaptive = state.adaptive.read();
        let plan = state.plan.read();
        let now = Utc::now();
        let session_plan =
            build_adaptive_session(&manifest, &snapshot, &adaptive, plan.as_ref(), now, 40);
        let intensive_plan =
            build_intensive_drill(&manifest, &snapshot, &adaptive, plan.as_ref(), now, 30);
        let gauntlet_plan = build_weak_spot_gauntlet(&manifest, &snapshot, &adaptive, 24);
        let level_rows = summarize_all_levels(&manifest, &snapshot, now);
        let wotd_pool = build_word_of_day_pool(&manifest, &snapshot, now, 240);
        Some((
            session_plan,
            intensive_plan,
            gauntlet_plan,
            level_rows,
            wotd_pool,
        ))
    });

    let Some((session_plan, intensive_plan, gauntlet_plan, level_rows, wotd_pool)) =
        cached.read().clone()
    else {
        return rsx! {
            section { class: "section",
                p { class: "body-sm muted", style: "margin: 0;", "Loading curriculum..." }
            }
        };
    };

    // Always progress strictly from N5 upward; never allow skipping stages.
    let level_summary = level_rows
        .iter()
        .find(|s| s.is_unlocked && s.readiness < GATE_THRESHOLD)
        .unwrap_or(&level_rows[4]);
    let active_level = level_summary.level;
    let readiness_pct = level_summary.readiness * 100.0;
    let total_f = level_summary.total_items.max(1) as f32;
    let retained_ratio = level_summary.retained_count as f32 / total_f;
    let learning_ratio = level_summary.learning_count as f32 / total_f;

    let status_line = if active_level == JlptLevel::N5 {
        let h = &level_summary.stages[0];
        let k = &level_summary.stages[1];
        let j = &level_summary.stages[2];
        format!(
            "{}/{} hiragana, {}/{} katakana, {}/{} kanji, vocab & grammar retained",
            h.retained_count,
            h.total_items,
            k.retained_count,
            k.total_items,
            j.retained_count,
            j.total_items
        )
    } else {
        format!(
            "{}/{} retained, {} in progress, {} unseen",
            level_summary.retained_count,
            level_summary.total_items,
            level_summary.learning_count,
            level_summary.new_count
        )
    };

    let session_count = session_plan.cards.len();
    let has_session = session_count > 0;
    let has_intensive = !intensive_plan.cards.is_empty();
    let has_gauntlet = gauntlet_plan.cards.len() >= 4;
    let due_count = session_plan.quota.total_due_reviews;
    let retained_total: usize = level_rows.iter().map(|ls| ls.retained_count).sum();
    let in_progress_total: usize = level_rows.iter().map(|ls| ls.learning_count).sum();

    let wotd_entry = pick_word_for_time(&wotd_pool.words, Utc::now(), *wotd_offset.read()).cloned();
    let wotd_learned = {
        let snapshot = state.snapshot.read();
        wotd_entry.as_ref().is_some_and(|w| {
            let id = ItemId::new(w.item_id);
            let track = if w.is_vocab {
                SkillTrack::ContextReading
            } else {
                SkillTrack::Writing
            };
            snapshot.cards.contains_key(&CardKey::new(id, track))
                || snapshot
                    .cards
                    .contains_key(&CardKey::new(id, SkillTrack::ContextReading))
        })
    };

    rsx! {
        div { class: "dash-grid",
            div { class: "dash-primary stack-md",
                section { class: "section readiness-hero",
                    p { class: "readiness-level", "{active_level}" }
                    h1 { class: "readiness-figure tabular", "{readiness_pct:.1}% ready" }
                    ProgressBar {
                        retained_ratio,
                        learning_ratio,
                        show_gate_label: true,
                    }
                    p { class: "body-sm muted tabular", style: "margin: 2px 0 0;",
                        "{status_line}"
                    }
                }

                section { class: "section stack-sm",
                    div { class: "ledger tabular",
                        div { class: "ledger-cell",
                            div { class: "ledger-num", "{due_count}" }
                            div { class: "ledger-label", "due now" }
                        }
                        div { class: "ledger-cell",
                            div { class: "ledger-num", "{retained_total}" }
                            div { class: "ledger-label", "retained" }
                        }
                        div { class: "ledger-cell",
                            div { class: "ledger-num", "{in_progress_total}" }
                            div { class: "ledger-label", "in progress" }
                        }
                    }

                    if has_session {
                        button {
                            r#type: "button",
                            class: "btn btn-primary btn-block tabular",
                            onclick: move |_| {
                                launch_session(state, session_plan.clone(), active_level);
                            },
                            "Study now ({session_count})"
                        }
                    }
                    div { class: "drill-row",
                        if has_intensive {
                            button {
                                r#type: "button",
                                class: if has_session { "btn" } else { "btn btn-primary" },
                                onclick: move |_| {
                                    launch_session(state, intensive_plan.clone(), active_level);
                                },
                                "Extra practice"
                            }
                        }
                        if has_gauntlet {
                            button {
                                r#type: "button",
                                class: "btn",
                                onclick: move |_| {
                                    launch_session(state, gauntlet_plan.clone(), active_level);
                                },
                                "Weak spots"
                            }
                        }
                        button {
                            r#type: "button",
                            class: "btn",
                            onclick: move |_| {
                                state.navigate_to(AppRoute::Conjugation);
                            },
                            "Conjugation"
                        }
                        button {
                            r#type: "button",
                            class: "btn",
                            onclick: move |_| {
                                state.navigate_to(AppRoute::Reading);
                            },
                            "Reading"
                        }
                    }
                }

                if let Some(word) = wotd_entry {
                    section { class: "section wotd-card",
                        div { class: "row-between",
                            span { class: "wotd-label",
                                {format!("WORD OF THE DAY · {}", word.level)}
                            }
                            div { class: "wotd-meta",
                                span { class: "caption quiet", "Rotates every 4h" }
                                button {
                                    r#type: "button",
                                    class: "wotd-next-btn",
                                    "aria-label": "Next word",
                                    title: "Show another word",
                                    onclick: move |e| {
                                        e.stop_propagation();
                                        let next = wotd_offset.read().wrapping_add(1);
                                        wotd_offset.set(next);
                                    },
                                    "↻"
                                }
                            }
                        }
                        button {
                            r#type: "button",
                            class: "wotd-body",
                            onclick: move |_| {
                                state.open_word_item(ItemId::new(word.item_id));
                            },
                            div { class: "wotd-word jp", lang: "ja", "{word.word}" }
                            div { class: "wotd-reading",
                                span { class: "jp", lang: "ja", "{word.kana}" }
                                span { class: "muted", " · {word.romaji}" }
                            }
                            {
                                let wotd_breakdown = kana_breakdown_for(&word.word, &word.kana);
                                if !wotd_breakdown.is_empty() {
                                    rsx! {
                                        div { class: "caption quiet jp", lang: "ja", "{wotd_breakdown}" }
                                    }
                                } else {
                                    rsx! {}
                                }
                            }
                            div { class: "wotd-meaning", "{word.english}" }
                            div { class: "wotd-cta caption quiet",
                                if wotd_learned { "Tap to practice →" } else { "Tap to learn →" }
                            }
                        }
                    }
                }
            }

            div { class: "dash-secondary stack-md",
                section { class: "section",
                    h2 { class: "section-heading", "{active_level} stages" }
                    div {
                        for st in &level_summary.stages {
                            {
                                let st_pct = st.readiness * 100.0;
                                let tf = st.total_items.max(1) as f32;
                                let r_rat = st.retained_count as f32 / tf;
                                let l_rat = st.learning_count as f32 / tf;
                                let stage_val = st.stage;
                                let is_locked = !st.is_unlocked;
                                rsx! {
                                    div { key: "{stage_val.code()}", class: "row-item",
                                        div { class: "row-line",
                                            div {
                                                span { style: "font-weight: 600;", "{stage_val.label()}" }
                                                if is_locked {
                                                    span { class: "state-note", style: "margin-left: 8px;", "Locked" }
                                                }
                                            }
                                            span { class: "caption muted tabular",
                                                "{st.retained_count}/{st.total_items} retained, {st_pct:.1}%"
                                            }
                                        }
                                        ProgressBar {
                                            retained_ratio: r_rat,
                                            learning_ratio: l_rat,
                                            show_gate_label: false,
                                            slim: true,
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                section { class: "section",
                    h2 { class: "section-heading", "JLPT progression" }
                    div {
                        for ls in &level_rows {
                            {
                                let pct = ls.readiness * 100.0;
                                let state_txt = if ls.readiness >= GATE_THRESHOLD {
                                    "Cleared"
                                } else if ls.is_unlocked {
                                    "Active"
                                } else {
                                    "Locked"
                                };
                                rsx! {
                                    div { key: "{ls.level.code()}", class: "milestone-row tabular",
                                        span {
                                            class: if ls.is_unlocked { "" } else { "muted" },
                                            "{ls.level} ({ls.total_items})"
                                        }
                                        span { class: "muted",
                                            "{pct:.1}% ({state_txt})"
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
