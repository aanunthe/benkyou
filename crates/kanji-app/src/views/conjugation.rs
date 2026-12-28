use crate::state::{AppRoute, AppState};
use chrono::Utc;
use dioxus::prelude::*;
use kanji_core::{
    build_conjugation_drill, romaji_to_hiragana, summarize_level, JlptLevel,
};

#[component]
pub fn ConjugationView(mut state: AppState) -> Element {
    let manifest_opt = state.manifest.read().clone();
    let snapshot = state.snapshot.read().clone();
    let now = Utc::now();

    let max_level = if let Some(ref manifest) = manifest_opt {
        JlptLevel::ALL
            .into_iter()
            .filter(|&lvl| summarize_level(manifest, &snapshot, lvl, now).is_unlocked)
            .max()
            .unwrap_or(JlptLevel::N5)
    } else {
        JlptLevel::N5
    };

    let mut set_seed = use_signal(|| now.timestamp_millis() as u64);
    let mut prompts = use_signal(|| build_conjugation_drill(max_level, *set_seed.read(), 16));
    let mut idx = use_signal(|| 0usize);
    let mut answer_input = use_signal(String::new);
    let mut revealed = use_signal(|| false);
    let mut check_status = use_signal(|| Option::<bool>::None);
    let mut correct_count = use_signal(|| 0usize);
    let mut card_started_at = use_signal(Utc::now);

    let list = prompts.read().clone();
    let cur_idx = *idx.read();
    let total_num = list.len();

    let Some(prompt) = list.get(cur_idx).cloned() else {
        let score = *correct_count.read();
        return rsx! {
            section { class: "section stack-md", style: "padding-top: 64px; text-align: center;",
                div { class: "jp", lang: "ja", style: "font-size: 2.4rem; color: var(--ink);", "完" }
                h1 { class: "page-title", "Conjugation complete" }
                p { class: "body-sm muted tabular", style: "margin: 0;",
                    "{score} of {total_num} answered cleanly on first try."
                }
                div { class: "stack-sm",
                    button {
                        r#type: "button",
                        class: "btn btn-primary btn-block",
                        onclick: move |_| {
                            let next_seed = Utc::now().timestamp_millis() as u64 ^ (*set_seed.read()).wrapping_mul(31);
                            set_seed.set(next_seed);
                            prompts.set(build_conjugation_drill(max_level, next_seed, 16));
                            idx.set(0);
                            answer_input.set(String::new());
                            revealed.set(false);
                            check_status.set(None);
                            correct_count.set(0);
                            card_started_at.set(Utc::now());
                        },
                        "Practice another set"
                    }
                    button {
                        r#type: "button",
                        class: "btn btn-block",
                        onclick: move |_| state.route.set(AppRoute::Dashboard),
                        "Done"
                    }
                }
            }
        };
    };

    let cur_num = cur_idx + 1;
    let progress_pct = (cur_num as f32 / total_num.max(1) as f32) * 100.0;
    let is_rev = *revealed.read();
    let preview_kana = romaji_to_hiragana(&answer_input.read());
    let prompt_for_submit = prompt.clone();
    let stage_for_submit = prompt.stage;
    let stage_for_reveal = prompt.stage;

    rsx! {
        div { class: "stack-md",
            div { class: "focus-bar",
                button {
                    r#type: "button",
                    class: "btn-text",
                    onclick: move |_| state.route.set(AppRoute::Dashboard),
                    "Close"
                }
                div { class: "focus-progress",
                    div { class: "focus-progress-fill", style: "width: {progress_pct:.1}%;" }
                }
                span { class: "caption muted tabular", "{cur_num} / {total_num}" }
            }

            div { class: "conj-card stack-sm",
                div { class: "row-between",
                    span { class: "conj-form-tag", "{prompt.form.label()}" }
                    span { class: "caption quiet", "{prompt.level} · {prompt.class.label()}" }
                }
                div { class: "prompt-center",
                    div { class: "jp", lang: "ja", style: "font-size: clamp(2rem, 6vw + 0.8rem, 2.8rem); font-weight: 500; color: var(--ink); line-height: 1.15;",
                        "{prompt.dict_kanji}"
                    }
                    if prompt.dict_kanji != prompt.dict_kana {
                        div { class: "jp muted", lang: "ja", style: "font-size: 1rem;", "{prompt.dict_kana}" }
                    }
                    div { class: "body-sm muted", "{prompt.meaning}" }
                    span { class: "caption quiet", "{prompt.form.jp_hint()}" }
                }
            }

            if !is_rev {
                form {
                    class: "stack-sm",
                    onsubmit: move |e| {
                        e.prevent_default();
                        let raw = answer_input.read().clone();
                        let ok = prompt_for_submit.matches_input(&raw);
                        let elapsed_ms = (Utc::now() - *card_started_at.read())
                            .num_milliseconds()
                            .clamp(0, 120_000) as u32;
                        state.record_conjugation_attempt(stage_for_submit, elapsed_ms, ok);
                        if ok {
                            let c = *correct_count.read() + 1;
                            correct_count.set(c);
                        }
                        check_status.set(Some(ok));
                        revealed.set(true);
                    },
                    input {
                        class: "input jp",
                        placeholder: "Type conjugated form in romaji, kana, or kanji",
                        value: "{answer_input}",
                        oninput: move |e| answer_input.set(e.value()),
                    }
                    if !answer_input.read().is_empty() {
                        div { class: "caption muted jp", lang: "ja", "{preview_kana}" }
                    }
                    button { r#type: "submit", class: "btn btn-primary btn-block", "Check" }
                    button {
                        r#type: "button",
                        class: "btn-text",
                        style: "align-self: center;",
                        onclick: move |_| {
                            let elapsed_ms = (Utc::now() - *card_started_at.read())
                                .num_milliseconds()
                                .clamp(0, 120_000) as u32;
                            state.record_conjugation_attempt(stage_for_reveal, elapsed_ms, false);
                            check_status.set(Some(false));
                            revealed.set(true);
                        },
                        "Reveal answer"
                    }
                }
            } else {
                if let Some(ok) = *check_status.read() {
                    div {
                        class: if ok { "notice ok" } else { "notice error" },
                        if ok {
                            "Correct: {prompt.expected_kanji} ({prompt.expected_kana})"
                        } else if !answer_input.read().trim().is_empty() {
                            "Entered {preview_kana}. Expected {prompt.expected_kanji} ({prompt.expected_kana})."
                        } else {
                            "Answer: {prompt.expected_kanji} ({prompt.expected_kana})."
                        }
                    }
                }
                div { class: "formation-box",
                    div { class: "row-line",
                        strong { class: "jp", lang: "ja", style: "font-size: 1.35rem; color: var(--ink);",
                            "{prompt.expected_kanji}"
                        }
                        span { class: "jp muted", lang: "ja", "{prompt.expected_kana}" }
                    }
                    if let Some(alt) = &prompt.alt_kana {
                        div { class: "caption quiet jp", lang: "ja", "Also accepted: {alt}" }
                    }
                    div { class: "caption muted", "{prompt.rule_note}" }
                }
                button {
                    r#type: "button",
                    class: "btn btn-primary btn-block",
                    onclick: move |_| {
                        let next_i = *idx.read() + 1;
                        idx.set(next_i);
                        answer_input.set(String::new());
                        revealed.set(false);
                        check_status.set(None);
                        card_started_at.set(Utc::now());
                    },
                    if cur_num >= total_num { "Finish set" } else { "Next" }
                }
            }
        }
    }
}
