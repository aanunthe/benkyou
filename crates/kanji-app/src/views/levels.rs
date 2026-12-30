use crate::components::progress_bar::ProgressBar;
use crate::state::{AppRoute, AppState};
use chrono::Utc;
use dioxus::prelude::*;
use kanji_core::{
    hiragana_to_katakana, katakana_to_hiragana, radical_by_glyph, radical_by_number,
    radical_matches_query, romaji_to_hiragana, summarize_level, ItemKind, JlptLevel, SkillTrack,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum LevelFilter {
    All,
    Kana,
    Kanji,
    Vocab,
    Grammar,
}

impl LevelFilter {
    fn matches(self, kind: ItemKind) -> bool {
        match self {
            LevelFilter::All => true,
            LevelFilter::Kana => matches!(
                kind,
                ItemKind::Hiragana | ItemKind::Katakana | ItemKind::KanaDrill
            ),
            LevelFilter::Kanji => kind == ItemKind::Kanji,
            LevelFilter::Vocab => kind == ItemKind::Vocab,
            LevelFilter::Grammar => kind == ItemKind::Grammar,
        }
    }

    fn label(self) -> &'static str {
        match self {
            LevelFilter::All => "All",
            LevelFilter::Kana => "Kana",
            LevelFilter::Kanji => "Kanji",
            LevelFilter::Vocab => "Vocab",
            LevelFilter::Grammar => "Grammar",
        }
    }
}

#[component]
pub fn LevelsView(mut state: AppState) -> Element {
    let mut query = use_signal(String::new);
    let mut active_filter = use_signal(|| LevelFilter::All);
    let mut visible_limit = use_signal(|| 120usize);
    let selected_level = *state.selected_level.read();
    if !state.cache.read().has_pack(selected_level)
        && *state.loading_level.read() != Some(selected_level)
    {
        state.ensure_pack_async(selected_level);
    }

    let Some(manifest) = state.manifest.read().clone() else {
        return rsx! {
            section { class: "section",
                p { class: "body-sm muted", style: "margin: 0;", "Loading curriculum..." }
            }
        };
    };
    let snapshot = state.snapshot.read().clone();
    let now = Utc::now();
    let summary = summarize_level(&manifest, &snapshot, selected_level, now);
    let summary_pct = summary.readiness * 100.0;
    let cur_filter = *active_filter.read();
    let vis_limit = *visible_limit.read();

    let q = query.read().trim().to_ascii_lowercase();
    let q_hira = romaji_to_hiragana(&q);
    let q_kata = hiragana_to_katakana(&q_hira);

    let level_entries = manifest.entries_in_level(selected_level);
    let count_all = level_entries.len();
    let count_kana = level_entries
        .iter()
        .filter(|e| LevelFilter::Kana.matches(e.kind))
        .count();
    let count_kanji = level_entries
        .iter()
        .filter(|e| e.kind == ItemKind::Kanji)
        .count();
    let count_vocab = level_entries
        .iter()
        .filter(|e| e.kind == ItemKind::Vocab)
        .count();
    let count_grammar = level_entries
        .iter()
        .filter(|e| e.kind == ItemKind::Grammar)
        .count();

    let mut filter_options = vec![(LevelFilter::All, count_all)];
    if count_kana > 0 {
        filter_options.push((LevelFilter::Kana, count_kana));
    }
    if count_kanji > 0 {
        filter_options.push((LevelFilter::Kanji, count_kanji));
    }
    if count_vocab > 0 {
        filter_options.push((LevelFilter::Vocab, count_vocab));
    }
    if count_grammar > 0 {
        filter_options.push((LevelFilter::Grammar, count_grammar));
    }

    let stage_views: Vec<_> = {
        let cache_read = state.cache.read();
        let pack_item_map: std::collections::HashMap<_, _> = cache_read
            .pack(selected_level)
            .map(|pack| {
                pack.items
                    .iter()
                    .filter(|it| it.kind == ItemKind::Kanji)
                    .map(|it| (it.id, it))
                    .collect()
            })
            .unwrap_or_default();

        let matches_query = |e: &kanji_core::ManifestEntry| -> bool {
            if q.is_empty() {
                return true;
            }
            let reading_hira = katakana_to_hiragana(&e.primary_reading);
            if e.literal.contains(&q)
                || (!q_hira.is_empty()
                    && (e.literal.contains(&q_hira) || reading_hira.contains(&q_hira)))
                || (!q_kata.is_empty() && e.literal.contains(&q_kata))
                || e.primary_reading.to_lowercase().contains(&q)
                || e.primary_meaning.to_lowercase().contains(&q)
            {
                return true;
            }
            if e.kind == ItemKind::Kanji {
                if let Some(it) = pack_item_map.get(&e.id) {
                    if it.components.iter().any(|c| c.contains(&q))
                        || it.radical.as_deref().is_some_and(|r| r.contains(&q))
                    {
                        return true;
                    }
                    if let Some(rad_info) = it
                        .radical_number
                        .and_then(radical_by_number)
                        .or_else(|| it.radical.as_deref().and_then(radical_by_glyph))
                    {
                        return radical_matches_query(rad_info, &q);
                    }
                }
            }
            false
        };

        summary
            .stages
            .iter()
            .filter_map(|st| {
                let entries = manifest.entries_in_stage(st.stage);
                let filtered: Vec<_> = entries
                    .into_iter()
                    .filter(|e| cur_filter.matches(e.kind) && matches_query(e))
                    .cloned()
                    .collect();
                let locked = !st.is_unlocked;
                if !locked && filtered.is_empty() && (cur_filter != LevelFilter::All || !q.is_empty())
                {
                    None
                } else {
                    Some((st.clone(), filtered))
                }
            })
            .collect()
    };
    let total_matches: usize = stage_views.iter().map(|(_, f)| f.len()).sum();

    rsx! {
        div { class: "stack-md",
            section { class: "section stack-sm",
                div { class: "index-bar",
                    for lvl in JlptLevel::ALL {
                        button {
                            key: "{lvl}",
                            r#type: "button",
                            class: if selected_level == lvl { "index-tab active" } else { "index-tab" },
                            onclick: move |_| {
                                state.selected_level.set(lvl);
                                state.ensure_pack_async(lvl);
                                if lvl != JlptLevel::N5 && *active_filter.read() == LevelFilter::Kana {
                                    active_filter.set(LevelFilter::All);
                                }
                                visible_limit.set(120);
                            },
                            "{lvl}"
                        }
                    }
                }

                div { class: "row-line tabular",
                    h1 { class: "page-title", "{selected_level}: {summary_pct:.1}% ready" }
                    span { class: "caption muted",
                        "{summary.retained_count}/{summary.total_items} retained"
                    }
                }
                ProgressBar {
                    retained_ratio: summary.retained_count as f32 / summary.total_items.max(1) as f32,
                    learning_ratio: summary.learning_count as f32 / summary.total_items.max(1) as f32,
                    show_gate_label: true,
                    slim: true,
                }
            }

            div { class: "stack-xs",
                input {
                    class: "input",
                    placeholder: "Search kanji, radical, kana, romaji, or English",
                    value: "{query}",
                    oninput: move |e| {
                        query.set(e.value());
                        visible_limit.set(120);
                    },
                }

                div { class: "filter-bar", role: "tablist", "aria-label": "Filter items",
                    for (flt, cnt) in filter_options {
                        button {
                            key: "{flt.label()}",
                            r#type: "button",
                            class: if cur_filter == flt { "filter-chip active tabular" } else { "filter-chip tabular" },
                            onclick: move |_| {
                                active_filter.set(flt);
                                visible_limit.set(120);
                            },
                            "{flt.label()} ({cnt})"
                        }
                    }
                }
            }

            if total_matches == 0 && !q.is_empty() {
                section { class: "section",
                    div { class: "notice", "No matching items for \"{q}\"." }
                }
            }

            for (st, filtered) in stage_views {
                {
                    let stage = st.stage;
                    let locked = !st.is_unlocked;
                    let st_pct = st.readiness * 100.0;
                    let prereq_stage = stage.prerequisite().unwrap_or(stage);
                    let prereq_label = if prereq_stage.level() == JlptLevel::N5 {
                        format!("N5 {}", prereq_stage.label())
                    } else {
                        prereq_stage.label().to_string()
                    };

                    rsx! {
                        section { key: "{stage.code()}", class: "section",
                            div { class: "row-line",
                                div {
                                    span { style: "font-weight: 600; font-size: 1rem;", "{stage.label()}" }
                                    if locked {
                                        span { class: "state-note", style: "margin-left: 8px;", "Locked" }
                                    }
                                }
                                span { class: "caption muted tabular",
                                    "{st.retained_count}/{st.total_items} retained, {st_pct:.1}%"
                                }
                            }

                            if locked {
                                p { class: "body-sm muted", style: "margin: 0;",
                                    "Reach 80% in {prereq_label} to unlock this stage."
                                }
                            } else {
                                {
                                    let char_items: Vec<_> = filtered
                                        .iter()
                                        .filter(|e| {
                                            !matches!(e.kind, ItemKind::Grammar | ItemKind::Vocab)
                                        })
                                        .cloned()
                                        .collect();
                                    let vocab_items: Vec<_> = filtered
                                        .iter()
                                        .filter(|e| e.kind == ItemKind::Vocab)
                                        .cloned()
                                        .collect();
                                    let grammar_items: Vec<_> = filtered
                                        .iter()
                                        .filter(|e| e.kind == ItemKind::Grammar)
                                        .cloned()
                                        .collect();
                                    let remaining_chars = char_items.len().saturating_sub(vis_limit);
                                    let remaining_vocab = vocab_items.len().saturating_sub(vis_limit);
                                    rsx! {
                                        if !char_items.is_empty() {
                                            div { class: "char-grid",
                                                for entry in char_items.iter().take(vis_limit) {
                                                    {
                                                        let r = snapshot.entry_readiness(entry);
                                                        let cls = if r >= 0.85 {
                                                            "char-cell retained"
                                                        } else if r > 0.0 {
                                                            "char-cell learning"
                                                        } else {
                                                            "char-cell"
                                                        };
                                                        let item_id = entry.id;
                                                        let is_learned = snapshot.is_item_learned(entry);
                                                        let has_w = entry.has_writing_track();
                                                        let primary_t = entry.primary_track();
                                                        rsx! {
                                                            button {
                                                                key: "{entry.id.raw()}",
                                                                r#type: "button",
                                                                class: cls,
                                                                onclick: move |_| {
                                                                    state.ensure_pack_async(stage.level());
                                                                    if is_learned {
                                                                        state.navigate_to(AppRoute::Practice {
                                                                            single_item: Some((
                                                                                item_id,
                                                                                if has_w {
                                                                                    SkillTrack::Writing
                                                                                } else {
                                                                                    primary_t
                                                                                },
                                                                            )),
                                                                        });
                                                                    } else {
                                                                        state.navigate_to(AppRoute::Learn {
                                                                            item_id,
                                                                            in_session: false,
                                                                        });
                                                                    }
                                                                },
                                                                span { class: "glyph", lang: "ja", "{entry.literal}" }
                                                                span { class: "sub", "{entry.primary_reading}" }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            if remaining_chars > 0 {
                                                button {
                                                    r#type: "button",
                                                    class: "btn btn-block tabular",
                                                    onclick: move |_| {
                                                        let next = *visible_limit.read() + 120;
                                                        visible_limit.set(next);
                                                    },
                                                    "Show more ({remaining_chars} remaining)"
                                                }
                                            }
                                        }
                                        if !vocab_items.is_empty() {
                                            div { class: "stack-xs", style: "margin-top: 8px;",
                                                h3 { class: "section-heading", "Vocabulary ({vocab_items.len()})" }
                                                div { class: "grammar-list",
                                                    for entry in vocab_items.iter().take(vis_limit) {
                                                        {
                                                            let r = snapshot.entry_readiness(entry);
                                                            let cls = if r >= 0.85 {
                                                                "grammar-row retained"
                                                            } else if r > 0.0 {
                                                                "grammar-row learning"
                                                            } else {
                                                                "grammar-row"
                                                            };
                                                            let item_id = entry.id;
                                                            let is_learned = snapshot.is_item_learned(entry);
                                                            rsx! {
                                                                button {
                                                                    key: "{entry.id.raw()}",
                                                                    r#type: "button",
                                                                    class: cls,
                                                                    onclick: move |_| {
                                                                        state.ensure_pack_async(stage.level());
                                                                        if is_learned {
                                                                            state.navigate_to(AppRoute::Practice {
                                                                                single_item: Some((
                                                                                    item_id,
                                                                                    SkillTrack::ContextReading,
                                                                                )),
                                                                            });
                                                                        } else {
                                                                            state.navigate_to(AppRoute::Learn {
                                                                                item_id,
                                                                                in_session: false,
                                                                            });
                                                                        }
                                                                    },
                                                                    div { class: "row-line",
                                                                        span { class: "jp", lang: "ja", style: "font-weight: 600;", "{entry.literal}" }
                                                                        span { class: "caption quiet jp", lang: "ja", "{entry.primary_reading}" }
                                                                    }
                                                                    span { class: "caption muted", "{entry.primary_meaning}" }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                                if remaining_vocab > 0 {
                                                    button {
                                                        r#type: "button",
                                                        class: "btn btn-block tabular",
                                                        onclick: move |_| {
                                                            let next = *visible_limit.read() + 120;
                                                            visible_limit.set(next);
                                                        },
                                                        "Show more vocabulary ({remaining_vocab} remaining)"
                                                    }
                                                }
                                            }
                                        }
                                        if !grammar_items.is_empty() {
                                            div { class: "stack-xs", style: "margin-top: 8px;",
                                                h3 { class: "section-heading", "Grammar ({grammar_items.len()})" }
                                                div { class: "grammar-list",
                                                    for entry in grammar_items.iter() {
                                                        {
                                                            let r = snapshot.entry_readiness(entry);
                                                            let cls = if r >= 0.85 {
                                                                "grammar-row retained"
                                                            } else if r > 0.0 {
                                                                "grammar-row learning"
                                                            } else {
                                                                "grammar-row"
                                                            };
                                                            let item_id = entry.id;
                                                            let is_learned = snapshot.is_item_learned(entry);
                                                            rsx! {
                                                                button {
                                                                    key: "{entry.id.raw()}",
                                                                    r#type: "button",
                                                                    class: cls,
                                                                    onclick: move |_| {
                                                                        state.ensure_pack_async(stage.level());
                                                                        if is_learned {
                                                                            state.navigate_to(AppRoute::Practice {
                                                                                single_item: Some((
                                                                                    item_id,
                                                                                    SkillTrack::Grammar,
                                                                                )),
                                                                            });
                                                                        } else {
                                                                            state.navigate_to(AppRoute::Learn {
                                                                                item_id,
                                                                                in_session: false,
                                                                            });
                                                                        }
                                                                    },
                                                                    span { class: "jp", lang: "ja", style: "font-weight: 600;", "{entry.literal}" }
                                                                    span { class: "caption muted", "{entry.primary_meaning}" }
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
                    }
                }
            }
        }
    }
}
