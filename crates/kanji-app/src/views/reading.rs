use crate::state::AppState;
use chrono::Utc;
use dioxus::prelude::*;
use kanji_core::{build_reading_drill, summarize_level, JlptLevel};

#[component]
pub fn ReadingView(mut state: AppState) -> Element {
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
    let mut prompts = use_signal(|| build_reading_drill(max_level, *set_seed.read(), 5));
    let mut idx = use_signal(|| 0usize);
    let mut chosen = use_signal(|| Option::<usize>::None);
    let mut selected_tok = use_signal(|| Option::<usize>::None);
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
                h1 { class: "page-title", "Reading complete" }
                p { class: "body-sm muted tabular", style: "margin: 0;",
                    "{score} of {total_num} answered cleanly on first try."
                }
                div { class: "stack-sm",
                    button {
                        r#type: "button",
                        class: "btn btn-primary btn-block",
                        onclick: move |_| {
                            let next_seed = Utc::now().timestamp_millis() as u64
                                ^ (*set_seed.read()).wrapping_mul(37);
                            set_seed.set(next_seed);
                            prompts.set(build_reading_drill(max_level, next_seed, 5));
                            idx.set(0);
                            chosen.set(None);
                            selected_tok.set(None);
                            correct_count.set(0);
                            card_started_at.set(Utc::now());
                        },
                        "Practice another set"
                    }
                    button {
                        r#type: "button",
                        class: "btn btn-block",
                        onclick: move |_| {
                            let _ = state.go_back();
                        },
                        "Done"
                    }
                }
            }
        };
    };

    let cur_num = cur_idx + 1;
    let progress_pct = (cur_num as f32 / total_num.max(1) as f32) * 100.0;
    let picked_opt = *chosen.read();
    let is_rev = picked_opt.is_some();
    let stage_for_choice = prompt.stage;
    let chars_for_choice = prompt.char_count;
    let correct_idx = prompt.correct_index;

    let active_tok = selected_tok
        .read()
        .and_then(|ti| prompt.tokens.get(ti))
        .filter(|t| t.gloss.is_some() || t.reading.is_some())
        .cloned();

    rsx! {
        div { class: "stack-md",
            div { class: "focus-bar",
                button {
                    r#type: "button",
                    class: "btn-text",
                    "data-kbd": "esc",
                    onclick: move |_| {
                        let _ = state.go_back();
                    },
                    "Close"
                }
                div { class: "focus-progress",
                    div { class: "focus-progress-fill", style: "width: {progress_pct:.1}%;" }
                }
                span { class: "caption muted tabular", "{cur_num} / {total_num}" }
            }

            div { class: "conj-card stack-sm",
                div { class: "row-between",
                    span { class: "conj-form-tag", "読解" }
                    span { class: "caption quiet tabular", "{prompt.level} · {prompt.char_count} chars" }
                }
                div { class: "caption muted", "{prompt.title}" }

                if !is_rev {
                    p { class: "passage-text jp", lang: "ja", "{prompt.jp_text}" }
                } else {
                    div { class: "passage-text jp", lang: "ja",
                        for (ti, tok) in prompt.tokens.iter().enumerate() {
                            {
                                let has_gloss = tok.gloss.is_some() || tok.reading.is_some();
                                let is_sel = *selected_tok.read() == Some(ti);
                                let cls = if is_sel {
                                    "tok-btn glossed selected"
                                } else if has_gloss {
                                    "tok-btn glossed"
                                } else {
                                    "tok-btn"
                                };
                                rsx! {
                                    button {
                                        key: "{ti}",
                                        r#type: "button",
                                        class: cls,
                                        onclick: move |_| {
                                            if !has_gloss {
                                                return;
                                            }
                                            if *selected_tok.read() == Some(ti) {
                                                selected_tok.set(None);
                                            } else {
                                                selected_tok.set(Some(ti));
                                            }
                                        },
                                        "{tok.surface}"
                                    }
                                }
                            }
                        }
                    }
                    if let Some(tok) = active_tok {
                        div { class: "word-popover",
                            div { class: "stack-xs", style: "gap: 2px;",
                                div {
                                    span { class: "jp", lang: "ja", style: "font-weight: 600; font-size: 1.02rem;", "{tok.surface}" }
                                    if let Some(r) = &tok.reading {
                                        span { class: "jp muted caption", lang: "ja", style: "margin-left: 8px;", "{r}" }
                                    }
                                }
                                if let Some(gl) = &tok.gloss {
                                    div { class: "caption muted", "{gl}" }
                                }
                            }
                            button {
                                r#type: "button",
                                class: "btn-text",
                                onclick: move |_| selected_tok.set(None),
                                "Close"
                            }
                        }
                    } else {
                        div { class: "caption quiet", "Tap any underlined word for its reading and meaning." }
                    }
                }
            }

            div { class: "stack-sm",
                div { class: "body-sm", style: "font-weight: 600; color: var(--ink);", "{prompt.question}" }

                if !is_rev {
                    div { class: "stack-xs",
                        for (opt_i, label) in prompt.choices.iter().enumerate() {
                            button {
                                key: "{opt_i}",
                                r#type: "button",
                                class: "grammar-choice-btn passage-choice",
                                onclick: move |_| {
                                    let ok = opt_i == correct_idx;
                                    let elapsed_ms = (Utc::now() - *card_started_at.read())
                                        .num_milliseconds()
                                        .clamp(0, 300_000) as u32;
                                    state.record_reading_attempt(
                                        stage_for_choice,
                                        elapsed_ms,
                                        chars_for_choice,
                                        ok,
                                    );
                                    if ok {
                                        let c = *correct_count.read() + 1;
                                        correct_count.set(c);
                                    }
                                    chosen.set(Some(opt_i));
                                    selected_tok.set(None);
                                },
                                "{label}"
                            }
                        }
                    }
                } else {
                    if let Some(pi) = picked_opt {
                        {
                            let ok = pi == correct_idx;
                            let expected_txt = &prompt.choices[correct_idx];
                            rsx! {
                                div {
                                    class: if ok { "notice ok" } else { "notice error" },
                                    if ok {
                                        "Correct: {expected_txt}"
                                    } else {
                                        "Expected: {expected_txt}"
                                    }
                                }
                            }
                        }
                    }
                    div { class: "formation-box",
                        div { class: "caption muted", "{prompt.en_summary}" }
                        div { class: "caption quiet", "{prompt.explanation}" }
                    }
                    button {
                        r#type: "button",
                        class: "btn btn-primary btn-block",
                        "data-kbd": "enter",
                        onclick: move |_| {
                            let next_i = *idx.read() + 1;
                            idx.set(next_i);
                            chosen.set(None);
                            selected_tok.set(None);
                            card_started_at.set(Utc::now());
                        },
                        if cur_num >= total_num { "Finish set" } else { "Next" }
                    }
                }
            }
        }
    }
}
