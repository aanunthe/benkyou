//! 4-hour auto-rotating "Word of the Day" pool for the Dashboard card and Android Home Widget.

use crate::model::{CurriculumManifest, ItemKind, JlptLevel, ManifestEntry};
use crate::romaji::{clean_kana_reading, kana_to_romaji};
use crate::srs::{summarize_all_levels, ProgressSnapshot, GATE_THRESHOLD};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub const WIDGET_POOL_SCHEMA_VERSION: u32 = 1;
pub const WIDGET_ROTATION_HOURS: u32 = 4;
const WIDGET_ROTATION_SECS: i64 = (WIDGET_ROTATION_HOURS as i64) * 3600;
const MAX_ENGLISH_LEN: usize = 48;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WordOfDayEntry {
    pub item_id: u32,
    pub level: JlptLevel,
    pub word: String,
    pub kana: String,
    pub romaji: String,
    pub english: String,
    pub is_vocab: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetPoolPayload {
    pub schema_version: u32,
    pub active_level: JlptLevel,
    pub rotation_hours: u32,
    pub words: Vec<WordOfDayEntry>,
}

/// Returns the user's current active unlocked JLPT level (matches DashboardView progression rule).
pub fn active_unlocked_level(
    manifest: &CurriculumManifest,
    snapshot: &ProgressSnapshot,
    now: DateTime<Utc>,
) -> JlptLevel {
    let level_rows = summarize_all_levels(manifest, snapshot, now);
    level_rows
        .iter()
        .find(|s| s.is_unlocked && s.readiness < GATE_THRESHOLD)
        .unwrap_or(&level_rows[4])
        .level
}

/// Returns the monotonically increasing 4-hour UTC slot index used to auto-rotate words.
pub fn rotation_slot_4h(now: DateTime<Utc>) -> u64 {
    (now.timestamp().max(0) / WIDGET_ROTATION_SECS) as u64
}

/// Deterministically picks the word for the given timestamp and optional manual cycle offset.
pub fn pick_word_for_time(
    pool: &[WordOfDayEntry],
    now: DateTime<Utc>,
    manual_offset: usize,
) -> Option<&WordOfDayEntry> {
    if pool.is_empty() {
        return None;
    }
    let idx = (rotation_slot_4h(now) as usize).wrapping_add(manual_offset) % pool.len();
    pool.get(idx)
}

/// Builds a compact, deterministically shuffled pool of words from the active unlocked JLPT level.
pub fn build_word_of_day_pool(
    manifest: &CurriculumManifest,
    snapshot: &ProgressSnapshot,
    now: DateTime<Utc>,
    max_words: usize,
) -> WidgetPoolPayload {
    let active_level = active_unlocked_level(manifest, snapshot, now);
    let level_entries = manifest.entries_in_level(active_level);

    let mut vocab: Vec<WordOfDayEntry> = level_entries
        .iter()
        .copied()
        .filter(|e| e.kind == ItemKind::Vocab)
        .filter_map(|e| entry_to_word(e, active_level, true))
        .collect();

    let mut words = if vocab.len() >= 20 {
        vocab
    } else {
        let mut fallback: Vec<WordOfDayEntry> = level_entries
            .iter()
            .copied()
            .filter(|e| e.kind == ItemKind::Kanji)
            .filter_map(|e| entry_to_word(e, active_level, false))
            .collect();
        vocab.append(&mut fallback);
        vocab
    };

    words.sort_by_key(|w| splitmix64((w.item_id as u64) ^ ((active_level as u64) << 32)));
    if max_words > 0 && words.len() > max_words {
        words.truncate(max_words);
    }

    WidgetPoolPayload {
        schema_version: WIDGET_POOL_SCHEMA_VERSION,
        active_level,
        rotation_hours: WIDGET_ROTATION_HOURS,
        words,
    }
}

fn entry_to_word(entry: &ManifestEntry, level: JlptLevel, is_vocab: bool) -> Option<WordOfDayEntry> {
    let word = entry.literal.trim();
    if word.is_empty() {
        return None;
    }

    let first_reading = entry
        .primary_reading
        .split(['、', ',', ';', '/'])
        .next()
        .unwrap_or("")
        .trim();
    let kana = clean_kana_reading(first_reading);
    if kana.is_empty() || !kana.chars().all(is_kana_char) {
        return None;
    }

    let romaji = kana_to_romaji(&kana);
    if romaji.is_empty() || !romaji.is_ascii() {
        return None;
    }

    let english = concise_english(&entry.primary_meaning);
    if english.is_empty() {
        return None;
    }

    Some(WordOfDayEntry {
        item_id: entry.id.raw(),
        level,
        word: word.to_string(),
        kana,
        romaji,
        english,
        is_vocab,
    })
}

fn is_kana_char(c: char) -> bool {
    matches!(c, '\u{3040}'..='\u{309F}' | '\u{30A0}'..='\u{30FF}')
}

fn concise_english(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.chars().count() <= MAX_ENGLISH_LEN {
        return trimmed.to_string();
    }
    // Prefer splitting cleanly at semicolon or comma boundaries.
    for sep in [';', ','] {
        if let Some(first) = trimmed.split(sep).next() {
            let f = first.trim();
            if !f.is_empty() && f.chars().count() <= MAX_ENGLISH_LEN {
                return f.to_string();
            }
        }
    }
    let mut out = String::new();
    for ch in trimmed.chars().take(MAX_ENGLISH_LEN - 1) {
        out.push(ch);
    }
    out.trim_end().to_string() + "…"
}

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}
