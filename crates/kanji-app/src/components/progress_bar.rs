use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct ProgressBarProps {
    pub retained_ratio: f32,
    pub learning_ratio: f32,
    pub show_gate_label: bool,
    #[props(default = false)]
    pub slim: bool,
}

#[component]
pub fn ProgressBar(props: ProgressBarProps) -> Element {
    let retained_pct = (props.retained_ratio.clamp(0.0, 1.0) * 100.0).min(100.0);
    let learning_pct = (props.learning_ratio.clamp(0.0, 1.0) * 100.0).min(100.0 - retained_pct);
    let track_cls = if props.slim {
        "progress-track slim"
    } else {
        "progress-track"
    };

    rsx! {
        div {
            div { class: track_cls,
                div { class: "progress-fill-wrap",
                    div {
                        class: "seg-retained",
                        style: "width: {retained_pct:.2}%;"
                    }
                    div {
                        class: "seg-learning",
                        style: "width: {learning_pct:.2}%;"
                    }
                }
                div { class: "gate-tick", title: "80% unlock gate" }
            }
            if props.show_gate_label {
                div { class: "gate-caption tabular",
                    span { "0%" }
                    span { class: "gate-mark", "80% unlocks next stage" }
                    span { "100%" }
                }
            }
        }
    }
}
