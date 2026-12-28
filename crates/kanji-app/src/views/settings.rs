use crate::platform;
use crate::state::AppState;
use chrono::{NaiveDate, Utc};
use dioxus::prelude::*;
use kanji_core::{compute_plan_projection, CertificationPlan, JlptLevel, ThemeMode};

#[component]
pub fn SettingsView(mut state: AppState) -> Element {
    let today = Utc::now().date_naive();
    let cur_plan = state.plan.read().clone();
    let mut target_level = use_signal(|| {
        cur_plan
            .as_ref()
            .map(|p| p.target_level)
            .unwrap_or(JlptLevel::N5)
    });
    let mut date_input = use_signal(|| {
        cur_plan
            .as_ref()
            .map(|p| p.target_date.format("%Y-%m-%d").to_string())
            .unwrap_or_else(|| {
                (today + chrono::Duration::days(180))
                    .format("%Y-%m-%d")
                    .to_string()
            })
    });
    let mut backup_open = use_signal(|| false);
    let mut backup_json_text = use_signal(String::new);
    let mut backup_notice = use_signal(|| Option::<(String, bool)>::None);

    let manifest_opt = state.manifest.read().clone();
    let snapshot = state.snapshot.read().clone();
    let parsed_date = NaiveDate::parse_from_str(&date_input.read(), "%Y-%m-%d")
        .ok()
        .filter(|&d| d > today);

    let live_proj = match (&manifest_opt, parsed_date) {
        (Some(m), Some(d)) => {
            let p = CertificationPlan::new(*target_level.read(), d, Utc::now());
            Some(compute_plan_projection(&p, m, &snapshot, today))
        }
        _ => None,
    };

    let theme = *state.theme.read();
    let exam_history = state.load_exam_records();

    rsx! {
        div { class: "stack-md",
            section { class: "section",
                h1 { class: "page-title", "Settings" }
            }

            // Theme toggle (moved cleanly out of the deleted sticky header)
            section { class: "section",
                h2 { class: "section-heading", "Appearance" }
                div { class: "index-bar two-col",
                    button {
                        r#type: "button",
                        class: if theme == ThemeMode::WashiLight { "index-tab active" } else { "index-tab" },
                        onclick: move |_| {
                            if *state.theme.read() != ThemeMode::WashiLight {
                                state.toggle_theme();
                            }
                        },
                        "Light"
                    }
                    button {
                        r#type: "button",
                        class: if theme == ThemeMode::SumiDark { "index-tab active" } else { "index-tab" },
                        onclick: move |_| {
                            if *state.theme.read() != ThemeMode::SumiDark {
                                state.toggle_theme();
                            }
                        },
                        "Dark"
                    }
                }
            }

            // Study plan editor
            section { class: "section",
                h2 { class: "section-heading", "Study plan" }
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
                div { class: "row-between",
                    label { class: "body-sm muted", r#for: "settings-date", "Exam date" }
                    input {
                        id: "settings-date",
                        class: "input date-inline tabular",
                        r#type: "date",
                        value: "{date_input}",
                        oninput: move |e| date_input.set(e.value()),
                    }
                }
                if let Some(proj) = live_proj {
                    div { class: "caption muted tabular",
                        "{proj.new_items_per_day} new per day, about {proj.projected_daily_reviews} reviews, {proj.estimated_daily_minutes} min daily ({proj.pace.label().to_lowercase()})"
                    }
                }
                button {
                    r#type: "button",
                    class: "btn btn-primary",
                    style: "align-self: flex-start;",
                    disabled: parsed_date.is_none(),
                    onclick: move |_| {
                        if let Some(d) = parsed_date {
                            let plan = CertificationPlan::new(*target_level.read(), d, Utc::now());
                            state.save_plan(plan);
                            state.set_banner("Plan saved.", false);
                        }
                    },
                    "Save plan"
                }
            }

            // Offline JSON backup (textarea stays hidden until user opens restore or exports)
            section { class: "section",
                h2 { class: "section-heading", "Backup" }
                p { class: "caption muted", style: "margin: 0;",
                    "Progress stays on this device. Export a JSON file to move it to another phone."
                }
                div { class: "two-btn-row",
                    button {
                        r#type: "button",
                        class: "btn",
                        onclick: move |_| {
                            match state.export_backup_json() {
                                Ok(json) => {
                                    backup_json_text.set(json.clone());
                                    backup_open.set(true);
                                    let downloaded = platform::trigger_json_download("benkyou-backup.json", &json);
                                    let msg = if downloaded {
                                        "Exported benkyou-backup.json."
                                    } else {
                                        "Backup ready below to copy."
                                    };
                                    backup_notice.set(Some((msg.into(), false)));
                                }
                                Err(err) => backup_notice.set(Some((err, true))),
                            }
                        },
                        "Export backup"
                    }
                    button {
                        r#type: "button",
                        class: "btn",
                        onclick: move |_| {
                            let next = !*backup_open.read();
                            backup_open.set(next);
                        },
                        if *backup_open.read() { "Hide JSON" } else { "Restore backup" }
                    }
                }
                if *backup_open.read() {
                    textarea {
                        class: "textarea",
                        placeholder: "Paste exported backup JSON here",
                        value: "{backup_json_text}",
                        oninput: move |e| backup_json_text.set(e.value()),
                    }
                    button {
                        r#type: "button",
                        class: "btn btn-primary",
                        style: "align-self: flex-start;",
                        disabled: backup_json_text.read().trim().is_empty(),
                        onclick: move |_| {
                            let raw = backup_json_text.read().clone();
                            match state.import_backup_json(&raw) {
                                Ok(()) => backup_notice.set(Some(("Backup restored.".into(), false))),
                                Err(err) => backup_notice.set(Some((format!("Could not restore backup: {err}"), true))),
                            }
                        },
                        "Restore"
                    }
                }
                if let Some((msg, is_err)) = backup_notice.read().as_ref() {
                    div {
                        class: if *is_err { "notice error" } else { "notice ok" },
                        "{msg}"
                    }
                }
            }

            if !exam_history.is_empty() {
                section { class: "section",
                    h2 { class: "section-heading", "Mastery exams" }
                    div {
                        for (i, rec) in exam_history.iter().rev().take(10).enumerate() {
                            {
                                let w_pct = rec.writing_accuracy * 100.0;
                                let r_pct = rec.reading_accuracy * 100.0;
                                let status = if rec.passed { "Passed" } else { "Not passed" };
                                let stage_label = if rec.stage.level() == JlptLevel::N5 {
                                    format!("N5 {}", rec.stage.label())
                                } else {
                                    rec.stage.label().to_string()
                                };
                                rsx! {
                                    div { key: "{i}", class: "milestone-row tabular",
                                        span { "{stage_label}" }
                                        span { class: "muted",
                                            "W {w_pct:.0}%, R {r_pct:.0}% ({status})"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Quiet colophon
            section { class: "section",
                h2 { class: "section-heading", "About and data credits" }
                div { class: "caption muted tabular",
                    {format!("Benkyou v{}", env!("CARGO_PKG_VERSION"))}
                }
                if let Some(m) = manifest_opt {
                    div { class: "caption muted tabular",
                        "{m.entries.len()} characters and kana drills, {m.total_sentences} contextual sentences and compounds, stored offline."
                    }
                }
                div { class: "caption quiet",
                    "Code licensed under Apache-2.0. Offline data packs (CC BY-SA 4.0) combine KanjiVG (Ulrich Apel, CC BY-SA 3.0), KANJIDIC2 and JMdict (EDRDG, CC BY-SA 4.0), JmdictFurigana (Doublevil, CC BY-SA 4.0), Tatoeba (CC BY 2.0 FR), and Jonathan Waller JLPT lists (CC BY) via davidluzgouveia/kanji-data (MIT). Font: Klee One (SIL OFL 1.1)."
                }
            }
        }
    }
}
