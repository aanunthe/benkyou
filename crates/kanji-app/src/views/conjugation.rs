use crate::state::AppState;
use chrono::Utc;
use dioxus::prelude::*;
use kanji_core::{
    build_adverb_drill_adaptive, build_conjugation_drill_adaptive, build_counter_drill_adaptive,
    build_idiom_drill_adaptive, build_keigo_drill, build_mimetic_drill_adaptive,
    build_nuance_drill_adaptive, build_particle_drill_adaptive, build_transitivity_drill,
    romaji_to_hiragana, summarize_level, JlptLevel,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DrillMode {
    Inflections,
    Transitivity,
    Keigo,
    Counters,
    Nuances,
    Mimetics,
    Idioms,
    Particles,
    Adverbs,
}

impl DrillMode {
    const ALL: [DrillMode; 9] = [
        DrillMode::Inflections,
        DrillMode::Transitivity,
        DrillMode::Keigo,
        DrillMode::Counters,
        DrillMode::Nuances,
        DrillMode::Mimetics,
        DrillMode::Idioms,
        DrillMode::Particles,
        DrillMode::Adverbs,
    ];

    fn label(self) -> &'static str {
        match self {
            DrillMode::Inflections => "Inflections",
            DrillMode::Transitivity => "Transitivity",
            DrillMode::Keigo => "Keigo",
            DrillMode::Counters => "Counters",
            DrillMode::Nuances => "Nuances",
            DrillMode::Mimetics => "Mimetics",
            DrillMode::Idioms => "Idioms",
            DrillMode::Particles => "Particles",
            DrillMode::Adverbs => "Adverbs",
        }
    }
}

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

    let init_weak = state.adaptive.read().conjugation_weakness.clone();
    let mut mode = use_signal(|| DrillMode::Inflections);
    let mut set_seed = use_signal(|| now.timestamp_millis() as u64);
    let mut conj_prompts =
        use_signal(|| build_conjugation_drill_adaptive(max_level, *set_seed.read(), 16, &init_weak));
    let mut trans_prompts =
        use_signal(|| build_transitivity_drill(max_level, *set_seed.read(), 16));
    let mut keigo_prompts = use_signal(|| build_keigo_drill(max_level, *set_seed.read(), 16));
    let mut counter_prompts =
        use_signal(|| build_counter_drill_adaptive(max_level, *set_seed.read(), 16, &init_weak));
    let mut nuance_prompts =
        use_signal(|| build_nuance_drill_adaptive(max_level, *set_seed.read(), 16, &init_weak));
    let mut mimetic_prompts =
        use_signal(|| build_mimetic_drill_adaptive(max_level, *set_seed.read(), 16, &init_weak));
    let mut idiom_prompts =
        use_signal(|| build_idiom_drill_adaptive(max_level, *set_seed.read(), 16, &init_weak));
    let mut particle_prompts =
        use_signal(|| build_particle_drill_adaptive(max_level, *set_seed.read(), 16, &init_weak));
    let mut adverb_prompts =
        use_signal(|| build_adverb_drill_adaptive(max_level, *set_seed.read(), 16, &init_weak));
    let mut idx = use_signal(|| 0usize);
    let mut answer_input = use_signal(String::new);
    let mut revealed = use_signal(|| false);
    let mut check_status = use_signal(|| Option::<bool>::None);
    let mut chosen_opt = use_signal(|| Option::<usize>::None);
    let mut correct_count = use_signal(|| 0usize);
    let mut card_started_at = use_signal(Utc::now);

    let active_mode = *mode.read();
    let cur_idx = *idx.read();
    let total_num = match active_mode {
        DrillMode::Inflections => conj_prompts.read().len(),
        DrillMode::Transitivity => trans_prompts.read().len(),
        DrillMode::Keigo => keigo_prompts.read().len(),
        DrillMode::Counters => counter_prompts.read().len(),
        DrillMode::Nuances => nuance_prompts.read().len(),
        DrillMode::Mimetics => mimetic_prompts.read().len(),
        DrillMode::Idioms => idiom_prompts.read().len(),
        DrillMode::Particles => particle_prompts.read().len(),
        DrillMode::Adverbs => adverb_prompts.read().len(),
    };
    let is_rev = *revealed.read();
    let preview_kana = romaji_to_hiragana(&answer_input.read());

    let mut reset_set = move |target_mode: DrillMode, bump_seed: bool| {
        let seed = if bump_seed {
            let next =
                Utc::now().timestamp_millis() as u64 ^ (*set_seed.read()).wrapping_mul(31);
            set_seed.set(next);
            next
        } else {
            *set_seed.read()
        };
        let weak = state.adaptive.read().conjugation_weakness.clone();
        match target_mode {
            DrillMode::Inflections => {
                conj_prompts.set(build_conjugation_drill_adaptive(max_level, seed, 16, &weak));
            }
            DrillMode::Transitivity => {
                trans_prompts.set(build_transitivity_drill(max_level, seed, 16));
            }
            DrillMode::Keigo => {
                keigo_prompts.set(build_keigo_drill(max_level, seed, 16));
            }
            DrillMode::Counters => {
                counter_prompts.set(build_counter_drill_adaptive(max_level, seed, 16, &weak));
            }
            DrillMode::Nuances => {
                nuance_prompts.set(build_nuance_drill_adaptive(max_level, seed, 16, &weak));
            }
            DrillMode::Mimetics => {
                mimetic_prompts.set(build_mimetic_drill_adaptive(max_level, seed, 16, &weak));
            }
            DrillMode::Idioms => {
                idiom_prompts.set(build_idiom_drill_adaptive(max_level, seed, 16, &weak));
            }
            DrillMode::Particles => {
                particle_prompts.set(build_particle_drill_adaptive(max_level, seed, 16, &weak));
            }
            DrillMode::Adverbs => {
                adverb_prompts.set(build_adverb_drill_adaptive(max_level, seed, 16, &weak));
            }
        }
        mode.set(target_mode);
        idx.set(0);
        answer_input.set(String::new());
        revealed.set(false);
        check_status.set(None);
        chosen_opt.set(None);
        correct_count.set(0);
        card_started_at.set(Utc::now());
    };

    let mode_bar = rsx! {
        div { class: "filter-bar",
            for m in DrillMode::ALL {
                button {
                    r#type: "button",
                    class: if active_mode == m { "filter-chip active" } else { "filter-chip" },
                    onclick: move |_| {
                        if *mode.read() != m {
                            reset_set(m, true);
                        }
                    },
                    "{m.label()}"
                }
            }
        }
    };

    if cur_idx >= total_num {
        let score = *correct_count.read();
        let done_title = match active_mode {
            DrillMode::Inflections => "Conjugation complete",
            DrillMode::Transitivity => "Transitivity complete",
            DrillMode::Keigo => "Keigo complete",
            DrillMode::Counters => "Counters complete",
            DrillMode::Nuances => "Nuances complete",
            DrillMode::Mimetics => "Mimetics complete",
            DrillMode::Idioms => "Idioms complete",
            DrillMode::Particles => "Particles complete",
            DrillMode::Adverbs => "Adverbs complete",
        };
        return rsx! {
            div { class: "stack-md",
                {mode_bar}
                section { class: "section stack-md", style: "padding-top: 48px; text-align: center;",
                    div { class: "jp", lang: "ja", style: "font-size: 2.4rem; color: var(--ink);", "完" }
                    h1 { class: "page-title", "{done_title}" }
                    p { class: "body-sm muted tabular", style: "margin: 0;",
                        "{score} of {total_num} answered cleanly on first try."
                    }
                    div { class: "stack-sm",
                        button {
                            r#type: "button",
                            class: "btn btn-primary btn-block",
                            onclick: move |_| reset_set(active_mode, true),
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
            }
        };
    }

    let cur_num = cur_idx + 1;
    let progress_pct = (cur_num as f32 / total_num.max(1) as f32) * 100.0;

    let top_bar = rsx! {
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
        {mode_bar}
    };

    match active_mode {
        DrillMode::Inflections => {
            let prompt = conj_prompts.read()[cur_idx].clone();
            let prompt_for_submit = prompt.clone();
            let stage_for_submit = prompt.stage;
            let stage_for_reveal = prompt.stage;
            let code_for_submit = prompt.form.code();
            let code_for_reveal = prompt.form.code();

            rsx! {
                div { class: "stack-md",
                    {top_bar}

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
                                state.record_conjugation_attempt(
                                    stage_for_submit,
                                    elapsed_ms,
                                    ok,
                                    Some(code_for_submit),
                                );
                                if ok {
                                    let c = *correct_count.read() + 1;
                                    correct_count.set(c);
                                }
                                check_status.set(Some(ok));
                                revealed.set(true);
                            },
                            input {
                                r#type: "text",
                                class: "input jp",
                                placeholder: "Type conjugated form in romaji, kana, or kanji",
                                autocomplete: "off",
                                autocorrect: "off",
                                autocapitalize: "none",
                                spellcheck: "false",
                                enterkeyhint: "done",
                                inputmode: "text",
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
                                    state.record_conjugation_attempt(
                                        stage_for_reveal,
                                        elapsed_ms,
                                        false,
                                        Some(code_for_reveal),
                                    );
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
                            "data-kbd": "enter",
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
        DrillMode::Transitivity => {
            let prompt = trans_prompts.read()[cur_idx].clone();
            let stage_for_choice = prompt.stage;
            let expected_idx = prompt.expected_index;
            let opt0 = prompt.options[0].clone();
            let opt1 = prompt.options[1].clone();
            let picked_idx = *chosen_opt.read();

            rsx! {
                div { class: "stack-md",
                    {top_bar}

                    div { class: "conj-card stack-sm",
                        div { class: "row-between",
                            span { class: "conj-form-tag", "自動詞・他動詞" }
                            span { class: "caption quiet", "{prompt.level} · Transitivity" }
                        }
                        div { class: "prompt-center",
                            div { class: "jp", lang: "ja", style: "font-size: clamp(1.35rem, 3.8vw + 0.6rem, 1.85rem); font-weight: 500; color: var(--ink); line-height: 1.55;",
                                "{prompt.cloze_jp}"
                            }
                            div { class: "body-sm muted", "{prompt.cloze_en}" }
                        }
                    }

                    if !is_rev {
                        div { class: "grammar-choices",
                            for (opt_i, label) in [opt0, opt1].into_iter().enumerate() {
                                button {
                                    r#type: "button",
                                    class: "grammar-choice-btn jp",
                                    lang: "ja",
                                    onclick: move |_| {
                                        let ok = opt_i == expected_idx;
                                        let elapsed_ms = (Utc::now() - *card_started_at.read())
                                            .num_milliseconds()
                                            .clamp(0, 120_000) as u32;
                                        state.record_conjugation_attempt(
                                            stage_for_choice,
                                            elapsed_ms,
                                            ok,
                                            Some("transitivity"),
                                        );
                                        if ok {
                                            let c = *correct_count.read() + 1;
                                            correct_count.set(c);
                                        }
                                        chosen_opt.set(Some(opt_i));
                                        check_status.set(Some(ok));
                                        revealed.set(true);
                                    },
                                    "{label}"
                                }
                            }
                        }
                    } else {
                        if let Some(ok) = *check_status.read() {
                            div {
                                class: if ok { "notice ok" } else { "notice error" },
                                if ok {
                                    "Correct: {prompt.expected_kanji} ({prompt.expected_kana})"
                                } else if let Some(pi) = picked_idx {
                                    "Picked {prompt.options[pi]}. Expected {prompt.expected_kanji} ({prompt.expected_kana})."
                                } else {
                                    "Answer: {prompt.expected_kanji} ({prompt.expected_kana})."
                                }
                            }
                        }
                        div { class: "formation-box",
                            div { class: "caption muted jp", lang: "ja", "{prompt.pair_summary}" }
                            div { class: "caption quiet", "{prompt.note}" }
                        }
                        button {
                            r#type: "button",
                            class: "btn btn-primary btn-block",
                            "data-kbd": "enter",
                            onclick: move |_| {
                                let next_i = *idx.read() + 1;
                                idx.set(next_i);
                                revealed.set(false);
                                check_status.set(None);
                                chosen_opt.set(None);
                                card_started_at.set(Utc::now());
                            },
                            if cur_num >= total_num { "Finish set" } else { "Next" }
                        }
                    }
                }
            }
        }
        DrillMode::Keigo => {
            let prompt = keigo_prompts.read()[cur_idx].clone();
            let prompt_for_submit = prompt.clone();
            let stage_for_submit = prompt.stage;
            let stage_for_reveal = prompt.stage;
            let alt_joined = prompt.alt_forms.join(", ");

            rsx! {
                div { class: "stack-md",
                    {top_bar}

                    div { class: "conj-card stack-sm",
                        div { class: "row-between",
                            span { class: "conj-form-tag", "{prompt.register.label()}" }
                            span { class: "caption quiet", "{prompt.level} · Keigo" }
                        }
                        div { class: "prompt-center",
                            div { class: "jp", lang: "ja", style: "font-size: clamp(2rem, 6vw + 0.8rem, 2.8rem); font-weight: 500; color: var(--ink); line-height: 1.15;",
                                "{prompt.base_kanji}"
                            }
                            if prompt.base_kanji != prompt.base_kana {
                                div { class: "jp muted", lang: "ja", style: "font-size: 1rem;", "{prompt.base_kana}" }
                            }
                            div { class: "body-sm muted", "{prompt.meaning}" }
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
                                state.record_conjugation_attempt(
                                    stage_for_submit,
                                    elapsed_ms,
                                    ok,
                                    Some("keigo"),
                                );
                                if ok {
                                    let c = *correct_count.read() + 1;
                                    correct_count.set(c);
                                }
                                check_status.set(Some(ok));
                                revealed.set(true);
                            },
                            input {
                                r#type: "text",
                                class: "input jp",
                                placeholder: "Type plain or polite keigo (romaji, kana, or kanji)",
                                autocomplete: "off",
                                autocorrect: "off",
                                autocapitalize: "none",
                                spellcheck: "false",
                                enterkeyhint: "done",
                                inputmode: "text",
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
                                    state.record_conjugation_attempt(
                                        stage_for_reveal,
                                        elapsed_ms,
                                        false,
                                        Some("keigo"),
                                    );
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
                                    "Correct: {prompt.expected_plain_kanji} / {prompt.expected_polite_kanji}"
                                } else if !answer_input.read().trim().is_empty() {
                                    "Entered {preview_kana}. Expected {prompt.expected_plain_kanji} ({prompt.expected_plain_kana})."
                                } else {
                                    "Answer: {prompt.expected_plain_kanji} ({prompt.expected_plain_kana})."
                                }
                            }
                        }
                        div { class: "formation-box",
                            div { class: "row-line",
                                strong { class: "jp", lang: "ja", style: "font-size: 1.25rem; color: var(--ink);",
                                    "{prompt.expected_plain_kanji}"
                                }
                                span { class: "jp muted", lang: "ja", "{prompt.expected_plain_kana}" }
                            }
                            div { class: "caption muted jp", lang: "ja",
                                "Polite: {prompt.expected_polite_kanji} ({prompt.expected_polite_kana})"
                            }
                            if !alt_joined.is_empty() {
                                div { class: "caption quiet jp", lang: "ja",
                                    "Also accepted: {alt_joined}"
                                }
                            }
                            div { class: "caption muted", "{prompt.note}" }
                        }
                        button {
                            r#type: "button",
                            class: "btn btn-primary btn-block",
                            "data-kbd": "enter",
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
        DrillMode::Counters => {
            let prompt = counter_prompts.read()[cur_idx].clone();
            let prompt_for_submit = prompt.clone();
            let stage_for_submit = prompt.stage;
            let stage_for_reveal = prompt.stage;
            let code_for_submit = prompt.kind.code();
            let code_for_reveal = prompt.kind.code();

            rsx! {
                div { class: "stack-md",
                    {top_bar}

                    div { class: "conj-card stack-sm",
                        div { class: "row-between",
                            span { class: "conj-form-tag", "{prompt.kind.label()}" }
                            span { class: "caption quiet", "{prompt.level} · 助数詞" }
                        }
                        div { class: "prompt-center",
                            div { class: "jp tabular", lang: "ja", style: "font-size: clamp(2.2rem, 6.5vw + 0.8rem, 3.1rem); font-weight: 500; color: var(--ink); line-height: 1.15;",
                                "{prompt.display}"
                            }
                            div { class: "caption muted", "Type the Japanese reading in romaji or hiragana." }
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
                                state.record_conjugation_attempt(
                                    stage_for_submit,
                                    elapsed_ms,
                                    ok,
                                    Some(code_for_submit),
                                );
                                if ok {
                                    let c = *correct_count.read() + 1;
                                    correct_count.set(c);
                                }
                                check_status.set(Some(ok));
                                revealed.set(true);
                            },
                            input {
                                r#type: "text",
                                class: "input jp",
                                placeholder: "Reading in romaji or hiragana",
                                autocomplete: "off",
                                autocorrect: "off",
                                autocapitalize: "none",
                                spellcheck: "false",
                                enterkeyhint: "done",
                                inputmode: "text",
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
                                    state.record_conjugation_attempt(
                                        stage_for_reveal,
                                        elapsed_ms,
                                        false,
                                        Some(code_for_reveal),
                                    );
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
                                    "Correct: {prompt.expected_kana}"
                                } else if !answer_input.read().trim().is_empty() {
                                    "Entered {preview_kana}. Expected {prompt.expected_kana}."
                                } else {
                                    "Answer: {prompt.expected_kana}."
                                }
                            }
                        }
                        div { class: "formation-box",
                            div { class: "row-line",
                                strong { class: "jp", lang: "ja", style: "font-size: 1.35rem; color: var(--ink);",
                                    "{prompt.expected_kana}"
                                }
                                span { class: "caption quiet tabular", "{prompt.display}" }
                            }
                            if let Some(alt) = &prompt.alt_kana {
                                div { class: "caption quiet jp", lang: "ja", "Also accepted: {alt}" }
                            }
                            div { class: "caption muted", "{prompt.note}" }
                        }
                        button {
                            r#type: "button",
                            class: "btn btn-primary btn-block",
                            "data-kbd": "enter",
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
        DrillMode::Nuances => {
            let prompt = nuance_prompts.read()[cur_idx].clone();
            let stage_for_choice = prompt.stage;
            let expected_idx = prompt.expected_index;
            let kind_code = prompt.kind.code();
            let opt0 = prompt.options[0].clone();
            let opt1 = prompt.options[1].clone();
            let picked_idx = *chosen_opt.read();

            rsx! {
                div { class: "stack-md",
                    {top_bar}

                    div { class: "conj-card stack-sm",
                        div { class: "row-between",
                            span { class: "conj-form-tag", "{prompt.kind.label()}" }
                            span { class: "caption quiet", "{prompt.level} · {prompt.cue}" }
                        }
                        div { class: "prompt-center",
                            div { class: "jp", lang: "ja", style: "font-size: clamp(1.35rem, 3.8vw + 0.6rem, 1.85rem); font-weight: 500; color: var(--ink); line-height: 1.55;",
                                "{prompt.cloze_jp}"
                            }
                            div { class: "body-sm muted", "{prompt.cloze_en}" }
                        }
                    }

                    if !is_rev {
                        div { class: "grammar-choices",
                            for (opt_i, label) in [opt0, opt1].into_iter().enumerate() {
                                button {
                                    r#type: "button",
                                    class: "grammar-choice-btn jp",
                                    lang: "ja",
                                    onclick: move |_| {
                                        let ok = opt_i == expected_idx;
                                        let elapsed_ms = (Utc::now() - *card_started_at.read())
                                            .num_milliseconds()
                                            .clamp(0, 120_000) as u32;
                                        state.record_conjugation_attempt(
                                            stage_for_choice,
                                            elapsed_ms,
                                            ok,
                                            Some(kind_code),
                                        );
                                        if ok {
                                            let c = *correct_count.read() + 1;
                                            correct_count.set(c);
                                        }
                                        chosen_opt.set(Some(opt_i));
                                        check_status.set(Some(ok));
                                        revealed.set(true);
                                    },
                                    "{label}"
                                }
                            }
                        }
                    } else {
                        if let Some(ok) = *check_status.read() {
                            div {
                                class: if ok { "notice ok" } else { "notice error" },
                                if ok {
                                    "Correct: {prompt.expected}"
                                } else if let Some(pi) = picked_idx {
                                    "Picked {prompt.options[pi]}. Expected {prompt.expected}."
                                } else {
                                    "Answer: {prompt.expected}."
                                }
                            }
                        }
                        div { class: "formation-box",
                            div { class: "caption muted jp", lang: "ja",
                                "{prompt.expected}  vs  {prompt.distractor}"
                            }
                            div { class: "caption quiet", "{prompt.note}" }
                        }
                        button {
                            r#type: "button",
                            class: "btn btn-primary btn-block",
                            "data-kbd": "enter",
                            onclick: move |_| {
                                let next_i = *idx.read() + 1;
                                idx.set(next_i);
                                revealed.set(false);
                                check_status.set(None);
                                chosen_opt.set(None);
                                card_started_at.set(Utc::now());
                            },
                            if cur_num >= total_num { "Finish set" } else { "Next" }
                        }
                    }
                }
            }
        }
        DrillMode::Mimetics => {
            let prompt = mimetic_prompts.read()[cur_idx].clone();
            let stage_for_choice = prompt.stage;
            let expected_idx = prompt.correct_index;
            let kind_code = prompt.kind.code();
            let choices = prompt.choices.clone();
            let picked_idx = *chosen_opt.read();

            rsx! {
                div { class: "stack-md",
                    {top_bar}

                    div { class: "conj-card stack-sm",
                        div { class: "row-between",
                            span { class: "conj-form-tag", "{prompt.kind.label()}" }
                            span { class: "caption quiet", "{prompt.level} · オノマトペ" }
                        }
                        div { class: "prompt-center",
                            div { class: "jp", lang: "ja", style: "font-size: clamp(1.35rem, 3.8vw + 0.6rem, 1.85rem); font-weight: 500; color: var(--ink); line-height: 1.55;",
                                "{prompt.cloze_jp}"
                            }
                            div { class: "body-sm muted", "{prompt.cloze_en}" }
                        }
                    }

                    if !is_rev {
                        div { class: "grammar-choices",
                            for (opt_i, label) in choices.into_iter().enumerate() {
                                button {
                                    r#type: "button",
                                    class: "grammar-choice-btn jp",
                                    lang: "ja",
                                    onclick: move |_| {
                                        let ok = opt_i == expected_idx;
                                        let elapsed_ms = (Utc::now() - *card_started_at.read())
                                            .num_milliseconds()
                                            .clamp(0, 120_000) as u32;
                                        state.record_conjugation_attempt(
                                            stage_for_choice,
                                            elapsed_ms,
                                            ok,
                                            Some(kind_code),
                                        );
                                        if ok {
                                            let c = *correct_count.read() + 1;
                                            correct_count.set(c);
                                        }
                                        chosen_opt.set(Some(opt_i));
                                        check_status.set(Some(ok));
                                        revealed.set(true);
                                    },
                                    "{label}"
                                }
                            }
                        }
                    } else {
                        if let Some(ok) = *check_status.read() {
                            div {
                                class: if ok { "notice ok" } else { "notice error" },
                                if ok {
                                    "Correct: {prompt.expected} ({prompt.meaning})"
                                } else if let Some(pi) = picked_idx {
                                    "Picked {prompt.choices[pi]}. Expected {prompt.expected} ({prompt.meaning})."
                                } else {
                                    "Answer: {prompt.expected} ({prompt.meaning})."
                                }
                            }
                        }
                        div { class: "formation-box",
                            div { class: "caption muted jp", lang: "ja",
                                "{prompt.expected}  {prompt.meaning}"
                            }
                            div { class: "caption quiet", "{prompt.note}" }
                        }
                        button {
                            r#type: "button",
                            class: "btn btn-primary btn-block",
                            "data-kbd": "enter",
                            onclick: move |_| {
                                let next_i = *idx.read() + 1;
                                idx.set(next_i);
                                revealed.set(false);
                                check_status.set(None);
                                chosen_opt.set(None);
                                card_started_at.set(Utc::now());
                            },
                            if cur_num >= total_num { "Finish set" } else { "Next" }
                        }
                    }
                }
            }
        }
        DrillMode::Idioms => {
            let prompt = idiom_prompts.read()[cur_idx].clone();
            let stage_for_choice = prompt.stage;
            let expected_idx = prompt.correct_index;
            let kind_code = prompt.kind.code();
            let choices = prompt.choices.clone();
            let picked_idx = *chosen_opt.read();

            rsx! {
                div { class: "stack-md",
                    {top_bar}

                    div { class: "conj-card stack-sm",
                        div { class: "row-between",
                            span { class: "conj-form-tag", "{prompt.kind.label()}" }
                            span { class: "caption quiet", "{prompt.level} · Idiom" }
                        }
                        div { class: "prompt-center",
                            div { class: "jp", lang: "ja", style: "font-size: clamp(1.35rem, 3.8vw + 0.6rem, 1.85rem); font-weight: 500; color: var(--ink); line-height: 1.55;",
                                "{prompt.cloze_jp}"
                            }
                            div { class: "body-sm muted", "{prompt.cloze_en}" }
                        }
                    }

                    if !is_rev {
                        div { class: "grammar-choices",
                            for (opt_i, label) in choices.into_iter().enumerate() {
                                button {
                                    r#type: "button",
                                    class: "grammar-choice-btn jp",
                                    lang: "ja",
                                    onclick: move |_| {
                                        let ok = opt_i == expected_idx;
                                        let elapsed_ms = (Utc::now() - *card_started_at.read())
                                            .num_milliseconds()
                                            .clamp(0, 120_000) as u32;
                                        state.record_conjugation_attempt(
                                            stage_for_choice,
                                            elapsed_ms,
                                            ok,
                                            Some(kind_code),
                                        );
                                        if ok {
                                            let c = *correct_count.read() + 1;
                                            correct_count.set(c);
                                        }
                                        chosen_opt.set(Some(opt_i));
                                        check_status.set(Some(ok));
                                        revealed.set(true);
                                    },
                                    "{label}"
                                }
                            }
                        }
                    } else {
                        if let Some(ok) = *check_status.read() {
                            div {
                                class: if ok { "notice ok" } else { "notice error" },
                                if ok {
                                    "Correct: {prompt.expected} ({prompt.reading})"
                                } else if let Some(pi) = picked_idx {
                                    "Picked {prompt.choices[pi]}. Expected {prompt.expected} ({prompt.reading})."
                                } else {
                                    "Answer: {prompt.expected} ({prompt.reading})."
                                }
                            }
                        }
                        div { class: "formation-box",
                            div { class: "caption muted jp", lang: "ja",
                                "{prompt.expected}（{prompt.reading}）  {prompt.meaning}"
                            }
                            div { class: "caption quiet", "{prompt.note}" }
                        }
                        button {
                            r#type: "button",
                            class: "btn btn-primary btn-block",
                            "data-kbd": "enter",
                            onclick: move |_| {
                                let next_i = *idx.read() + 1;
                                idx.set(next_i);
                                revealed.set(false);
                                check_status.set(None);
                                chosen_opt.set(None);
                                card_started_at.set(Utc::now());
                            },
                            if cur_num >= total_num { "Finish set" } else { "Next" }
                        }
                    }
                }
            }
        }
        DrillMode::Particles => {
            let prompt = particle_prompts.read()[cur_idx].clone();
            let stage_for_choice = prompt.stage;
            let expected_idx = prompt.correct_index;
            let kind_code = prompt.kind.code();
            let choices = prompt.choices.clone();
            let picked_idx = *chosen_opt.read();

            rsx! {
                div { class: "stack-md",
                    {top_bar}

                    div { class: "conj-card stack-sm",
                        div { class: "row-between",
                            span { class: "conj-form-tag", "{prompt.kind.label()}" }
                            span { class: "caption quiet", "{prompt.level} · 助詞・接続" }
                        }
                        div { class: "prompt-center",
                            div { class: "jp", lang: "ja", style: "font-size: clamp(1.35rem, 3.8vw + 0.6rem, 1.85rem); font-weight: 500; color: var(--ink); line-height: 1.55;",
                                "{prompt.cloze_jp}"
                            }
                            div { class: "body-sm muted", "{prompt.cloze_en}" }
                        }
                    }

                    if !is_rev {
                        div { class: "grammar-choices",
                            for (opt_i, label) in choices.into_iter().enumerate() {
                                button {
                                    r#type: "button",
                                    class: "grammar-choice-btn jp",
                                    lang: "ja",
                                    onclick: move |_| {
                                        let ok = opt_i == expected_idx;
                                        let elapsed_ms = (Utc::now() - *card_started_at.read())
                                            .num_milliseconds()
                                            .clamp(0, 120_000) as u32;
                                        state.record_conjugation_attempt(
                                            stage_for_choice,
                                            elapsed_ms,
                                            ok,
                                            Some(kind_code),
                                        );
                                        if ok {
                                            let c = *correct_count.read() + 1;
                                            correct_count.set(c);
                                        }
                                        chosen_opt.set(Some(opt_i));
                                        check_status.set(Some(ok));
                                        revealed.set(true);
                                    },
                                    "{label}"
                                }
                            }
                        }
                    } else {
                        if let Some(ok) = *check_status.read() {
                            div {
                                class: if ok { "notice ok" } else { "notice error" },
                                if ok {
                                    "Correct: {prompt.expected} ({prompt.meaning})"
                                } else if let Some(pi) = picked_idx {
                                    "Picked {prompt.choices[pi]}. Expected {prompt.expected} ({prompt.meaning})."
                                } else {
                                    "Answer: {prompt.expected} ({prompt.meaning})."
                                }
                            }
                        }
                        div { class: "formation-box",
                            div { class: "caption muted jp", lang: "ja",
                                "{prompt.expected}  {prompt.meaning}"
                            }
                            div { class: "caption quiet", "{prompt.note}" }
                        }
                        button {
                            r#type: "button",
                            class: "btn btn-primary btn-block",
                            "data-kbd": "enter",
                            onclick: move |_| {
                                let next_i = *idx.read() + 1;
                                idx.set(next_i);
                                revealed.set(false);
                                check_status.set(None);
                                chosen_opt.set(None);
                                card_started_at.set(Utc::now());
                            },
                            if cur_num >= total_num { "Finish set" } else { "Next" }
                        }
                    }
                }
            }
        }
        DrillMode::Adverbs => {
            let prompt = adverb_prompts.read()[cur_idx].clone();
            let stage_for_choice = prompt.stage;
            let expected_idx = prompt.correct_index;
            let kind_code = prompt.kind.code();
            let choices = prompt.choices.clone();
            let picked_idx = *chosen_opt.read();

            rsx! {
                div { class: "stack-md",
                    {top_bar}

                    div { class: "conj-card stack-sm",
                        div { class: "row-between",
                            span { class: "conj-form-tag", "{prompt.kind.label()}" }
                            span { class: "caption quiet", "{prompt.level} · 副詞" }
                        }
                        div { class: "prompt-center",
                            div { class: "jp", lang: "ja", style: "font-size: clamp(1.35rem, 3.8vw + 0.6rem, 1.85rem); font-weight: 500; color: var(--ink); line-height: 1.55;",
                                "{prompt.cloze_jp}"
                            }
                            div { class: "body-sm muted", "{prompt.cloze_en}" }
                        }
                    }

                    if !is_rev {
                        div { class: "grammar-choices",
                            for (opt_i, label) in choices.into_iter().enumerate() {
                                button {
                                    r#type: "button",
                                    class: "grammar-choice-btn jp",
                                    lang: "ja",
                                    onclick: move |_| {
                                        let ok = opt_i == expected_idx;
                                        let elapsed_ms = (Utc::now() - *card_started_at.read())
                                            .num_milliseconds()
                                            .clamp(0, 120_000) as u32;
                                        state.record_conjugation_attempt(
                                            stage_for_choice,
                                            elapsed_ms,
                                            ok,
                                            Some(kind_code),
                                        );
                                        if ok {
                                            let c = *correct_count.read() + 1;
                                            correct_count.set(c);
                                        }
                                        chosen_opt.set(Some(opt_i));
                                        check_status.set(Some(ok));
                                        revealed.set(true);
                                    },
                                    "{label}"
                                }
                            }
                        }
                    } else {
                        if let Some(ok) = *check_status.read() {
                            div {
                                class: if ok { "notice ok" } else { "notice error" },
                                if ok {
                                    "Correct: {prompt.expected} ({prompt.reading})"
                                } else if let Some(pi) = picked_idx {
                                    "Picked {prompt.choices[pi]}. Expected {prompt.expected} ({prompt.reading})."
                                } else {
                                    "Answer: {prompt.expected} ({prompt.reading})."
                                }
                            }
                        }
                        div { class: "formation-box",
                            div { class: "caption muted jp", lang: "ja",
                                "{prompt.expected}（{prompt.reading}）  {prompt.meaning}"
                            }
                            div { class: "caption quiet", "{prompt.note}" }
                        }
                        button {
                            r#type: "button",
                            class: "btn btn-primary btn-block",
                            "data-kbd": "enter",
                            onclick: move |_| {
                                let next_i = *idx.read() + 1;
                                idx.set(next_i);
                                revealed.set(false);
                                check_status.set(None);
                                chosen_opt.set(None);
                                card_started_at.set(Utc::now());
                            },
                            if cur_num >= total_num { "Finish set" } else { "Next" }
                        }
                    }
                }
            }
        }
    }
}
