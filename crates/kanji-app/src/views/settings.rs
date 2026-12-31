use crate::platform;
use crate::state::AppState;
use chrono::{NaiveDate, Utc};
use dioxus::prelude::*;
use kanji_core::{
    parse_github_release_status, upcoming_jlpt_dates, JlptLevel, ALL_WEEKDAYS_MASK,
    MAX_REMINDER_SLOTS,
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
pub fn SettingsView(mut state: AppState) -> Element {
    let mut backup_open = use_signal(|| false);
    let mut backup_json_text = use_signal(String::new);
    let mut backup_notice = use_signal(|| Option::<(String, bool)>::None);
    let mut licenses_open = use_signal(|| false);
    let mut reminder_notice = use_signal(|| Option::<(String, bool)>::None);
    let mut exam_notice = use_signal(|| Option::<(String, bool)>::None);
    let mut update_notice = use_signal(|| Option::<(String, bool)>::None);

    let initial_target_level = state
        .plan
        .read()
        .as_ref()
        .map(|p| p.target_level)
        .unwrap_or(JlptLevel::N5);
    let mut selected_target_level = use_signal(move || initial_target_level);
    let initial_date_str = state
        .plan
        .read()
        .as_ref()
        .map(|p| p.target_date.format("%Y-%m-%d").to_string())
        .unwrap_or_default();
    let mut date_input = use_signal(move || initial_date_str);

    let manifest_opt = state.manifest.read().clone();
    let reminders = state.reminders.read().clone();
    let prefs = state.preferences.read().clone();
    let current_plan = state.plan.read().clone();
    let update_busy = *state.update_check_busy.read();
    let avail_update = state.available_update.read().clone();
    let today = Utc::now().date_naive();
    let quick_dates = upcoming_jlpt_dates(today, 4);
    let native_notify = platform::supports_native_notifications();

    rsx! {
        div { class: "stack-md",
            section { class: "section",
                h1 { class: "page-title", "Settings" }
            }

            // Offline practice reminders (casual cheering copy, freely removable)
            section { class: "section stack-sm",
                div { class: "row-between",
                    h2 { class: "section-heading", "Practice reminders" }
                    button {
                        r#type: "button",
                        class: if reminders.enabled { "btn btn-primary" } else { "btn" },
                        style: "min-height: 36px; padding: 6px 12px; font-size: 0.82rem;",
                        onclick: move |_| {
                            let mut next = state.reminders.read().clone();
                            next.enabled = !next.enabled;
                            match state.save_reminders(next) {
                                Ok(()) => {
                                    let msg = if state.reminders.read().enabled {
                                        "Reminders turned on."
                                    } else {
                                        "Reminders turned off."
                                    };
                                    reminder_notice.set(Some((msg.into(), false)));
                                }
                                Err(err) => reminder_notice.set(Some((err, true))),
                            }
                        },
                        if reminders.enabled { "On" } else { "Off" }
                    }
                }
                p { class: "caption muted", style: "margin: 0;",
                    if native_notify {
                        "Casual offline reminders scheduled right on your device. Add or remove times anytime."
                    } else {
                        "Save your reminder schedule here — notifications run natively on Android and iOS."
                    }
                }

                if reminders.slots.is_empty() {
                    p { class: "caption quiet", style: "margin: 0;",
                        "No reminder times set."
                    }
                } else {
                    div { class: "stack-xs",
                        for slot in &reminders.slots {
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
                                                        let mut next = state.reminders.read().clone();
                                                        next.update_slot_time(slot_id, h, m);
                                                        if let Err(err) = state.save_reminders(next) {
                                                            reminder_notice.set(Some((err, true)));
                                                        } else {
                                                            reminder_notice.set(Some(("Reminder updated.".into(), false)));
                                                        }
                                                    }
                                                },
                                            }
                                            button {
                                                r#type: "button",
                                                class: "btn-text",
                                                onclick: move |_| {
                                                    let mut next = state.reminders.read().clone();
                                                    next.remove_slot(slot_id);
                                                    if let Err(err) = state.save_reminders(next) {
                                                        reminder_notice.set(Some((err, true)));
                                                    } else {
                                                        reminder_notice.set(Some(("Reminder removed.".into(), false)));
                                                    }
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
                                                                let mut next = state.reminders.read().clone();
                                                                next.toggle_slot_day(slot_id, day_idx);
                                                                if let Err(err) = state.save_reminders(next) {
                                                                    reminder_notice.set(Some((err, true)));
                                                                }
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
                    disabled: reminders.slots.len() >= MAX_REMINDER_SLOTS,
                    onclick: move |_| {
                        let mut next = state.reminders.read().clone();
                        let default_hour = match next.slots.len() {
                            0 => 19,
                            1 => 8,
                            _ => 12,
                        };
                        if next.add_slot(default_hour, 30, ALL_WEEKDAYS_MASK) {
                            match state.save_reminders(next) {
                                Ok(()) => reminder_notice.set(Some(("Reminder added.".into(), false))),
                                Err(err) => reminder_notice.set(Some((err, true))),
                            }
                        }
                    },
                    "+ Add reminder"
                }

                if let Some((msg, is_err)) = reminder_notice.read().as_ref() {
                    div {
                        class: if *is_err { "notice error" } else { "notice ok" },
                        "{msg}"
                    }
                }
            }

            // Target JLPT exam goal (freely updatable anytime; paces sessions silently)
            section { class: "section stack-sm",
                h2 { class: "section-heading", "JLPT exam goal" }
                p { class: "caption muted", style: "margin: 0;",
                    "Optional target level and exam date. You always start from N5 with 80% gates — Benkyou adjusts your daily pace silently in the background."
                }
                if let Some(plan) = current_plan.as_ref() {
                    {
                        let days_left = (plan.target_date - today).num_days();
                        let date_fmt = plan.target_date.format("%Y-%m-%d");
                        let status = if days_left > 1 {
                            format!("Target: {} · {date_fmt} ({days_left} days left)", plan.target_level)
                        } else if days_left == 1 {
                            format!("Target: {} · {date_fmt} (tomorrow!)", plan.target_level)
                        } else if days_left == 0 {
                            format!("Target: {} · {date_fmt} (today — 頑張って!)", plan.target_level)
                        } else {
                            format!("Target: {} · {date_fmt} (passed — update anytime)", plan.target_level)
                        };
                        rsx! {
                            div { class: "caption tabular", style: "color: var(--ink);", "{status}" }
                        }
                    }
                }
                div { class: "chip-row",
                    for lvl in JlptLevel::ALL {
                        {
                            let is_active = *selected_target_level.read() == lvl;
                            rsx! {
                                button {
                                    key: "{lvl.code()}",
                                    r#type: "button",
                                    class: if is_active { "filter-chip active" } else { "filter-chip" },
                                    "aria-pressed": if is_active { "true" } else { "false" },
                                    onclick: move |_| {
                                        selected_target_level.set(lvl);
                                        let saved_date = state.plan.read().as_ref().map(|p| p.target_date);
                                        let typed_date = NaiveDate::parse_from_str(
                                            date_input.read().trim(),
                                            "%Y-%m-%d",
                                        )
                                        .ok();
                                        if let Some(d) = saved_date.or(typed_date) {
                                            match state.update_exam_goal(Some((lvl, d))) {
                                                Ok(()) => exam_notice.set(Some((format!("{lvl} goal saved."), false))),
                                                Err(err) => exam_notice.set(Some((err, true))),
                                            }
                                        }
                                    },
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
                        value: "{date_input}",
                        "aria-label": "JLPT exam date",
                        oninput: move |e| date_input.set(e.value()),
                    }
                    button {
                        r#type: "button",
                        class: "btn btn-primary",
                        onclick: move |_| {
                            let raw = date_input.read().trim().to_string();
                            let lvl = *selected_target_level.read();
                            match NaiveDate::parse_from_str(&raw, "%Y-%m-%d") {
                                Ok(d) => match state.update_exam_goal(Some((lvl, d))) {
                                    Ok(()) => exam_notice.set(Some((format!("{lvl} goal saved."), false))),
                                    Err(err) => exam_notice.set(Some((err, true))),
                                },
                                Err(_) => exam_notice.set(Some(("Pick a valid date (YYYY-MM-DD).".into(), true))),
                            }
                        },
                        "Save"
                    }
                    if current_plan.is_some() {
                        button {
                            r#type: "button",
                            class: "btn",
                            onclick: move |_| {
                                match state.update_exam_goal(None) {
                                    Ok(()) => {
                                        date_input.set(String::new());
                                        exam_notice.set(Some(("Exam goal cleared.".into(), false)));
                                    }
                                    Err(err) => exam_notice.set(Some((err, true))),
                                }
                            },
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
                                    key: "{qd_str}",
                                    r#type: "button",
                                    class: "filter-chip",
                                    onclick: move |_| {
                                        date_input.set(qd_str.clone());
                                        let lvl = *selected_target_level.read();
                                        match state.update_exam_goal(Some((lvl, qd))) {
                                            Ok(()) => exam_notice.set(Some((format!("{lvl} goal set to {qd_str}."), false))),
                                            Err(err) => exam_notice.set(Some((err, true))),
                                        }
                                    },
                                    "{qd_label}"
                                }
                            }
                        }
                    }
                }
                if let Some((msg, is_err)) = exam_notice.read().as_ref() {
                    div {
                        class: if *is_err { "notice error" } else { "notice ok" },
                        "{msg}"
                    }
                }
            }

            // Offline local JSON backup (zero network)
            section { class: "section",
                h2 { class: "section-heading", "Backup" }
                p { class: "caption muted", style: "margin: 0;",
                    "All progress stays on this device. Export a JSON file to transfer it offline."
                }
                div { class: "two-btn-row",
                    button {
                        r#type: "button",
                        class: "btn",
                        onclick: move |_| {
                            match state.export_backup_json() {
                                Ok(json) => {
                                    let filename = format!(
                                        "benkyou-backup-{}.json",
                                        Utc::now().format("%Y-%m-%d")
                                    );
                                    match platform::export_backup_file(&filename, &json) {
                                        platform::ExportOutcome::PickerOpened(name) => {
                                            backup_open.set(false);
                                            backup_json_text.set(String::new());
                                            backup_notice.set(Some((
                                                format!("Choose where to save {name}."),
                                                false,
                                            )));
                                        }
                                        platform::ExportOutcome::Downloaded(name) => {
                                            backup_open.set(false);
                                            backup_json_text.set(String::new());
                                            backup_notice.set(Some((
                                                format!("Exported {name}."),
                                                false,
                                            )));
                                        }
                                        platform::ExportOutcome::SavedToPath(path) => {
                                            backup_open.set(false);
                                            backup_json_text.set(String::new());
                                            backup_notice.set(Some((
                                                format!("Saved backup to {path}."),
                                                false,
                                            )));
                                        }
                                        platform::ExportOutcome::Unavailable => {
                                            backup_json_text.set(json);
                                            backup_open.set(true);
                                            backup_notice.set(Some((
                                                "Could not open Files — copy the backup JSON below.".into(),
                                                true,
                                            )));
                                        }
                                    }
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
                        if *backup_open.read() { "Hide restore" } else { "Restore backup" }
                    }
                }
                if *backup_open.read() {
                    if platform::supports_native_file_import() {
                        button {
                            r#type: "button",
                            class: "btn btn-primary",
                            style: "align-self: flex-start;",
                            onclick: move |_| {
                                if !platform::trigger_json_import() {
                                    backup_notice.set(Some((
                                        "Could not open Files — paste the JSON below instead.".into(),
                                        true,
                                    )));
                                }
                            },
                            "Choose JSON file"
                        }
                    }
                    textarea {
                        class: "textarea",
                        placeholder: if platform::supports_native_file_import() {
                            "Or paste backup JSON here"
                        } else {
                            "Paste exported backup JSON here"
                        },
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
                                Ok(()) => {
                                    let (restored_level, restored_date) = state
                                        .plan
                                        .read()
                                        .as_ref()
                                        .map(|p| {
                                            (
                                                p.target_level,
                                                p.target_date.format("%Y-%m-%d").to_string(),
                                            )
                                        })
                                        .unwrap_or((JlptLevel::N5, String::new()));
                                    selected_target_level.set(restored_level);
                                    date_input.set(restored_date);
                                    backup_notice.set(Some(("Backup restored.".into(), false)));
                                }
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

            // Optional GitHub Releases update check (zero user or study data sent)
            section { class: "section stack-sm",
                div { class: "row-between",
                    h2 { class: "section-heading", "Updates" }
                    button {
                        r#type: "button",
                        class: if prefs.auto_check_updates { "btn btn-primary" } else { "btn" },
                        style: "min-height: 36px; padding: 6px 12px; font-size: 0.82rem;",
                        onclick: move |_| {
                            let next = !state.preferences.read().auto_check_updates;
                            if let Err(err) = state.set_auto_check_updates(next) {
                                update_notice.set(Some((err, true)));
                            } else {
                                let msg = if next {
                                    "Automatic update check turned on."
                                } else {
                                    "Automatic update check turned off."
                                };
                                update_notice.set(Some((msg.into(), false)));
                            }
                        },
                        if prefs.auto_check_updates { "On" } else { "Off" }
                    }
                }
                p { class: "caption muted", style: "margin: 0;",
                    "Check GitHub Releases once on launch. Sends zero personal or study data."
                }
                div { class: "update-actions",
                    button {
                        r#type: "button",
                        class: "btn",
                        disabled: update_busy,
                        onclick: move |_| {
                            if *state.update_check_busy.read() {
                                return;
                            }
                            state.update_check_busy.set(true);
                            update_notice.set(None);
                            spawn(async move {
                                let fetched = platform::fetch_latest_release_json().await;
                                state.update_check_busy.set(false);
                                match fetched {
                                    Ok(raw) => match parse_github_release_status(
                                        &raw,
                                        env!("CARGO_PKG_VERSION"),
                                        platform::release_platform(),
                                    ) {
                                        Ok(Some(info)) => {
                                            let ver = info.version.clone();
                                            state.available_update.set(Some(info));
                                            state.update_dismissed.set(false);
                                            update_notice.set(Some((
                                                format!("Update v{ver} is available."),
                                                false,
                                            )));
                                        }
                                        Ok(None) => {
                                            state.available_update.set(None);
                                            update_notice.set(Some((
                                                format!(
                                                    "You're on the latest version (v{}).",
                                                    env!("CARGO_PKG_VERSION")
                                                ),
                                                false,
                                            )));
                                        }
                                        Err(_) => {
                                            update_notice.set(Some((
                                                "Could not parse release metadata from GitHub.".into(),
                                                true,
                                            )));
                                        }
                                    },
                                    Err(reason) => {
                                        update_notice.set(Some((
                                            format!(
                                                "Could not reach GitHub ({reason}) — check your connection and try again."
                                            ),
                                            true,
                                        )));
                                    }
                                }
                            });
                        },
                        if update_busy { "Checking..." } else { "Check now" }
                    }
                    if let Some(info) = avail_update.clone() {
                        button {
                            r#type: "button",
                            class: "btn btn-primary",
                            onclick: move |_| {
                                if !platform::open_external_url(&info.download_url) {
                                    update_notice.set(Some((
                                        "Could not open the download link.".into(),
                                        true,
                                    )));
                                }
                            },
                            {format!("Download v{}", info.version)}
                        }
                    }
                }
                if let Some((msg, is_err)) = update_notice.read().as_ref() {
                    div {
                        class: if *is_err { "notice error" } else { "notice ok" },
                        "{msg}"
                    }
                }
            }

            // Explicit app license only (Apache-2.0)
            section { class: "section",
                h2 { class: "section-heading", "About" }
                div { class: "caption muted tabular",
                    {format!("Benkyou v{}", env!("CARGO_PKG_VERSION"))}
                }
                if let Some(m) = manifest_opt {
                    div { class: "caption muted tabular",
                        "{m.entries.len()} study items and {m.total_sentences} contextual examples stored offline."
                    }
                }
                div { class: "caption muted",
                    "License: Apache-2.0"
                }
                p { class: "caption quiet", style: "margin: 0;",
                    "Benkyou is open-source software licensed under the Apache License, Version 2.0. All study progress stays 100% local on this device; optional update checks only read public GitHub release metadata."
                }
            }

            // Third-party attributions cleanly nested inside LICENSES
            section { class: "section",
                div { class: "row-between",
                    h2 { class: "section-heading", "LICENSES" }
                    button {
                        r#type: "button",
                        class: "btn",
                        style: "min-height: 36px; padding: 6px 12px; font-size: 0.82rem;",
                        onclick: move |_| {
                            let next = !*licenses_open.read();
                            licenses_open.set(next);
                        },
                        if *licenses_open.read() { "Hide" } else { "Show credits" }
                    }
                }
                if *licenses_open.read() {
                    div { class: "stack-xs caption quiet",
                        div { "App source code & original grammar, conjugation, transitivity, keigo, counters, nuances, mimetics, idioms, particles, adverbs, confusable, radical, and reading drills: Benkyou Contributors (Apache-2.0)." }
                        div { "Stroke vectors: KanjiVG by Ulrich Apel." }
                        div { "Kanji dictionary & vocabulary: KANJIDIC2 and JMdict by the Electronic Dictionary Research and Development Group (EDRDG)." }
                        div { "Word-level furigana: JmdictFurigana by Doublevil." }
                        div { "Example sentences: Tatoeba contributors via JMdict." }
                        div { "JLPT kanji classification: Jonathan Waller JLPT lists via davidluzgouveia/kanji-data." }
                        div { "Japanese typefaces: Klee One by Fontworks; Noto Sans CJK JP by Google and Adobe (app icon glyph)." }
                        div { "Core libraries: Rust, Dioxus, FSRS-rs, kurbo, serde, postcard, flate2, chrono, thiserror, quick-xml, and SQLite open-source contributors." }
                    }
                }
            }
        }
    }
}
