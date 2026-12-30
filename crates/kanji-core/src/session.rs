use crate::model::{
    CurriculumManifest, CurriculumStage, ItemId, ItemKind, ManifestEntry, SkillTrack, StudyItem,
};
use crate::planner::PlanProjection;
use crate::romaji::{kana_to_romaji, normalize_reading};
use crate::srs::{CardKey, ProgressSnapshot};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Active-recall presentation angle selected silently for a review card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum RecallAngle {
    /// Default track drill (KanjiVG writing canvas, sentence reading, or grammar choices).
    #[default]
    Standard,
    /// Reverse recall: English meaning prompt -> type Japanese reading (romaji/kana).
    MeaningToReading,
    /// Discrimination: reading + English cue -> choose exact character/word among same-stage peers.
    ReadingToCharacter,
    /// Active grammar production: typed cloze answer required upfront (no choices shown first).
    GrammarProduction,
    /// JLPT star-order sentence assembly: arrange scrambled Japanese fragments in natural order.
    SentenceOrder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionCardKind {
    /// Mandatory first-encounter Learn walkthrough before entering Practice/SRS.
    Learn,
    /// Scheduled FSRS practice card for a single independent track.
    Review(SkillTrack),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionCard {
    pub item_id: ItemId,
    pub stage: CurriculumStage,
    pub kind: SessionCardKind,
    #[serde(default)]
    pub angle: RecallAngle,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TodayQuota {
    pub total_due_reviews: usize,
    pub queued_reviews: usize,
    pub new_items_target: usize,
    pub queued_new_items: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DailySessionPlan {
    pub quota: TodayQuota,
    pub cards: Vec<SessionCard>,
}

/// Deterministically builds Today's Session:
/// 1) Due FSRS reviews first (oldest due first, up to `max_reviews_per_session`).
/// 2) New unlearned items (entering mandatory Learn mode) from the earliest unlocked
///    incomplete stage, up to today's planner budget.
pub fn build_today_session(
    manifest: &CurriculumManifest,
    snapshot: &ProgressSnapshot,
    projection: &PlanProjection,
    now: DateTime<Utc>,
    max_reviews_per_session: usize,
) -> DailySessionPlan {
    let mut due_keys: Vec<(DateTime<Utc>, CardKey, CurriculumStage)> = Vec::new();
    for entry in &manifest.entries {
        if let Some(pc) = snapshot.card(entry.id, entry.primary_track()) {
            if pc.is_due(now) {
                due_keys.push((pc.due_at, pc.key, entry.stage));
            }
        }
        if entry.has_writing_track() {
            if let Some(wc) = snapshot.card(entry.id, SkillTrack::Writing) {
                if wc.is_due(now) {
                    due_keys.push((wc.due_at, wc.key, entry.stage));
                }
            }
        }
    }
    due_keys.sort_by_key(|(due, key, _)| (*due, *key));

    let total_due_reviews = due_keys.len();
    let review_limit = max_reviews_per_session.max(10);
    let mut cards: Vec<SessionCard> = due_keys
        .into_iter()
        .take(review_limit)
        .map(|(_, key, stage)| SessionCard {
            item_id: key.item_id,
            stage,
            kind: SessionCardKind::Review(key.track),
            angle: RecallAngle::Standard,
        })
        .collect();
    let queued_reviews = cards.len();

    let new_target = projection.new_items_per_day as usize;
    let mut queued_new_items = 0usize;

    if new_target > 0 {
        for stage in CurriculumStage::ALL {
            if stage.level() > projection.target_level {
                break;
            }
            if !snapshot.is_stage_unlocked(manifest, stage) {
                break;
            }
            for entry in manifest.entries_in_stage(stage) {
                if queued_new_items >= new_target {
                    break;
                }
                if !snapshot.is_item_learned(entry) {
                    cards.push(SessionCard {
                        item_id: entry.id,
                        stage,
                        kind: SessionCardKind::Learn,
                        angle: RecallAngle::Standard,
                    });
                    queued_new_items += 1;
                }
            }
            if queued_new_items >= new_target {
                break;
            }
        }
    }

    DailySessionPlan {
        quota: TodayQuota {
            total_due_reviews,
            queued_reviews,
            new_items_target: new_target,
            queued_new_items,
        },
        cards,
    }
}

/// Deterministically selects `count` distinct same-kind distractor literals,
/// prioritizing confusable lookalike twins first, then same-stage similar-stroke peers.
pub fn build_peer_distractors(
    manifest: &CurriculumManifest,
    target: &ManifestEntry,
    count: usize,
) -> Vec<String> {
    let mut out = Vec::with_capacity(count);

    // Prioritize known visual confusable twins present in the manifest first.
    for peer_lit in crate::confusables::confusable_peers(&target.literal) {
        if out.len() >= count {
            break;
        }
        if let Some(found) = manifest.entries.iter().find(|e| {
            e.id != target.id && e.kind == target.kind && e.literal == peer_lit
        }) {
            if !out.contains(&found.literal) {
                out.push(found.literal.clone());
            }
        }
    }

    if out.len() >= count {
        return out;
    }

    let mut peers: Vec<&ManifestEntry> = manifest
        .entries_in_stage(target.stage)
        .into_iter()
        .filter(|e| {
            e.id != target.id
                && e.kind == target.kind
                && e.literal != target.literal
                && !out.contains(&e.literal)
        })
        .collect();

    if out.len() + peers.len() < count {
        for e in &manifest.entries {
            if e.id != target.id
                && e.kind == target.kind
                && e.literal != target.literal
                && !out.contains(&e.literal)
                && !peers.iter().any(|p| p.id == e.id)
            {
                peers.push(e);
            }
        }
    }

    peers.sort_by_key(|p| {
        let script_mismatch = u8::from(script_bucket(&p.literal) != script_bucket(&target.literal));
        let stroke_diff = p.stroke_count.abs_diff(target.stroke_count);
        let hash = (p.id.raw().wrapping_mul(2_654_435_761)) ^ target.id.raw().wrapping_mul(40_503);
        (script_mismatch, stroke_diff, hash)
    });

    for p in peers {
        if out.len() >= count {
            break;
        }
        if !out.contains(&p.literal) {
            out.push(p.literal.clone());
        }
    }
    out
}

/// Non-spoiling prompt cues rendered before the learner answers a matching or writing drill.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptCues {
    pub primary: String,
    pub secondary: Option<String>,
    pub is_japanese_primary: bool,
}

fn contains_cjk_kanji(s: &str) -> bool {
    s.chars()
        .any(|c| matches!(c, '\u{4E00}'..='\u{9FFF}' | '\u{3400}'..='\u{4DBF}' | '々'))
}

fn contains_japanese_script(s: &str) -> bool {
    s.chars().any(|c| {
        matches!(
            c,
            '\u{3040}'..='\u{309F}'
                | '\u{30A0}'..='\u{30FF}'
                | '\u{4E00}'..='\u{9FFF}'
                | '\u{3400}'..='\u{4DBF}'
                | '々'
        )
    })
}

fn script_bucket(s: &str) -> u8 {
    if contains_cjk_kanji(s) {
        return 0;
    }
    let mut kata = 0usize;
    let mut hira = 0usize;
    for c in s.chars() {
        if matches!(c, '\u{30A1}'..='\u{30FA}') {
            kata += 1;
        } else if matches!(c, '\u{3041}'..='\u{3096}') {
            hira += 1;
        }
    }
    if kata > 0 && kata >= hira {
        1
    } else {
        2
    }
}

fn strip_japanese_parentheticals(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut buf = String::new();
    let mut depth = 0usize;

    for c in raw.chars() {
        if depth == 0 {
            if matches!(c, '(' | '（') {
                depth = 1;
                buf.clear();
            } else {
                out.push(c);
            }
        } else if matches!(c, '(' | '（') {
            depth += 1;
            buf.push(c);
        } else if matches!(c, ')' | '）') {
            depth -= 1;
            if depth == 0 {
                if !contains_japanese_script(&buf) {
                    out.push('(');
                    out.push_str(buf.trim());
                    out.push(')');
                }
                buf.clear();
            } else {
                buf.push(c);
            }
        } else {
            buf.push(c);
        }
    }
    if depth > 0 && !contains_japanese_script(&buf) {
        out.push('(');
        out.push_str(buf.trim());
    }

    let collapsed = out.split_whitespace().collect::<Vec<_>>().join(" ");
    collapsed
        .trim_end_matches([',', ';', '/', '-', ' '])
        .trim()
        .to_string()
}

fn single_kana_cue(literal: &str, reading: &str, kind: ItemKind) -> PromptCues {
    let (primary, secondary) = match literal {
        "を" => ("wo".to_string(), "Hiragana · object particle"),
        "ヲ" => ("wo".to_string(), "Katakana"),
        "ー" => ("long vowel mark".to_string(), "Katakana"),
        "゛" => ("dakuten voicing mark".to_string(), "Katakana"),
        "゜" => ("handakuten semi-voicing mark".to_string(), "Katakana"),
        _ => {
            let src = if !reading.trim().is_empty() {
                reading
            } else {
                literal
            };
            let label = if kind == ItemKind::Hiragana {
                "Hiragana"
            } else {
                "Katakana"
            };
            (kana_to_romaji(src), label)
        }
    };
    PromptCues {
        primary,
        secondary: Some(secondary.to_string()),
        is_japanese_primary: false,
    }
}

/// Builds non-spoiling cues for `RecallAngle::ReadingToCharacter` ("Choose the match") drills.
/// Kana and pure-kana words use Hepburn romaji instead of echoing the target kana characters.
pub fn match_prompt_cues(item: &StudyItem) -> PromptCues {
    if matches!(item.kind, ItemKind::Hiragana | ItemKind::Katakana) {
        return single_kana_cue(&item.literal, &item.primary_reading(), item.kind);
    }

    let raw_reading = item.primary_reading();
    let first_reading = raw_reading
        .split(['、', ',', ';', '/'])
        .next()
        .unwrap_or(&raw_reading)
        .trim();
    let reading_leaks = !first_reading.is_empty()
        && (first_reading.contains(&item.literal)
            || normalize_reading(first_reading) == normalize_reading(&item.literal));

    if !contains_cjk_kanji(&item.literal) || reading_leaks {
        let src = if !first_reading.is_empty() {
            first_reading
        } else {
            &item.literal
        };
        let primary = kana_to_romaji(src);
        let raw_meaning = item.primary_meaning();
        let cleaned = strip_japanese_parentheticals(raw_meaning);
        let secondary = if !cleaned.is_empty()
            && !contains_japanese_script(&cleaned)
            && !cleaned.contains(&item.literal)
        {
            Some(cleaned)
        } else {
            let is_kata = script_bucket(&item.literal) == 1;
            let script_name = if is_kata { "Katakana" } else { "Hiragana" };
            let label = if raw_meaning.to_ascii_lowercase().contains("confusable") {
                format!("{script_name} · confusable pair")
            } else {
                script_name.to_string()
            };
            Some(label)
        };
        PromptCues {
            primary,
            secondary,
            is_japanese_primary: false,
        }
    } else {
        let cleaned = strip_japanese_parentheticals(item.primary_meaning());
        let secondary = if !cleaned.is_empty() && !cleaned.contains(&item.literal) {
            Some(cleaned)
        } else {
            None
        };
        PromptCues {
            primary: raw_reading,
            secondary,
            is_japanese_primary: true,
        }
    }
}

/// Builds non-spoiling cues for `SkillTrack::Writing` drills so blank-recall never leaks glyphs.
pub fn writing_prompt_cues(item: &StudyItem) -> PromptCues {
    if matches!(item.kind, ItemKind::Hiragana | ItemKind::Katakana) {
        return single_kana_cue(&item.literal, &item.primary_reading(), item.kind);
    }

    let cleaned = strip_japanese_parentheticals(item.primary_meaning());
    let primary = if !cleaned.is_empty() && !cleaned.contains(&item.literal) {
        cleaned
    } else {
        item.primary_meaning().to_string()
    };

    let kun_line = item
        .kunyomi
        .iter()
        .filter(|r| !r.contains(&item.literal))
        .take(2)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    let on_line = item
        .onyomi
        .iter()
        .filter(|r| !r.contains(&item.literal))
        .take(2)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    let readings_line = match (kun_line.is_empty(), on_line.is_empty()) {
        (false, false) => Some(format!("{kun_line} / {on_line}")),
        (false, true) => Some(kun_line),
        (true, false) => Some(on_line),
        (true, true) => None,
    };

    PromptCues {
        primary,
        secondary: readings_line,
        is_japanese_primary: false,
    }
}

/// Returns a non-spoiling English cue for `RecallAngle::MeaningToReading`, or `None`
/// if the item has no safe English prompt (e.g., single kana or meanings containing Japanese script).
pub fn sanitize_meaning_to_reading_cue(
    kind: ItemKind,
    literal: &str,
    primary_reading: &str,
    primary_meaning: &str,
) -> Option<String> {
    if matches!(kind, ItemKind::Hiragana | ItemKind::Katakana) {
        return None;
    }
    let clean = strip_japanese_parentheticals(primary_meaning);
    if clean.is_empty()
        || contains_japanese_script(&clean)
        || clean.contains(literal)
        || (!primary_reading.is_empty() && clean.eq_ignore_ascii_case(&kana_to_romaji(primary_reading)))
    {
        return None;
    }
    Some(clean)
}

/// Convenience wrapper over `sanitize_meaning_to_reading_cue` for a loaded `StudyItem`.
pub fn meaning_to_reading_cue(item: &StudyItem) -> Option<String> {
    sanitize_meaning_to_reading_cue(
        item.kind,
        &item.literal,
        &item.primary_reading(),
        item.primary_meaning(),
    )
}

/// Returns true when a manifest entry can safely be quizzed with `RecallAngle::MeaningToReading`.
pub fn supports_meaning_to_reading(entry: &ManifestEntry) -> bool {
    sanitize_meaning_to_reading_cue(
        entry.kind,
        &entry.literal,
        &entry.primary_reading,
        &entry.primary_meaning,
    )
    .is_some()
}
