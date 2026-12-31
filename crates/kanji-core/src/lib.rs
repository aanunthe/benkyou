//! Core domain, stroke engine, SRS scheduler, certification plan dates,
//! session builder, backup, and storage for Benkyou.

pub mod adaptive;
pub mod adverbs;
pub mod backup;
pub mod confusables;
pub mod conjugation;
pub mod counters;
pub mod idioms;
pub mod model;
pub mod nuances;
pub mod onomatopoeia;
pub mod pack;
pub mod particles;
pub mod planner;
pub mod radicals;
pub mod reading;
pub mod reminders;
pub mod romaji;
pub mod sentence_order;
pub mod session;
pub mod srs;
pub mod storage;
pub mod stroke;
pub mod update;
pub mod word_widget;

/// Shared deterministic PRNG (no OS entropy needed on WASM/mobile).
pub(crate) fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Ranks a static drill bank up to `max_level`, weighting weaker categories earlier.
pub(crate) fn rank_adaptive_bank<'a, T>(
    bank: &'a [T],
    max_level: JlptLevel,
    rng: &mut u64,
    count: usize,
    weakness: &std::collections::BTreeMap<String, u32>,
    level_of: impl Fn(&T) -> JlptLevel,
    code_of: impl Fn(&T) -> &str,
) -> (Vec<&'a T>, Vec<&'a T>) {
    let pool: Vec<&T> = bank.iter().filter(|e| level_of(e) <= max_level).collect();
    if count == 0 || pool.is_empty() {
        return (Vec::new(), pool);
    }
    let mut ranked: Vec<(u32, u64, &T)> = pool
        .iter()
        .copied()
        .map(|e| {
            let w = weakness.get(code_of(e)).copied().unwrap_or(0);
            let jitter = splitmix64(rng);
            let bucket = if w > 0 && (jitter % 10) < (w.min(6) as u64 + 2) {
                0
            } else {
                1
            };
            (bucket, jitter, e)
        })
        .collect();
    ranked.sort_by_key(|(bucket, jitter, _)| (*bucket, *jitter));
    let picked = ranked
        .into_iter()
        .take(count.min(pool.len()))
        .map(|(_, _, e)| e)
        .collect();
    (picked, pool)
}

/// Shuffles 4 strings deterministically and returns `(choices, index_of_original_0)`.
pub(crate) fn shuffle_4_choices(opts: [String; 4], rng: &mut u64) -> ([String; 4], usize) {
    let mut order = [0usize, 1, 2, 3];
    for i in (1..4).rev() {
        let j = (splitmix64(rng) as usize) % (i + 1);
        order.swap(i, j);
    }
    let choices = [
        opts[order[0]].clone(),
        opts[order[1]].clone(),
        opts[order[2]].clone(),
        opts[order[3]].clone(),
    ];
    let correct_index = order.iter().position(|&k| k == 0).unwrap_or(0);
    (choices, correct_index)
}

pub use adaptive::{
    build_adaptive_session, build_intensive_drill, build_weak_spot_gauntlet, pick_recall_angle,
    AdaptiveProfile, FluencyTier, SectionTimingStats,
};
pub use adverbs::{
    build_adverb_drill_adaptive, AdverbEntry, AdverbKind, AdverbPrompt, ADVERB_BANK,
};
pub use backup::{BackupError, BackupSnapshot};
pub use confusables::{confusable_peers, confusable_tip, ConfusableGroup, CONFUSABLE_GROUPS};
pub use conjugation::{
    build_conjugation_drill, build_conjugation_drill_adaptive, build_keigo_drill,
    build_transitivity_drill, conjugate, ConjugationForm, ConjugationPrompt, ConjugationResult,
    KeigoEntry, KeigoPrompt, KeigoRegister, Lexeme, TransitivityPair, TransitivityPrompt,
    WordClass, KEIGO_BANK, LEXEME_BANK, TRANSITIVITY_PAIRS,
};
pub use counters::{
    build_counter_drill, build_counter_drill_adaptive, CounterEntry, CounterKind, CounterPrompt,
    COUNTER_ENTRIES,
};
pub use idioms::{
    build_idiom_drill_adaptive, IdiomEntry, IdiomKind, IdiomPrompt, IDIOM_BANK,
};
pub use model::{
    ContextualSentence, CurriculumManifest, CurriculumStage, ItemId, ItemKind, JlptLevel,
    LevelPack, ManifestEntry, QuantizedCubic, SentenceToken, SkillTrack, StrokeData, StudyItem,
};
pub use nuances::{
    build_nuance_drill_adaptive, NuanceEntry, NuanceKind, NuancePrompt, NUANCE_BANK,
};
pub use onomatopoeia::{
    build_mimetic_drill_adaptive, MimeticEntry, MimeticKind, MimeticPrompt, MIMETIC_BANK,
};
pub use pack::{
    decode_manifest, decode_pack, encode_manifest, encode_pack, CurriculumCache, PackError,
};
pub use particles::{
    build_particle_drill_adaptive, ParticleEntry, ParticleKind, ParticlePrompt, PARTICLE_BANK,
};
pub use planner::{upcoming_jlpt_dates, CertificationPlan};
pub use radicals::{
    format_radical_summary, radical_by_glyph, radical_by_number, radical_matches_query,
    RadicalInfo, CORE_RADICALS,
};
pub use reading::{
    build_reading_drill, tokenize_passage, GlossToken, ReadingPassage, ReadingPrompt,
    READING_PASSAGES,
};
pub use reminders::{
    build_native_reminder_payload, NativeReminderMessage, NativeReminderPayload,
    NativeReminderSlot, ReminderSettings, ReminderSlot, ALL_WEEKDAYS_MASK, CHEERING_MESSAGES,
    MAX_REMINDER_SLOTS,
};
pub use romaji::{
    clean_kana_reading, format_kana_breakdown, hiragana_to_katakana, kana_breakdown_for,
    kana_to_romaji, katakana_to_hiragana, normalize_reading, reading_matches, reading_matches_any,
    romaji_to_hiragana,
};
pub use sentence_order::{build_sentence_order_puzzle, SentenceOrderPuzzle};
pub use session::{
    build_peer_distractors, match_prompt_cues, meaning_to_reading_cue,
    sanitize_meaning_to_reading_cue, supports_meaning_to_reading, writing_prompt_cues,
    DailySessionPlan, PromptCues, RecallAngle, SessionCard, SessionCardKind, TodayQuota,
};
pub use srs::{
    item_readiness, summarize_all_levels, summarize_level, summarize_stage, CardKey, CardProgress,
    FsrsMemory, LevelSummary, ProgressSnapshot, ReviewLogEntry, ReviewRating, SrsEngine,
    StageSummary, WritingScaffold, GATE_THRESHOLD, RETAINED_STABILITY_DAYS,
};
pub use storage::{load_web_snapshot_or_rescue, InMemoryUserStore, StorageError, UserStore};
pub use stroke::{
    evaluate_stroke, resample_stroke, resample_user_polyline, ResampledStroke, StrokeErrorKind,
    StrokeEvaluation, StrokeShapeClass,
};
pub use update::{
    is_allowed_release_url, is_newer_version, parse_github_release_status, AppPreferences,
    ReleasePlatform, UpdateInfo, GITHUB_LATEST_RELEASE_API, GITHUB_RELEASES_PAGE_URL,
};
pub use word_widget::{
    active_unlocked_level, build_word_of_day_pool, pick_word_for_time, rotation_slot_4h,
    WidgetPoolPayload, WordOfDayEntry, WIDGET_POOL_SCHEMA_VERSION, WIDGET_ROTATION_HOURS,
};
