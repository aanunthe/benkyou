use crate::platform;
use crate::state::{AppRoute, AppState, OnboardingStep};
use chrono::{NaiveDate, Utc};
use dioxus::prelude::*;
use kanji_core::{
    upcoming_jlpt_dates, JlptLevel, ALL_WEEKDAYS_MASK, MAX_REMINDER_SLOTS, ReminderSettings,
};

const DAY_LABELS: [&str; 7] = ["M", "T", "W", "T", "F", "S", "S"];

fn parse_hhmm(raw: &str) -> Option<(u8, u8)> {
    let (h, m) = raw.trim().split_once(':')?;
    let hour: u8 = h.parse().ok()?;
    let minute: u8 = m.parse().ok()?;
    if hour <= 23 && minute <= 59 {
        Some((hour, minute))
    } else {
        None
    }
}

#[component]
pub fn OnboardingView(mut state: AppState, step: OnboardingStep) -> Element {
    let mut draft_reminders = use_signal(ReminderSettings::default);
    let mut draft_target_level = use_signal(|| JlptLevel::N5);
    let mut draft_exam_date = use_signal(String::new);
    let mut notice = use_signal(|| Option::<(String, bool)>::None);
    let native_notify = platform::supports_native_notifications();
    let quick_dates = upcoming_jlpt_dates(Utc::now().date_naive(), 4);

    let mut finish_onboarding = move |enable_reminders: bool| {
        let raw_date = draft_exam_date.read().trim().to_string();
        let exam_goal = if raw_date.is_empty() {
            None
        } else {
            match NaiveDate::parse_from_str(&raw_date, "%Y-%m-%d") {
                Ok(d) => Some((*draft_target_level.read(), d)),
                Err(_) => {
                    notice.set(Some((
                        "Pick a valid exam date (YYYY-MM-DD) or clear it.".into(),
                        true,
                    )));
                    return;
                }
            }
        };
        let mut settings = draft_reminders.read().clone();
        settings.enabled = enable_reminders;
        if let Err(err) = state.complete_onboarding(settings, exam_goal) {
            notice.set(Some((err, true)));
        }
    };

    match step {
        OnboardingStep::Privacy => rsx! {
            div { class: "onboard-shell stack-md",
                div { class: "row-between",
                    span { class: "caption quiet tabular", "1 of 2" }
                    span { class: "caption muted", "Privacy" }
                }

                div { class: "onboard-hero",
                    div { class: "onboard-glyph jp", lang: "ja", "勉強" }
                    h1 { class: "page-title", "Welcome to Benkyou" }
                    p { class: "body-sm muted", style: "margin: 0;",
                        "Offline Japanese writing, reading, kana, kanji, and grammar practice — starting from N5."
                    }
                }

                section { class: "onboard-card stack-sm",
                    h2 { class: "section-heading", style: "color: var(--ink);",
                        "What Benkyou tracks: nothing."
                    }
                    ul { class: "onboard-list body-sm muted",
                        li { "Zero tracking, zero telemetry, zero analytics, and zero accounts." }
                        li { "Your progress, stroke practice, adaptive pace, reminders, and backups stay 100% local on this device." }
                        li { "Optional update check only: once on launch, Benkyou can read public GitHub Releases metadata to let you know when a newer version is out. No personal or study data is sent, and you can turn it off anytime in Settings." }
                    }
                }

                div { class: "onboard-actions stack-xs",
                    button {
                        r#type: "button",
                        class: "btn btn-primary btn-block",
                        onclick: move |_| {
                            state.navigate_to(AppRoute::Onboarding {
                                step: OnboardingStep::Reminders,
                            });
                        },
                        "Continue"
                    }
                }
            }
        },

        OnboardingStep::Reminders => {
            let draft = draft_reminders.read().clone();
            let has_slots = !draft.slots.is_empty();

            rsx! {
                div { class: "onboard-shell stack-md",
                    div { class: "focus-bar",
                        button {
                            r#type: "button",
                            class: "btn-text",
                            onclick: move |_| {
                                let _ = state.go_back();
                            },
                            "Back"
                        }
                        span { class: "caption quiet tabular", "2 of 2" }
                    }

                    div { class: "stack-xs",
                        h1 { class: "page-title", "Practice reminders" }
                        p { class: "body-sm muted", style: "margin: 0;",
                            if native_notify {
                                "Optional cheering reminders scheduled offline on your device. Change or remove them anytime."
                            } else {
                                "Set your preferred study schedule now — native notifications run on Android and iOS."
                            }
                        }
                    }

                    section { class: "stack-sm",
                        if draft.slots.is_empty() {
                            p { class: "caption quiet", style: "margin: 0;",
                                "No reminder times set."
                            }
                        } else {
                            div { class: "stack-xs",
                                for slot in &draft.slots {
                                    {
                                        let slot_id = slot.id;
                                        let time_val = slot.format_hhmm();
                                        let mask = slot.weekdays_mask;
                                        rsx! {
                                            div { key: "{slot_id}", class: "reminder-row",
                                                div { class: "row-between",
                                                    input {
                                                        r#type: "time",
                                                        class: "time-input tabular",
                                                        value: "{time_val}",
                                                        "aria-label": "Reminder time",
                                                        onchange: move |e| {
                                                            if let Some((h, m)) = parse_hhmm(&e.value()) {
                                                                draft_reminders
                                                                    .write()
                                                                    .update_slot_time(slot_id, h, m);
                                                            }
                                                        },
                                                    }
                                                    button {
                                                        r#type: "button",
                                                        class: "btn-text",
                                                        onclick: move |_| {
                                                            draft_reminders.write().remove_slot(slot_id);
                                                        },
                                                        "Remove"
                                                    }
                                                }
                                                div { class: "day-pills",
                                                    for (day_idx, label) in DAY_LABELS.iter().enumerate() {
                                                        {
                                                            let active = (mask & (1u8 << day_idx)) != 0;
                                                            rsx! {
                                                                button {
                                                                    key: "{slot_id}-{day_idx}",
                                                                    r#type: "button",
                                                                    class: if active { "day-pill active" } else { "day-pill" },
                                                                    "aria-pressed": if active { "true" } else { "false" },
                                                                    onclick: move |_| {
                                                                        draft_reminders
                                                                            .write()
                                                                            .toggle_slot_day(slot_id, day_idx);
                                                                    },
                                                                    "{label}"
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

                        button {
                            r#type: "button",
                            class: "btn",
                            style: "align-self: flex-start;",
                            disabled: draft.slots.len() >= MAX_REMINDER_SLOTS,
                            onclick: move |_| {
                                let mut next = draft_reminders.write();
                                let default_hour = match next.slots.len() {
                                    0 => 19,
                                    1 => 8,
                                    _ => 12,
                                };
                                next.add_slot(default_hour, 30, ALL_WEEKDAYS_MASK);
                            },
                        "+ Add reminder"
                    }
                    }

                    section { class: "stack-sm",
                        h2 { class: "section-heading", "Target JLPT exam (optional)" }
                        p { class: "caption muted", style: "margin: 0;",
                            "Pick a target level and exam date if you have one — you still start at N5, and Benkyou paces your sessions silently."
                        }
                        div { class: "chip-row",
                            for lvl in JlptLevel::ALL {
                                {
                                    let is_active = *draft_target_level.read() == lvl;
                                    rsx! {
                                        button {
                                            key: "onb-{lvl.code()}",
                                            r#type: "button",
                                            class: if is_active { "filter-chip active" } else { "filter-chip" },
                                            "aria-pressed": if is_active { "true" } else { "false" },
                                            onclick: move |_| draft_target_level.set(lvl),
                                            "{lvl}"
                                        }
                                    }
                                }
                            }
                        }
                        div { class: "date-row",
                            input {
                                r#type: "date",
                                class: "date-input tabular",
                                value: "{draft_exam_date}",
                                "aria-label": "Target JLPT exam date",
                                oninput: move |e| draft_exam_date.set(e.value()),
                            }
                            if !draft_exam_date.read().is_empty() {
                                button {
                                    r#type: "button",
                                    class: "btn",
                                    onclick: move |_| draft_exam_date.set(String::new()),
                                    "Clear"
                                }
                            }
                        }
                        div { class: "chip-row",
                            for qd in quick_dates {
                                {
                                    let qd_str = qd.format("%Y-%m-%d").to_string();
                                    let qd_label = qd.format("%b %d, %Y").to_string();
                                    rsx! {
                                        button {
                                            key: "onb-{qd_str}",
                                            r#type: "button",
                                            class: "filter-chip",
                                            onclick: move |_| draft_exam_date.set(qd_str.clone()),
                                            "{qd_label}"
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if let Some((msg, is_err)) = notice.read().as_ref() {
                        div {
                            class: if *is_err { "notice error" } else { "notice ok" },
                            "{msg}"
                        }
                    }

                    div { class: "onboard-actions stack-xs",
                        if has_slots {
                            button {
                                r#type: "button",
                                class: "btn btn-primary btn-block",
                                onclick: move |_| finish_onboarding(true),
                                "Enable reminders & start"
                            }
                            button {
                                r#type: "button",
                                class: "btn btn-block",
                                onclick: move |_| finish_onboarding(false),
                                "Not now"
                            }
                        } else {
                            button {
                                r#type: "button",
                                class: "btn btn-primary btn-block",
                                onclick: move |_| finish_onboarding(false),
                                "Start studying"
                            }
                        }
                    }
                }
            }
        }
    }
}
