use crate::components::progress_bar::ProgressBar;
use crate::state::{AppRoute, AppState};
use chrono::Utc;
use dioxus::prelude::*;
use kanji_core::{
    build_today_session, compute_plan_projection, summarize_level, JlptLevel, SessionCardKind,
};

#[component]
pub fn DashboardView(mut state: AppState) -> Element {
    let manifest_opt = state.manifest.read().clone();
    let plan_opt = state.plan.read().clone();
    let snapshot = state.snapshot.read().clone();

    let (Some(manifest), Some(plan)) = (manifest_opt, plan_opt) else {
        return rsx! {
            section { class: "section",
                p { class: "body-sm muted", style: "margin: 0;", "Loading curriculum..." }
            }
        };
    };

    let now = Utc::now();
    let today = now.date_naive();
    let projection = compute_plan_projection(&plan, &manifest, &snapshot, today);
    let session_plan = build_today_session(&manifest, &snapshot, &projection, now, 60);

    let active_level = JlptLevel::ALL
        .into_iter()
        .find(|&lvl| {
            let s = summarize_level(&manifest, &snapshot, lvl, now);
            s.is_unlocked && s.readiness < 0.80 && lvl <= plan.target_level
        })
        .unwrap_or(plan.target_level);

    let level_summary = summarize_level(&manifest, &snapshot, active_level, now);
    let readiness_pct = level_summary.readiness * 100.0;
    let total_f = level_summary.total_items.max(1) as f32;
    let retained_ratio = level_summary.retained_count as f32 / total_f;
    let learning_ratio = level_summary.learning_count as f32 / total_f;

    let status_line = if active_level == JlptLevel::N5 {
        let h = &level_summary.stages[0];
        let k = &level_summary.stages[1];
        let j = &level_summary.stages[2];
        format!(
            "{}/{} hiragana, {}/{} katakana, {}/{} kanji retained ({} due)",
            h.retained_count,
            h.total_items,
            k.retained_count,
            k.total_items,
            j.retained_count,
            j.total_items,
            level_summary.due_count
        )
    } else {
        format!(
            "{}/{} retained, {} learning, {} new ({} due)",
            level_summary.retained_count,
            level_summary.total_items,
            level_summary.learning_count,
            level_summary.new_count,
            level_summary.due_count
        )
    };

    let has_session_items = !session_plan.cards.is_empty();
    let session_count = session_plan.cards.len();
    let due_count = session_plan.quota.total_due_reviews;
    let new_count = session_plan.quota.queued_new_items;
    let exam_label = plan.target_date.format("%b %-d, %Y").to_string();
    let target_summary = summarize_level(&manifest, &snapshot, plan.target_level, now);
    let target_pct = target_summary.readiness * 100.0;

    rsx! {
        div { class: "stack-md",
            // Hero readiness directly on the open notebook sheet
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
                p { class: "caption quiet tabular", style: "margin: 0;",
                    if active_level != plan.target_level {
                        "Goal {plan.target_level} ({target_pct:.1}% ready), exam {exam_label} ({projection.days_until_exam} days left)"
                    } else {
                        "Exam {exam_label} ({projection.days_until_exam} days left, {projection.pace.label().to_lowercase()} pace)"
                    }
                }
            }

            // Single primary action for today
            section { class: "section stack-xs",
                if has_session_items {
                    button {
                        r#type: "button",
                        class: "btn btn-primary btn-block tabular",
                        onclick: move |_| {
                            if let Some(first) = session_plan.cards.first().copied() {
                                for lvl in [first.stage.level(), active_level] {
                                    state.ensure_pack_async(lvl);
                                }
                                state.active_session.set(Some(session_plan.clone()));
                                state.session_index.set(0);
                                match first.kind {
                                    SessionCardKind::Learn => {
                                        state.route.set(AppRoute::Learn {
                                            item_id: first.item_id,
                                            in_session: true,
                                        });
                                    }
                                    SessionCardKind::Review(_) => {
                                        state.route.set(AppRoute::Practice { single_item: None });
                                    }
                                }
                            }
                        },
                        "Study today ({session_count})"
                    }
                    p { class: "caption quiet tabular", style: "margin: 0; text-align: center;",
                        "{due_count} reviews, {new_count} new (about {projection.estimated_daily_minutes} min daily plan)"
                    }
                } else {
                    p { class: "body-sm muted", style: "margin: 0;",
                        "Today's study is complete."
                    }
                }
            }

            // Active level stages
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

            // Upcoming milestone dates
            section { class: "section",
                h2 { class: "section-heading", "Projected milestones" }
                div {
                    for m in projection.milestones.iter().take(7) {
                        {
                            let stage_name = if m.stage.level() == JlptLevel::N5 {
                                format!("N5 {}", m.stage.label())
                            } else {
                                m.stage.label().to_string()
                            };
                            rsx! {
                                div { key: "{m.stage.code()}", class: "milestone-row tabular",
                                    span {
                                        class: if m.already_reached_gate { "muted" } else { "" },
                                        "{stage_name}"
                                    }
                                    span { class: "muted",
                                        if m.already_reached_gate {
                                            "Reached"
                                        } else {
                                            "{m.projected_unlock_date}"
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
