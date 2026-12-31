use crate::components::canvas::KanjiCanvas;
use crate::components::sentence::ContextualSentenceView;
use crate::state::{AppRoute, AppState};
use chrono::Utc;
use dioxus::prelude::*;
use kanji_core::srs::format_interval_days;
use kanji_core::{
    build_peer_distractors, build_sentence_order_puzzle, evaluate_stroke, kana_breakdown_for,
    match_prompt_cues, meaning_to_reading_cue, reading_matches, reading_matches_any,
    romaji_to_hiragana, writing_prompt_cues, CardKey, CardProgress, ItemId, ItemKind, RecallAngle,
    ReviewRating, SessionCardKind, SkillTrack, SrsEngine, WritingScaffold,
};

#[component]
pub fn PracticeView(mut state: AppState, single_item: Option<(ItemId, SkillTrack)>) -> Element {
    let mut completed_strokes = use_signal(|| 0usize);
    let mut mistakes = use_signal(|| 0u32);
    let mut feedback = use_signal(|| (String::new(), false));
    let mut reject_req = use_signal(|| (0u32, Vec::<[f32; 2]>::new()));
    let mut anim_one_req = use_signal(|| (0u32, 0usize));
    let mut reading_input = use_signal(String::new);
    let mut revealed = use_signal(|| false);
    let mut check_status = use_signal(|| Option::<bool>::None);
    let mut grammar_type_mode = use_signal(|| false);
    let mut picked_choice = use_signal(|| Option::<String>::None);
    let mut order_picked = use_signal(Vec::<usize>::new);
    let mut card_sig = use_signal(String::new);
    let mut card_started_at = use_signal(Utc::now);

    let active_pair: Option<(ItemId, SkillTrack, RecallAngle, usize, usize)> =
        if let Some((id, track)) = single_item {
            Some((id, track, RecallAngle::Standard, 1, 1))
        } else {
            let idx = *state.session_index.read();
            let sess = state.active_session.read().clone();
            if let Some(s) = sess {
                if let Some(card) = s.cards.get(idx).copied() {
                    match card.kind {
                        SessionCardKind::Learn => {
                            state.replace_route(AppRoute::Learn {
                                item_id: card.item_id,
                                in_session: true,
                            });
                            return rsx! {};
                        }
                        SessionCardKind::Review(track) => {
                            Some((card.item_id, track, card.angle, idx + 1, s.cards.len()))
                        }
                    }
                } else {
                    None
                }
            } else {
                None
            }
        };

    let Some((item_id, track, angle, cur_num, total_num)) = active_pair else {
        return rsx! {
            section { class: "section stack-md", style: "padding-top: 64px; text-align: center;",
                div { class: "jp", lang: "ja", style: "font-size: 2.6rem; color: var(--ink);", "完" }
                h1 { class: "page-title", "Session complete" }
                p { class: "body-sm muted", style: "margin: 0;",
                    "All queued cards have been updated in your review schedule."
                }
                button {
                    r#type: "button",
                    class: "btn btn-primary btn-block",
                    "data-kbd": "enter",
                    onclick: move |_| {
                        state.active_session.set(None);
                        let _ = state.go_back();
                    },
                    "Done"
                }
            }
        };
    };

    if let Some(entry) = state
        .manifest
        .read()
        .as_ref()
        .and_then(|m| m.entry_by_id(item_id).cloned())
    {
        state.ensure_pack_async(entry.stage.level());
    }

    let sig = format!("{}:{}:{angle:?}", item_id.raw(), track.code());
    if *card_sig.read() != sig {
        card_sig.set(sig.clone());
        completed_strokes.set(0);
        mistakes.set(0);
        feedback.set((String::new(), false));
        reading_input.set(String::new());
        revealed.set(false);
        check_status.set(None);
        grammar_type_mode.set(angle == RecallAngle::GrammarProduction);
        picked_choice.set(None);
        order_picked.set(Vec::new());
        card_started_at.set(Utc::now());
    }

    let Some(item) = state.item_by_id(item_id) else {
        return rsx! {
            section { class: "section",
                p { class: "body-sm muted", style: "margin: 0;", "Loading item..." }
            }
        };
    };

    let now = Utc::now();
    let key = CardKey::new(item.id, track);
    let item_stage = item.stage;
    let item_strokes_count = item.stroke_count;
    let card_prog = state
        .snapshot
        .read()
        .cards
        .get(&key)
        .cloned()
        .unwrap_or_else(|| CardProgress::newly_learned(key, now));
    let intervals = SrsEngine::default().preview_intervals(&card_prog, now);
    let progress_pct = (cur_num as f32 / total_num.max(1) as f32) * 100.0;

    let order_puzzle_opt = if track != SkillTrack::Writing
        && angle == RecallAngle::SentenceOrder
        && !item.sentences.is_empty()
    {
        let n = item.sentences.len();
        let start = (card_prog.reps as usize) % n;
        let seed = item.id.raw() as u64 ^ (card_prog.reps as u64).wrapping_mul(31);
        (0..n).find_map(|offset| {
            let s = &item.sentences[(start + offset) % n];
            build_sentence_order_puzzle(s, seed).map(|p| (s.clone(), p))
        })
    } else {
        None
    };

    let mtr_cue = meaning_to_reading_cue(&item);

    let mut advance = move |rating: ReviewRating, mistake_count: u32| {
        let elapsed_ms = (Utc::now() - *card_started_at.read())
            .num_milliseconds()
            .clamp(0, 120_000) as u32;
        state.submit_review_timed(
            item_id,
            item_stage,
            track,
            item_strokes_count,
            rating,
            mistake_count,
            elapsed_ms,
        );
        if single_item.is_some() {
            let _ = state.go_back();
        } else {
            let next_idx = *state.session_index.read() + 1;
            let next_card = state
                .active_session
                .read()
                .as_ref()
                .and_then(|s| s.cards.get(next_idx).copied());
            state.session_index.set(next_idx);
            if let Some(nc) = next_card {
                if nc.kind == SessionCardKind::Learn {
                    state.replace_route(AppRoute::Learn {
                        item_id: nc.item_id,
                        in_session: true,
                    });
                }
            }
        }
    };

    rsx! {
        div { class: "stack-md",
            div { class: "focus-bar",
                button {
                    r#type: "button",
                    class: "btn-text",
                    "data-kbd": "esc",
                    onclick: move |_| {
                        state.active_session.set(None);
                        let _ = state.go_back();
                    },
                    "Close"
                }
                if total_num > 1 {
                    div { class: "focus-progress",
                        div { class: "focus-progress-fill", style: "width: {progress_pct:.1}%;" }
                    }
                    span { class: "caption muted tabular", "{cur_num} / {total_num}" }
                } else {
                    span { class: "caption muted", "{track.label()}" }
                }
            }

            if track == SkillTrack::Writing && item.has_writing_track() {
                {
                    let scaffold = WritingScaffold::from_progress(state.snapshot.read().cards.get(&key));
                    let total_strokes = item.strokes.len();
                    let done_count = *completed_strokes.read();
                    let miss_count = *mistakes.read();
                    let done = done_count >= total_strokes;
                    let suggested = ReviewRating::from_writing_mistakes(miss_count);
                    let strokes_clone = item.strokes.clone();
                    let glyph_key = format!("prac-{}-{}", item.id.raw(), state.session_index.read());
                    let cues = writing_prompt_cues(&item);

                    rsx! {
                        div { class: "focus-split",
                            div { class: "area-prompt prompt-center",
                                h1 { class: "prompt-title", "{cues.primary}" }
                                if let Some(sub) = &cues.secondary {
                                    div {
                                        class: if item.kind == ItemKind::Kanji { "jp muted" } else { "caption muted" },
                                        lang: if item.kind == ItemKind::Kanji { "ja" } else { "en" },
                                        "{sub}"
                                    }
                                }
                                span {
                                    class: if scaffold == WritingScaffold::BlankRecall {
                                        "scaffold-pill strict"
                                    } else {
                                        "scaffold-pill"
                                    },
                                    "{scaffold.label()}"
                                }
                            }

                            div { class: "area-canvas canvas-stage",
                                KanjiCanvas {
                                    canvas_id: "practice-canvas".to_string(),
                                    glyph_key,
                                    strokes: item.strokes.clone(),
                                    completed_count: done_count,
                                    scaffold,
                                    animate_stroke_req: *anim_one_req.read(),
                                    reject_req: reject_req.read().clone(),
                                    on_stroke: move |pts: Vec<[f32; 2]>| {
                                        let expected = *completed_strokes.read();
                                        if expected >= strokes_clone.len() {
                                            return;
                                        }
                                        let eval = evaluate_stroke(&pts, &strokes_clone, expected, scaffold);
                                        if eval.accepted {
                                            let next = expected + 1;
                                            completed_strokes.set(next);
                                            if next >= strokes_clone.len() {
                                                feedback.set((String::new(), false));
                                            } else {
                                                feedback.set((format!("Stroke {} accepted.", expected + 1), false));
                                            }
                                        } else {
                                            let m = *mistakes.read() + 1;
                                            mistakes.set(m);
                                            let msg = eval
                                                .error
                                                .map(|e| e.message())
                                                .unwrap_or_else(|| "Off path. Try again.".into());
                                            feedback.set((msg, true));
                                            let n = reject_req.read().0 + 1;
                                            reject_req.set((n, pts));
                                            if scaffold != WritingScaffold::BlankRecall && m >= 2 {
                                                let a = anim_one_req.read().0 + 1;
                                                anim_one_req.set((a, expected));
                                            }
                                        }
                                    },
                                }
                                div { class: "stroke-pips", "aria-hidden": "true",
                                    for i in 0..total_strokes {
                                        span {
                                            key: "{i}",
                                            class: if i < done_count { "stroke-pip done" } else { "stroke-pip" },
                                        }
                                    }
                                }
                            }

                            div { class: "area-controls stack-sm",
                                div { class: "canvas-meta tabular",
                                    span { "Stroke {done_count.min(total_strokes)} of {total_strokes}" }
                                    if miss_count > 0 {
                                        span { style: "color: var(--err);",
                                            "{miss_count} miss"
                                        }
                                    }
                                }

                                if !feedback.read().0.is_empty() {
                                    div {
                                        class: if feedback.read().1 { "stroke-feedback error" } else { "stroke-feedback ok" },
                                        "{feedback.read().0}"
                                    }
                                }

                                if done {
                                    section { class: "section stack-sm",
                                        div { class: "row-line",
                                            span { class: "jp", lang: "ja", style: "font-size: 1.5rem; font-weight: 500;", "{item.literal}" }
                                            span { class: "caption quiet", "Suggested: {suggested.label()}" }
                                        }
                                        if let Some(note) = item
                                            .confusable_notes
                                            .clone()
                                            .or_else(|| kanji_core::confusable_tip(&item.literal))
                                        {
                                            div { class: "caption muted", "{note}" }
                                        }
                                        p { class: "caption quiet", style: "margin: 0;",
                                            if scaffold == WritingScaffold::BlankRecall {
                                                "Good or Easy keeps no assistance; Again brings back guided trace."
                                            } else {
                                                "Good or Easy keeps zero hints on future reviews."
                                            }
                                        }
                                        RatingButtons {
                                            intervals,
                                            suggested: Some(suggested),
                                            on_rate: move |r| advance(r, *mistakes.read()),
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            } else if let Some((sent, puzzle)) = order_puzzle_opt.clone() {
                // Authentic JLPT star-order sentence assembly drill (語順整序)
                {
                    let is_rev = *revealed.read();
                    let picked = order_picked.read().clone();
                    let chunk_count = puzzle.scrambled_chunks.len();
                    let ready_to_check = picked.len() == chunk_count;
                    let puzzle_for_check = puzzle.clone();
                    let suggested = match *check_status.read() {
                        Some(true) => ReviewRating::Good,
                        Some(false) => ReviewRating::Again,
                        None => ReviewRating::Good,
                    };

                    rsx! {
                        div { class: "stack-md",
                            div { class: "prompt-center",
                                span { class: "scaffold-pill strict", "Sentence order · 語順整序" }
                                p { class: "body-sm muted", style: "margin: 8px 0 0;",
                                    "{puzzle.en_text}"
                                }
                                if !is_rev {
                                    p { class: "caption quiet", style: "margin: 4px 0 0;",
                                        "Tap fragments in natural Japanese order."
                                    }
                                }
                            }

                            div { class: "order-tray jp", lang: "ja",
                                for pos in 0..chunk_count {
                                    {
                                        if let Some(&chip_idx) = picked.get(pos) {
                                            let label = puzzle.scrambled_chunks[chip_idx].clone();
                                            rsx! {
                                                button {
                                                    key: "slot-{pos}",
                                                    r#type: "button",
                                                    class: "order-slot filled",
                                                    disabled: is_rev,
                                                    onclick: move |_| {
                                                        if !*revealed.read() {
                                                            order_picked.write().retain(|&x| x != chip_idx);
                                                        }
                                                    },
                                                    "{label}"
                                                }
                                            }
                                        } else {
                                            let is_star = pos == puzzle.star_index;
                                            rsx! {
                                                span {
                                                    key: "slot-{pos}",
                                                    class: if is_star { "order-slot star" } else { "order-slot" },
                                                    if is_star { "★" } else { "＿" }
                                                }
                                            }
                                        }
                                    }
                                }
                                if !puzzle.trailing_punct.is_empty() {
                                    span { class: "order-punct", "{puzzle.trailing_punct}" }
                                }
                            }

                            if !is_rev {
                                div { class: "order-bank",
                                    for (chip_idx, chunk) in puzzle.scrambled_chunks.iter().enumerate() {
                                        {
                                            let is_used = picked.contains(&chip_idx);
                                            let label = chunk.clone();
                                            rsx! {
                                                button {
                                                    key: "chip-{chip_idx}",
                                                    r#type: "button",
                                                    class: if is_used { "order-chip used jp" } else { "order-chip jp" },
                                                    lang: "ja",
                                                    disabled: is_used,
                                                    onclick: move |_| {
                                                        let mut list = order_picked.write();
                                                        if !list.contains(&chip_idx) {
                                                            list.push(chip_idx);
                                                        }
                                                    },
                                                    "{label}"
                                                }
                                            }
                                        }
                                    }
                                }

                                button {
                                    r#type: "button",
                                    class: "btn btn-primary btn-block",
                                    disabled: !ready_to_check,
                                    onclick: move |_| {
                                        let cur = order_picked.read().clone();
                                        let ok = puzzle_for_check.matches_order(&cur);
                                        check_status.set(Some(ok));
                                        revealed.set(true);
                                    },
                                    "Check order"
                                }

                                div { class: "row-between",
                                    if !picked.is_empty() {
                                        button {
                                            r#type: "button",
                                            class: "btn-text",
                                            onclick: move |_| order_picked.set(Vec::new()),
                                            "Clear"
                                        }
                                    } else {
                                        span {}
                                    }
                                    button {
                                        r#type: "button",
                                        class: "btn-text",
                                        onclick: move |_| {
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
                                            "Correct order"
                                        } else {
                                            "Review the natural Japanese order below."
                                        }
                                    }
                                }
                                ContextualSentenceView {
                                    sentence: sent.clone(),
                                    reveal_target: true,
                                }
                                div { class: "stack-xs",
                                    if item.kind == ItemKind::Grammar {
                                        div { class: "row-line",
                                            strong { class: "jp", lang: "ja", style: "font-size: 1.25rem;", "{item.literal}" }
                                            span { class: "body-sm muted", "{item.primary_meaning()}" }
                                        }
                                        if let Some(formation) = &item.formation {
                                            div { class: "formation-box",
                                                span { class: "caption quiet", "Pattern" }
                                                div { class: "jp", lang: "ja", style: "font-weight: 600; color: var(--ink);", "{formation}" }
                                            }
                                        }
                                    } else {
                                        div { class: "row-line",
                                            strong { class: "jp", lang: "ja", style: "font-size: 1.35rem;", "{item.literal}" }
                                            span { class: "jp muted", lang: "ja", "{sent.target_reading}" }
                                        }
                                        span { class: "body-sm muted", "{item.primary_meaning()}" }
                                    }
                                }
                                RatingButtons {
                                    intervals,
                                    suggested: Some(suggested),
                                    on_rate: move |r| {
                                        let m = u32::from(matches!(*check_status.read(), Some(false)));
                                        advance(r, m);
                                    },
                                }
                            }
                        }
                    }
                }
            } else if track == SkillTrack::Grammar {
                // Interactive JLPT Grammar Cloze drill (4 choices OR romaji/kana typing)
                {
                    let sentence = if item.sentences.is_empty() {
                        None
                    } else {
                        Some(item.sentences[(card_prog.reps as usize) % item.sentences.len()].clone())
                    };
                    let expected_answer = sentence
                        .as_ref()
                        .map(|s| s.target_reading.clone())
                        .filter(|r| !r.is_empty())
                        .unwrap_or_else(|| item.primary_reading());
                    let preview_kana = romaji_to_hiragana(&reading_input.read());
                    let exp_for_submit = expected_answer.clone();
                    let is_rev = *revealed.read();
                    let is_typing = *grammar_type_mode.read();
                    let chosen_opt = picked_choice.read().clone();
                    let suggested = match *check_status.read() {
                        Some(true) => ReviewRating::Good,
                        Some(false) => ReviewRating::Again,
                        None => ReviewRating::Good,
                    };

                    let mut choices: Vec<String> = vec![expected_answer.clone()];
                    for d in &item.distractors {
                        if d != &expected_answer && !choices.contains(d) && choices.len() < 4 {
                            choices.push(d.clone());
                        }
                    }
                    if choices.len() > 1 {
                        let rot = (item.id.raw() as usize) % choices.len();
                        choices.rotate_left(rot);
                    }

                    rsx! {
                        div { class: "stack-md",
                            div { class: "prompt-center",
                                span {
                                    class: if angle == RecallAngle::GrammarProduction {
                                        "scaffold-pill strict"
                                    } else {
                                        "scaffold-pill"
                                    },
                                    if angle == RecallAngle::GrammarProduction {
                                        "Grammar production"
                                    } else {
                                        "Grammar cloze"
                                    }
                                }
                                if let Some(sent) = &sentence {
                                    p { class: "body-sm muted", style: "margin: 6px 0 0;",
                                        "{sent.en_text}"
                                    }
                                }
                            }

                            if let Some(sent) = sentence.clone() {
                                ContextualSentenceView {
                                    sentence: sent,
                                    reveal_target: is_rev,
                                    blank_target: true,
                                }
                            } else {
                                div { class: "sentence-block jp", lang: "ja", "{item.literal}" }
                            }

                            if !is_rev {
                                if !is_typing {
                                    div { class: "grammar-choices",
                                        for opt in choices.iter() {
                                            {
                                                let opt_click = opt.clone();
                                                let exp_click = expected_answer.clone();
                                                rsx! {
                                                    button {
                                                        key: "{opt}",
                                                        r#type: "button",
                                                        class: "grammar-choice-btn jp",
                                                        lang: "ja",
                                                        onclick: move |_| {
                                                            let ok = opt_click == exp_click;
                                                            picked_choice.set(Some(opt_click.clone()));
                                                            check_status.set(Some(ok));
                                                            revealed.set(true);
                                                        },
                                                        "{opt}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    button {
                                        r#type: "button",
                                        class: "btn-text",
                                        style: "align-self: center;",
                                        onclick: move |_| grammar_type_mode.set(true),
                                        "Type answer instead"
                                    }
                                } else {
                                    form {
                                        class: "stack-sm",
                                        onsubmit: move |e| {
                                            e.prevent_default();
                                            let ok = reading_matches(&reading_input.read(), &exp_for_submit);
                                            check_status.set(Some(ok));
                                            revealed.set(true);
                                        },
                                        input {
                                            r#type: "text",
                                            class: "input jp",
                                            placeholder: "Romaji or kana",
                                            autocomplete: "off",
                                            autocorrect: "off",
                                            autocapitalize: "none",
                                            spellcheck: "false",
                                            enterkeyhint: "done",
                                            inputmode: "text",
                                            value: "{reading_input}",
                                            oninput: move |e| reading_input.set(e.value()),
                                        }
                                        if !reading_input.read().is_empty() {
                                            div { class: "caption muted jp", lang: "ja", "{preview_kana}" }
                                        }
                                        button { r#type: "submit", class: "btn btn-primary btn-block", "Check" }
                                        button {
                                            r#type: "button",
                                            class: "btn-text",
                                            style: "align-self: center;",
                                            onclick: move |_| grammar_type_mode.set(false),
                                            "Show choices"
                                        }
                                    }
                                }
                            } else {
                                if let Some(ok) = *check_status.read() {
                                    div {
                                        class: if ok { "notice ok" } else { "notice error" },
                                        if ok {
                                            "Correct: {expected_answer}"
                                        } else if let Some(picked) = &chosen_opt {
                                            "Selected {picked}. Expected {expected_answer}."
                                        } else {
                                            "Entered {preview_kana}. Expected {expected_answer}."
                                        }
                                    }
                                }
                                div { class: "stack-xs",
                                    div { class: "row-line",
                                        strong { class: "jp", lang: "ja", style: "font-size: 1.25rem;", "{item.literal}" }
                                        span { class: "body-sm muted", "{item.primary_meaning()}" }
                                    }
                                    if let Some(formation) = &item.formation {
                                        div { class: "formation-box",
                                            span { class: "caption quiet", "Pattern" }
                                            div { class: "jp", lang: "ja", style: "font-weight: 600; color: var(--ink);", "{formation}" }
                                        }
                                    }
                                    if let Some(note) = &item.confusable_notes {
                                        div { class: "caption muted", "{note}" }
                                    }
                                }
                                RatingButtons {
                                    intervals,
                                    suggested: Some(suggested),
                                    on_rate: move |r| {
                                        let m = u32::from(matches!(*check_status.read(), Some(false)));
                                        advance(r, m);
                                    },
                                }
                            }
                        }
                    }
                }
            } else if angle == RecallAngle::MeaningToReading && mtr_cue.is_some() {
                // Reverse active recall: English meaning -> Japanese reading (romaji or kana)
                {
                    let prompt_cue = mtr_cue.clone().unwrap_or_default();
                    let expected_reading = item.primary_reading();
                    let valid_readings = item.all_valid_readings();
                    let valid_for_submit = if valid_readings.is_empty() {
                        vec![expected_reading.clone()]
                    } else {
                        valid_readings.clone()
                    };
                    let kun_line = item.kunyomi.join(", ");
                    let on_line = item.onyomi.join(", ");
                    let preview_kana = romaji_to_hiragana(&reading_input.read());
                    let kana_parts = kana_breakdown_for(&item.literal, &expected_reading);
                    let is_rev = *revealed.read();
                    let example = item.sentences.first().cloned();
                    let suggested = match *check_status.read() {
                        Some(true) => ReviewRating::Good,
                        Some(false) => ReviewRating::Again,
                        None => ReviewRating::Good,
                    };

                    rsx! {
                        div { class: "stack-md",
                            div { class: "prompt-center",
                                span { class: "scaffold-pill strict", "English to Japanese" }
                                h1 { class: "prompt-title", style: "margin-top: 8px;", "{prompt_cue}" }
                                p { class: "caption quiet", style: "margin: 0;",
                                    "Type the Japanese reading in romaji or kana."
                                }
                            }

                            if !is_rev {
                                form {
                                    class: "stack-sm",
                                    onsubmit: move |e| {
                                        e.prevent_default();
                                        let ok = reading_matches_any(&reading_input.read(), &valid_for_submit);
                                        check_status.set(Some(ok));
                                        revealed.set(true);
                                    },
                                    input {
                                        r#type: "text",
                                        class: "input jp",
                                        placeholder: "Romaji or kana",
                                        autocomplete: "off",
                                        autocorrect: "off",
                                        autocapitalize: "none",
                                        spellcheck: "false",
                                        enterkeyhint: "done",
                                        inputmode: "text",
                                        value: "{reading_input}",
                                        oninput: move |e| reading_input.set(e.value()),
                                    }
                                    if !reading_input.read().is_empty() {
                                        div { class: "caption muted jp", lang: "ja", "{preview_kana}" }
                                    }
                                    button { r#type: "submit", class: "btn btn-primary btn-block", "Check" }
                                    button {
                                        r#type: "button",
                                        class: "btn-text",
                                        style: "align-self: center;",
                                        onclick: move |_| {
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
                                            if valid_readings.len() > 1 {
                                                "Correct: {preview_kana} ({item.literal})"
                                            } else {
                                                "Correct: {item.literal} ({expected_reading})"
                                            }
                                        } else {
                                            "You entered {preview_kana}. Expected {expected_reading} ({item.literal})."
                                        }
                                    }
                                }
                                div { class: "stack-xs",
                                    div { class: "row-line",
                                        strong { class: "jp", lang: "ja", style: "font-size: 1.6rem;", "{item.literal}" }
                                        if valid_readings.len() <= 1 {
                                            span { class: "jp muted", lang: "ja", "{expected_reading}" }
                                        }
                                    }
                                    if !kana_parts.is_empty() {
                                        div { class: "caption muted jp", lang: "ja", "{kana_parts}" }
                                    }
                                    if valid_readings.len() > 1 {
                                        if !kun_line.is_empty() {
                                            div { class: "caption muted jp", lang: "ja",
                                                span { class: "quiet", style: "margin-right: 6px; font-family: var(--font-ui);", "kun" }
                                                "{kun_line}"
                                            }
                                        }
                                        if !on_line.is_empty() {
                                            div { class: "caption muted jp", lang: "ja",
                                                span { class: "quiet", style: "margin-right: 6px; font-family: var(--font-ui);", "on" }
                                                "{on_line}"
                                            }
                                        }
                                    }
                                    if let Some(sent) = example {
                                        div { class: "caption muted jp", lang: "ja", "{sent.jp_text}" }
                                        div { class: "caption quiet", "{sent.en_text}" }
                                    }
                                }
                                RatingButtons {
                                    intervals,
                                    suggested: Some(suggested),
                                    on_rate: move |r| {
                                        let m = u32::from(matches!(*check_status.read(), Some(false)));
                                        advance(r, m);
                                    },
                                }
                            }
                        }
                    }
                }
            } else if angle == RecallAngle::ReadingToCharacter
                || (angle == RecallAngle::MeaningToReading && mtr_cue.is_none())
            {
                // Discrimination drill: non-spoiling reading/romaji cue -> pick matching character/word among peers
                {
                    let cues = match_prompt_cues(&item);
                    let is_rev = *revealed.read();
                    let chosen_opt = picked_choice.read().clone();
                    let expected_lit = item.literal.clone();
                    let mut choices: Vec<String> = vec![expected_lit.clone()];
                    if let Some(manifest) = state.manifest.read().as_ref() {
                        if let Some(entry) = manifest.entry_by_id(item.id) {
                            for d in build_peer_distractors(manifest, entry, 3) {
                                if d != expected_lit && !choices.contains(&d) {
                                    choices.push(d);
                                }
                            }
                        }
                    }
                    if choices.len() > 1 {
                        let rot = (item.id.raw() as usize + card_prog.reps as usize) % choices.len();
                        choices.rotate_left(rot);
                    }
                    let suggested = match *check_status.read() {
                        Some(true) => ReviewRating::Good,
                        Some(false) => ReviewRating::Again,
                        None => ReviewRating::Good,
                    };

                    rsx! {
                        div { class: "stack-md",
                            div { class: "prompt-center",
                                span { class: "scaffold-pill", "Choose the match" }
                                h1 {
                                    class: if cues.is_japanese_primary { "prompt-title jp" } else { "prompt-title" },
                                    lang: if cues.is_japanese_primary { "ja" } else { "en" },
                                    style: "margin-top: 8px;",
                                    "{cues.primary}"
                                }
                                if let Some(sub) = &cues.secondary {
                                    p { class: "body-sm muted", style: "margin: 0;", "{sub}" }
                                }
                            }

                            if !is_rev {
                                div { class: "grammar-choices",
                                    for opt in choices.iter() {
                                        {
                                            let opt_click = opt.clone();
                                            let exp_click = expected_lit.clone();
                                            rsx! {
                                                button {
                                                    key: "{opt}",
                                                    r#type: "button",
                                                    class: "grammar-choice-btn jp",
                                                    lang: "ja",
                                                    style: "font-size: 1.55rem; min-height: 64px;",
                                                    onclick: move |_| {
                                                        let ok = opt_click == exp_click;
                                                        picked_choice.set(Some(opt_click.clone()));
                                                        check_status.set(Some(ok));
                                                        revealed.set(true);
                                                    },
                                                    "{opt}"
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                if let Some(ok) = *check_status.read() {
                                    div {
                                        class: if ok { "notice ok" } else { "notice error" },
                                        if ok {
                                            "Correct: {expected_lit}"
                                        } else if let Some(picked) = &chosen_opt {
                                            "Selected {picked}. Expected {expected_lit}."
                                        } else {
                                            "Expected {expected_lit}."
                                        }
                                    }
                                }
                                if let Some(sent) = item.sentences.first() {
                                    {
                                        let target_surface = sent
                                            .tokens
                                            .iter()
                                            .find(|t| t.is_target)
                                            .map(|t| t.surface.as_str())
                                            .unwrap_or(&sent.jp_text);
                                        let kana_parts = kana_breakdown_for(
                                            target_surface,
                                            &sent.target_reading,
                                        );
                                        rsx! {
                                            div { class: "stack-xs",
                                                div { class: "sentence-block jp", lang: "ja", "{sent.jp_text}" }
                                                if !kana_parts.is_empty() {
                                                    div { class: "caption muted jp", lang: "ja", style: "text-align: center;", "{kana_parts}" }
                                                }
                                                div { class: "body-sm muted", style: "text-align: center;", "{sent.en_text}" }
                                            }
                                        }
                                    }
                                }
                                if let Some(note) = item
                                    .confusable_notes
                                    .clone()
                                    .or_else(|| kanji_core::confusable_tip(&item.literal))
                                {
                                    div { class: "caption muted", "{note}" }
                                }
                                RatingButtons {
                                    intervals,
                                    suggested: Some(suggested),
                                    on_rate: move |r| {
                                        let m = u32::from(matches!(*check_status.read(), Some(false)));
                                        advance(r, m);
                                    },
                                }
                            }
                        }
                    }
                }
            } else {
                // Contextual sentence reading recall
                {
                    let sentence = if item.sentences.is_empty() {
                        None
                    } else {
                        Some(item.sentences[(card_prog.reps as usize) % item.sentences.len()].clone())
                    };
                    let expected_reading = sentence
                        .as_ref()
                        .map(|s| s.target_reading.clone())
                        .filter(|r| !r.is_empty())
                        .unwrap_or_else(|| item.primary_reading());
                    let valid_readings = item.all_valid_readings();
                    let kun_line = item.kunyomi.join(", ");
                    let on_line = item.onyomi.join(", ");
                    let preview_kana = romaji_to_hiragana(&reading_input.read());
                    let target_surface = sentence
                        .as_ref()
                        .and_then(|s| s.tokens.iter().find(|t| t.is_target).map(|t| t.surface.as_str()))
                        .unwrap_or(&item.literal);
                    let kana_parts = kana_breakdown_for(target_surface, &expected_reading);
                    let exp_for_submit = expected_reading.clone();
                    let is_rev = *revealed.read();
                    let is_alt_valid = !matches!(*check_status.read(), Some(true))
                        && item.kind == ItemKind::Kanji
                        && reading_matches_any(&reading_input.read(), &valid_readings);
                    let suggested = match *check_status.read() {
                        Some(true) => ReviewRating::Good,
                        Some(false) => ReviewRating::Again,
                        None => ReviewRating::Good,
                    };

                    rsx! {
                        div { class: "stack-md",
                            p { class: "caption quiet", style: "margin: 0; text-align: center;",
                                "Type the reading of the highlighted word."
                            }
                            if let Some(sent) = sentence.clone() {
                                ContextualSentenceView {
                                    sentence: sent,
                                    reveal_target: is_rev,
                                }
                            } else {
                                div { class: "sentence-block jp", lang: "ja", "{item.literal}" }
                            }

                            if !is_rev {
                                form {
                                    class: "stack-sm",
                                    onsubmit: move |e| {
                                        e.prevent_default();
                                        let ok = reading_matches(&reading_input.read(), &exp_for_submit);
                                        check_status.set(Some(ok));
                                        revealed.set(true);
                                    },
                                    input {
                                        r#type: "text",
                                        class: "input jp",
                                        placeholder: "Romaji or kana",
                                        autocomplete: "off",
                                        autocorrect: "off",
                                        autocapitalize: "none",
                                        spellcheck: "false",
                                        enterkeyhint: "done",
                                        inputmode: "text",
                                        value: "{reading_input}",
                                        oninput: move |e| reading_input.set(e.value()),
                                    }
                                    if !reading_input.read().is_empty() {
                                        div { class: "caption muted jp", lang: "ja", "{preview_kana}" }
                                    }
                                    button { r#type: "submit", class: "btn btn-primary btn-block", "Check" }
                                    button {
                                        r#type: "button",
                                        class: "btn-text",
                                        style: "align-self: center;",
                                        onclick: move |_| {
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
                                            "Correct: {expected_reading}"
                                        } else if is_alt_valid {
                                            "Valid reading for {item.literal}, but in this word it reads {expected_reading}."
                                        } else {
                                            "You entered {preview_kana}. Expected {expected_reading}."
                                        }
                                    }
                                }
                                div { class: "stack-xs",
                                    div { class: "row-line",
                                        strong { class: "jp", lang: "ja", style: "font-size: 1.35rem;",
                                            "{expected_reading}"
                                        }
                                        span { class: "body-sm muted", "{item.primary_meaning()}" }
                                    }
                                    if !kana_parts.is_empty() {
                                        div { class: "caption muted jp", lang: "ja", "{kana_parts}" }
                                    }
                                    if let Some(sent) = sentence {
                                        div { class: "body-sm muted", "{sent.en_text}" }
                                    }
                                    if item.kind == ItemKind::Kanji && valid_readings.len() > 1 {
                                        div { class: "caption quiet jp", lang: "ja",
                                            if !kun_line.is_empty() && !on_line.is_empty() {
                                                "kun: {kun_line}  ·  on: {on_line}"
                                            } else if !kun_line.is_empty() {
                                                "kun: {kun_line}"
                                            } else {
                                                "on: {on_line}"
                                            }
                                        }
                                    }
                                    if let Some(note) = item
                                        .confusable_notes
                                        .clone()
                                        .or_else(|| kanji_core::confusable_tip(&item.literal))
                                    {
                                        div { class: "caption quiet", "{note}" }
                                    }
                                }
                                RatingButtons {
                                    intervals,
                                    suggested: Some(suggested),
                                    on_rate: move |r| {
                                        let m = u32::from(matches!(*check_status.read(), Some(false)));
                                        advance(r, m);
                                    },
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct RatingButtonsProps {
    intervals: kanji_core::srs::IntervalPreview,
    suggested: Option<ReviewRating>,
    on_rate: EventHandler<ReviewRating>,
}

#[component]
fn RatingButtons(props: RatingButtonsProps) -> Element {
    rsx! {
        div { class: "rating-grid",
            for (idx, rating) in [ReviewRating::Again, ReviewRating::Hard, ReviewRating::Good, ReviewRating::Easy].into_iter().enumerate() {
                {
                    let iv = format_interval_days(props.intervals.for_rating(rating));
                    let is_sug = props.suggested == Some(rating);
                    let kbd_key = match idx {
                        0 => "1",
                        1 => "2",
                        2 => "3",
                        _ => "4",
                    };
                    let cls = match (rating, is_sug) {
                        (ReviewRating::Again, true) => "rating-btn again suggested",
                        (ReviewRating::Again, false) => "rating-btn again",
                        (_, true) => "rating-btn suggested",
                        (_, false) => "rating-btn",
                    };
                    rsx! {
                        button {
                            key: "{rating.label()}",
                            r#type: "button",
                            class: cls,
                            "data-kbd": kbd_key,
                            onclick: move |_| props.on_rate.call(rating),
                            span { class: "kbd-hint", "aria-hidden": "true", "{kbd_key}" }
                            span { "{rating.label()}" }
                            span { class: "interval tabular", "{iv}" }
                        }
                    }
                }
            }
        }
    }
}
