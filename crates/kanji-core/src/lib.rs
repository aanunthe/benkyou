//! Core domain, stroke engine, SRS scheduler, certification planner,
//! Mastery Exam, session builder, backup, and storage for Benkyou.

pub mod adaptive;
pub mod adverbs;
pub mod backup;
pub mod confusables;
pub mod conjugation;
pub mod counters;
pub mod exam;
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
pub use exam::{
    ExamAttemptRecord, ExamGrade, ExamItemResult, MasteryExamItem, MasteryExamSession,
};
pub use idioms::{
    build_idiom_drill_adaptive, IdiomEntry, IdiomKind, IdiomPrompt, IDIOM_BANK,
};
pub use model::{
    ContextualSentence, CurriculumManifest, CurriculumStage, ItemId, ItemKind, JlptLevel,
    LevelPack, ManifestEntry, QuantizedCubic, SentenceToken, SkillTrack, StrokeData, StudyItem,
    ThemeMode,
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
pub use planner::{
    compute_plan_projection, upcoming_jlpt_dates, CertificationPlan, PaceAssessment,
    PlanProjection, StageMilestone,
};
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
    clean_kana_reading, hiragana_to_katakana, kana_to_romaji, katakana_to_hiragana,
    normalize_reading, reading_matches, reading_matches_any, romaji_to_hiragana,
    romaji_to_katakana,
};
pub use sentence_order::{build_sentence_order_puzzle, SentenceOrderPuzzle};
pub use session::{
    build_peer_distractors, build_today_session, match_prompt_cues, meaning_to_reading_cue,
    sanitize_meaning_to_reading_cue, supports_meaning_to_reading, writing_prompt_cues,
    DailySessionPlan, PromptCues, RecallAngle, SessionCard, SessionCardKind, TodayQuota,
};
pub use srs::{
    item_readiness, summarize_all_levels, summarize_level, summarize_stage, CardKey, CardProgress,
    FsrsMemory, LevelSummary, ProgressSnapshot, ReviewLogEntry, ReviewRating, SrsEngine,
    StageSummary, WritingScaffold, GATE_THRESHOLD, RETAINED_STABILITY_DAYS,
};
pub use storage::{InMemoryUserStore, StorageError, UserStore};
pub use stroke::{
    evaluate_stroke, resample_stroke, resample_user_polyline, ResampledStroke, StrokeErrorKind,
    StrokeEvaluation, StrokeShapeClass,
};
pub use update::{
    is_allowed_release_url, is_newer_version, parse_github_release_json,
    parse_github_release_status, AppPreferences, ReleasePlatform, UpdateInfo,
    GITHUB_LATEST_RELEASE_API, GITHUB_RELEASES_PAGE_URL,
};
pub use word_widget::{
    active_unlocked_level, build_word_of_day_pool, pick_word_for_time, rotation_slot_4h,
    WidgetPoolPayload, WordOfDayEntry, WIDGET_POOL_SCHEMA_VERSION, WIDGET_ROTATION_HOURS,
};
