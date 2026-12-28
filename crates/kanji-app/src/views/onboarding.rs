use crate::state::{AppRoute, AppState};
use chrono::{Duration, NaiveDate, Utc};
use dioxus::prelude::*;
use kanji_core::{
    compute_plan_projection, upcoming_jlpt_dates, CertificationPlan, JlptLevel, PaceAssessment,
};

#[component]
pub fn OnboardingView(mut state: AppState) -> Element {
    let today = Utc::now().date_naive();
    let presets = upcoming_jlpt_dates(today, 4);
    let default_date = presets.get(1).copied().unwrap_or(today + Duration::days(180));

    let mut target_level = use_signal(|| {
        state
            .plan
            .read()
            .as_ref()
            .map(|p| p.target_level)
            .unwrap_or(JlptLevel::N5)
    });
    let mut target_date = use_signal(|| {
        state
            .plan
            .read()
            .as_ref()
            .map(|p| p.target_date)
            .unwrap_or(default_date)
    });
    let mut date_text = use_signal(|| target_date.read().format("%Y-%m-%d").to_string());

    let manifest_opt = state.manifest.read().clone();
    let snapshot = state.snapshot.read().clone();

    let draft_plan = CertificationPlan::new(*target_level.read(), *target_date.read(), Utc::now());
    let projection = manifest_opt
        .as_ref()
        .map(|m| compute_plan_projection(&draft_plan, m, &snapshot, today));

    rsx! {
        div { class: "stack-md",
            section { class: "section stack-xs",
                h1 { class: "page-title", "Set your JLPT goal" }
                p { class: "body-sm muted", style: "margin: 0;",
                    "Your daily pace and unlock dates are calculated directly on this device."
                }
            }

            section { class: "section",
                h2 { class: "section-heading", "Target level" }
                div { class: "index-bar",
                    for lvl in JlptLevel::ALL {
                        button {
                            key: "{lvl}",
                            r#type: "button",
                            class: if *target_level.read() == lvl { "index-tab active" } else { "index-tab" },
                            onclick: move |_| target_level.set(lvl),
                            "{lvl}"
                        }
                    }
                }
                p { class: "caption quiet", style: "margin: 0;",
                    "N5 covers hiragana, katakana, then N5 kanji. Each stage unlocks at 80% readiness or by passing its mastery exam."
                }
            }

            section { class: "section",
                h2 { class: "section-heading", "Exam date" }
                div { class: "choice-row",
                    for d in presets.iter().copied() {
                        {
                            let ds = d.format("%b %Y").to_string();
                            let iso = d.format("%Y-%m-%d").to_string();
                            let is_sel = *target_date.read() == d;
                            rsx! {
                                button {
                                    key: "{iso}",
                                    r#type: "button",
                                    class: if is_sel { "choice-btn active tabular" } else { "choice-btn tabular" },
                                    onclick: move |_| {
                                        target_date.set(d);
                                        date_text.set(iso.clone());
                                    },
                                    "{ds}"
                                }
                            }
                        }
                    }
                }
                div { class: "row-between",
                    label { class: "caption muted", r#for: "onboard-date", "Custom date" }
                    input {
                        id: "onboard-date",
                        class: "input date-inline tabular",
                        r#type: "date",
                        value: "{date_text}",
                        oninput: move |e| {
                            let v = e.value();
                            date_text.set(v.clone());
                            if let Ok(parsed) = NaiveDate::parse_from_str(&v, "%Y-%m-%d") {
                                if parsed > today {
                                    target_date.set(parsed);
                                }
                            }
                        }
                    }
                }
            }

            if let Some(proj) = projection {
                section { class: "section",
                    div { class: "row-line",
                        h2 { class: "section-heading", "Daily pace" }
                        span { class: "caption muted", "{proj.pace.label()}" }
                    }

                    div { class: "ledger tabular",
                        div { class: "ledger-cell",
                            div { class: "ledger-num", "{proj.new_items_per_day}" }
                            div { class: "ledger-label", "new per day" }
                        }
                        div { class: "ledger-cell",
                            div { class: "ledger-num", "~{proj.projected_daily_reviews}" }
                            div { class: "ledger-label", "reviews per day" }
                        }
                        div { class: "ledger-cell",
                            div { class: "ledger-num", "{proj.estimated_daily_minutes}m" }
                            div { class: "ledger-label", "est. daily time" }
                        }
                    }

                    div {
                        class: match proj.pace {
                            PaceAssessment::Sustainable => "notice ok",
                            PaceAssessment::Intensive => "notice warn",
                            PaceAssessment::Aggressive | PaceAssessment::Unrealistic => "notice error",
                        },
                        "{proj.pace.summary()} {proj.remaining_unlearned_items} items across {proj.learning_days} learning days with {proj.consolidation_days} review days before {proj.target_date}."
                    }

                    div {
                        for m in &proj.milestones {
                            {
                                let stage_name = if m.stage.level() == JlptLevel::N5 {
                                    format!("N5 {}", m.stage.label())
                                } else {
                                    m.stage.label().to_string()
                                };
                                rsx! {
                                    div { key: "{m.stage.code()}", class: "milestone-row tabular",
                                        span { "{stage_name} ({m.total_items})" }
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

            section { class: "section", style: "padding-top: 8px; border-top: none;",
                button {
                    r#type: "button",
                    class: "btn btn-primary btn-block",
                    disabled: manifest_opt.is_none(),
                    onclick: move |_| {
                        let plan = CertificationPlan::new(*target_level.read(), *target_date.read(), Utc::now());
                        state.selected_level.set(plan.target_level);
                        state.save_plan(plan);
                        state.ensure_pack_async(JlptLevel::N5);
                        state.route.set(AppRoute::Dashboard);
                    },
                    "Start plan"
                }
            }
        }
    }
}
