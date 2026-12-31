use dioxus::prelude::*;
use kanji_core::{kana_breakdown_for, ContextualSentence};

#[derive(Props, Clone, PartialEq)]
pub struct ContextualSentenceViewProps {
    pub sentence: ContextualSentence,
    /// When false, target token's reading/gloss are suppressed in the popover so the test isn't spoiled.
    pub reveal_target: bool,
    /// When true and `reveal_target` is false, replaces the target token text with a blank (`＿＿＿`).
    #[props(default = false)]
    pub blank_target: bool,
}

#[component]
pub fn ContextualSentenceView(props: ContextualSentenceViewProps) -> Element {
    let mut selected_idx = use_signal(|| Option::<usize>::None);
    let sent_id = props.sentence.id;
    use_effect(use_reactive!(|(sent_id,)| {
        let _ = sent_id;
        selected_idx.set(None);
    }));
    let tokens = &props.sentence.tokens;

    let selected_tok = selected_idx
        .read()
        .and_then(|idx| tokens.get(idx))
        .filter(|t| !t.is_target || props.reveal_target);

    rsx! {
        div { class: "stack-xs",
            div { class: "sentence-block", lang: "ja",
                for (idx, tok) in tokens.iter().enumerate() {
                    {
                        let has_gloss = tok.gloss.is_some() || tok.reading.is_some();
                        let is_target = tok.is_target;
                        let is_selected = *selected_idx.read() == Some(idx);
                        let cls = if is_target {
                            "tok-btn target"
                        } else if is_selected {
                            "tok-btn glossed selected"
                        } else if has_gloss {
                            "tok-btn glossed"
                        } else {
                            "tok-btn"
                        };
                        rsx! {
                            button {
                                key: "{idx}",
                                r#type: "button",
                                class: cls,
                                onclick: move |_| {
                                    if !has_gloss && !is_target {
                                        return;
                                    }
                                    if *selected_idx.read() == Some(idx) {
                                        selected_idx.set(None);
                                    } else {
                                        selected_idx.set(Some(idx));
                                    }
                                },
                                if is_target && props.blank_target && !props.reveal_target {
                                    "＿＿＿"
                                } else {
                                    "{tok.surface}"
                                }
                            }
                        }
                    }
                }
            }

            if let Some(tok) = selected_tok {
                {
                    let tok_breakdown =
                        kana_breakdown_for(&tok.surface, tok.reading.as_deref().unwrap_or(""));
                    rsx! {
                        div { class: "word-popover",
                            div { class: "stack-xs", style: "gap: 2px;",
                                div {
                                    span { class: "jp", lang: "ja", style: "font-weight: 600; font-size: 1.05rem;", "{tok.surface}" }
                                    if let Some(r) = &tok.reading {
                                        span { class: "jp muted caption", lang: "ja", style: "margin-left: 8px;", "{r}" }
                                    }
                                }
                                if !tok_breakdown.is_empty() {
                                    div { class: "caption quiet jp", lang: "ja", "{tok_breakdown}" }
                                }
                                if let Some(g) = &tok.gloss {
                                    div { class: "caption muted", "{g}" }
                                }
                            }
                            button {
                                r#type: "button",
                                class: "btn-text",
                                onclick: move |_| selected_idx.set(None),
                                "Close"
                            }
                        }
                    }
                }
            } else if !props.reveal_target && tokens.iter().any(|t| !t.is_target && t.gloss.is_some()) {
                div { class: "caption quiet", style: "text-align: center;",
                    "Tap any underlined word for its reading and meaning."
                }
            }
        }
    }
}
