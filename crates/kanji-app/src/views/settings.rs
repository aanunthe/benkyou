use crate::platform;
use crate::state::AppState;
use dioxus::prelude::*;

#[component]
pub fn SettingsView(mut state: AppState) -> Element {
    let mut backup_open = use_signal(|| false);
    let mut backup_json_text = use_signal(String::new);
    let mut backup_notice = use_signal(|| Option::<(String, bool)>::None);
    let mut licenses_open = use_signal(|| false);

    let manifest_opt = state.manifest.read().clone();

    rsx! {
        div { class: "stack-md",
            section { class: "section",
                h1 { class: "page-title", "Settings" }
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
                    "Benkyou is open-source software licensed under the Apache License, Version 2.0. It sends no data over the internet."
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
