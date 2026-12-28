use crate::components::canvas::KanjiCanvas;
use crate::components::sentence::ContextualSentenceView;
use crate::state::{AppRoute, AppState};
use dioxus::prelude::*;
use kanji_core::{
    evaluate_stroke, reading_matches, romaji_to_hiragana, CurriculumStage, JlptLevel,
    MasteryExamSession, WritingScaffold,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum ExamStep {
    Writing,
    Reading,
}

#[component]
pub fn ExamView(mut state: AppState, stage: CurriculumStage) -> Element {
    let mut idx = use_signal(|| 0usize);
    let mut step = use_signal(|| ExamStep::Writing);
    let mut completed_strokes = use_signal(|| 0usize);
    let mut item_mistakes = use_signal(|| 0u32);
    let mut writing_passed = use_signal(|| Option::<bool>::None);
    let mut reading_input = use_signal(String::new);
    let mut reject_req = use_signal(|| (0u32, Vec::<[f32; 2]>::new()));
    let mut feedback = use_signal(String::new);

    if let Some(grade) = state.last_exam_grade.read().clone() {
        let rec = grade.record;
        let w_pct = rec.writing_accuracy * 100.0;
        let r_pct = rec.reading_accuracy * 100.0;
        let c_pct = rec.combined_accuracy * 100.0;
        let title_stage = if rec.stage.level() == JlptLevel::N5 {
            format!("N5 {}", rec.stage.label())
        } else {
            rec.stage.label().to_string()
        };
        return rsx! {
            div { class: "stack-md", style: "padding-top: 24px;",
                h1 { class: "page-title",
                    if rec.passed { "{title_stage} passed" } else { "{title_stage} not passed" }
                }
                div { class: "ledger tabular",
                    div { class: "ledger-cell",
                        div { class: "ledger-num", "{w_pct:.0}%" }
                        div { class: "ledger-label", "writing (80% min)" }
                    }
                    div { class: "ledger-cell",
                        div { class: "ledger-num", "{r_pct:.0}%" }
                        div { class: "ledger-label", "reading (80% min)" }
                    }
                    div { class: "ledger-cell",
                        div { class: "ledger-num", "{c_pct:.0}%" }
                        div { class: "ledger-label", "combined" }
                    }
                }
                div {
                    class: if rec.passed { "notice ok" } else { "notice error" },
                    if rec.passed {
                        "Next stage unlocked. Review cards for {title_stage} have been scheduled over the next 7 to 21 days."
                    } else {
                        "Both writing and reading must reach at least 80% with no hints. Practice {title_stage} and retake when ready."
                    }
                }
                button {
                    r#type: "button",
                    class: "btn btn-primary btn-block",
                    onclick: move |_| {
                        state.last_exam_grade.set(None);
                        state.route.set(AppRoute::Levels);
                    },
                    "Back to levels"
                }
            }
        };
    }

    let Some(exam_snapshot) = state.active_exam.read().clone() else {
        return rsx! {
            section { class: "section stack-sm",
                p { class: "body-sm muted", style: "margin: 0;", "No active exam." }
                button {
                    r#type: "button",
                    class: "btn-text",
                    onclick: move |_| state.route.set(AppRoute::Levels),
                    "Back to levels"
                }
            }
        };
    };

    let cur_idx = *idx.read();
    let Some(exam_item) = exam_snapshot.items.get(cur_idx).cloned() else {
        return rsx! {
            section { class: "section",
                p { class: "body-sm muted", style: "margin: 0;", "Grading exam..." }
            }
        };
    };

    state.ensure_pack_async(stage.level());
    let Some(item) = state.item_by_id(exam_item.item_id) else {
        return rsx! {
            section { class: "section",
                p { class: "body-sm muted", style: "margin: 0;", "Loading exam items..." }
            }
        };
    };

    let effective_step = if !exam_item.has_writing_track {
        ExamStep::Reading
    } else {
        *step.read()
    };

    let total_items = exam_snapshot.items.len();
    let total_strokes = item.strokes.len();
    let done_count = *completed_strokes.read();
    let miss_count = *item_mistakes.read();
    let strokes_clone = item.strokes.clone();
    let progress_pct = ((cur_idx + 1) as f32 / total_items.max(1) as f32) * 100.0;

    let expected_reading = item
        .sentences
        .first()
        .map(|s| s.target_reading.clone())
        .filter(|r| !r.is_empty())
        .unwrap_or_else(|| item.primary_reading());
    let preview_kana = romaji_to_hiragana(&reading_input.read());

    let mut finish_item = move |w_pass: Option<bool>, r_pass: bool| {
        if let Some(ex) = state.active_exam.write().as_mut() {
            ex.record_result(exam_item.item_id, w_pass, r_pass);
        }
        completed_strokes.set(0);
        item_mistakes.set(0);
        writing_passed.set(None);
        reading_input.set(String::new());
        feedback.set(String::new());
        step.set(ExamStep::Writing);

        if cur_idx + 1 >= total_items {
            let ex_opt: Option<MasteryExamSession> = state.active_exam.read().clone();
            if let Some(ex) = ex_opt {
                state.finalize_exam(&ex);
            }
        } else {
            idx.set(cur_idx + 1);
        }
    };

    rsx! {
        div { class: "stack-md",
            div { class: "focus-bar",
                button {
                    r#type: "button",
                    class: "btn-text",
                    onclick: move |_| {
                        state.active_exam.set(None);
                        state.route.set(AppRoute::Levels);
                    },
                    "Abort"
                }
                div { class: "focus-progress",
                    div { class: "focus-progress-fill", style: "width: {progress_pct:.1}%;" }
                }
                span { class: "caption muted tabular", "{cur_idx + 1} / {total_items}" }
            }

            if effective_step == ExamStep::Writing {
                div { class: "prompt-center",
                    h1 { class: "prompt-title", "{item.primary_meaning()}" }
                    div { class: "jp muted", lang: "ja", "{item.primary_reading()}" }
                }
                div { class: "canvas-stage",
                    KanjiCanvas {
                        canvas_id: "exam-canvas".to_string(),
                        glyph_key: format!("exam-{}-{}", cur_idx, item.id.raw()),
                        strokes: item.strokes.clone(),
                        completed_count: done_count,
                        scaffold: WritingScaffold::BlankRecall,
                        theme: *state.theme.read(),
                        reject_req: reject_req.read().clone(),
                        on_stroke: move |pts: Vec<[f32; 2]>| {
                            let exp = *completed_strokes.read();
                            if exp >= strokes_clone.len() {
                                return;
                            }
                            let eval = evaluate_stroke(
                                &pts,
                                &strokes_clone,
                                exp,
                                WritingScaffold::BlankRecall,
                            );
                            if eval.accepted {
                                let next = exp + 1;
                                completed_strokes.set(next);
                                feedback.set(String::new());
                                if next >= strokes_clone.len() {
                                    let passed_w = *item_mistakes.read() <= 1;
                                    writing_passed.set(Some(passed_w));
                                    step.set(ExamStep::Reading);
                                }
                            } else {
                                let m = *item_mistakes.read() + 1;
                                item_mistakes.set(m);
                                let n = reject_req.read().0 + 1;
                                reject_req.set((n, pts));
                                feedback.set(
                                    eval.error.map(|e| e.message()).unwrap_or_else(|| "Rejected.".into()),
                                );
                            }
                        },
                    }
                    div { class: "canvas-meta tabular",
                        span { "Stroke {done_count.min(total_strokes)} of {total_strokes}" }
                        if miss_count > 0 {
                            span { style: "color: var(--shu);", "{miss_count} miss" }
                        }
                    }
                    if !feedback.read().is_empty() {
                        div { class: "stroke-feedback error", "{feedback}" }
                    }
                    button {
                        r#type: "button",
                        class: "btn-text danger",
                        onclick: move |_| {
                            writing_passed.set(Some(false));
                            step.set(ExamStep::Reading);
                        },
                        "Skip (incorrect)"
                    }
                }
            } else {
                div { class: "stack-md",
                    if let Some(sent) = item.sentences.first().cloned() {
                        ContextualSentenceView { sentence: sent, reveal_target: false }
                    } else {
                        div { class: "sentence-block jp", lang: "ja", "{item.literal}" }
                    }
                    form {
                        class: "stack-sm",
                        onsubmit: move |e| {
                            e.prevent_default();
                            let r_ok = reading_matches(&reading_input.read(), &expected_reading);
                            finish_item(*writing_passed.read(), r_ok);
                        },
                        input {
                            class: "input jp",
                            placeholder: "Romaji or kana",
                            value: "{reading_input}",
                            oninput: move |e| reading_input.set(e.value()),
                        }
                        if !reading_input.read().is_empty() {
                            div { class: "caption muted jp", lang: "ja", "{preview_kana}" }
                        }
                        button { r#type: "submit", class: "btn btn-primary btn-block", "Submit answer" }
                    }
                }
            }
        }
    }
}
