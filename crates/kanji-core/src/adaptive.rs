use crate::confusables::confusable_peers;
use crate::model::{CurriculumManifest, CurriculumStage, ItemId, ItemKind, ManifestEntry, SkillTrack};
use crate::planner::CertificationPlan;
use crate::session::{
    supports_meaning_to_reading, DailySessionPlan, RecallAngle, SessionCard, SessionCardKind,
    TodayQuota,
};
use crate::srs::{CardKey, CardProgress, ProgressSnapshot, ReviewRating, GATE_THRESHOLD};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

/// Silent, locally inferred fluency band per curriculum stage.
/// Never exposed directly to the learner as a configuration prompt or skip option.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FluencyTier {
    Novice,
    Steady,
    Proficient,
    Accelerated,
}

/// Rolling response-time and accuracy metrics for one `(stage, skill_track)` section.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SectionTimingStats {
    pub samples: u32,
    /// Exponential moving average of response duration in milliseconds.
    /// For `Writing`, normalized per stroke (`duration_ms / stroke_count.max(1)`).
    pub ema_duration_ms: f32,
    /// Exponential moving average of clean first-try accuracy in `[0.0, 1.0]`.
    pub ema_accuracy: f32,
    pub fast_clean_streak: u32,
    pub struggle_streak: u32,
    pub total_time_ms: u64,
}

/// Persisted background timing profile updated strictly on-device after every drill.
/// Map keys are `format!("{}:{}", stage.code(), track.code())` for portable JSON serialization.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AdaptiveProfile {
    pub sections: BTreeMap<String, SectionTimingStats>,
    pub total_practice_ms: u64,
    /// Recently missed items' unlocked & learned confusable twins queued for discrimination drills.
    #[serde(default)]
    pub confusable_queue: Vec<ItemId>,
    /// Per-conjugation-form (and transitivity/keigo mode) miss counters capped in `[0, 10]`.
    #[serde(default)]
    pub conjugation_weakness: BTreeMap<String, u32>,
    /// Silent reading-comprehension speed EMA in milliseconds per Japanese character.
    #[serde(default)]
    pub reading_ema_ms_per_char: f32,
    #[serde(default)]
    pub reading_samples: u32,
    #[serde(default)]
    pub reading_total_chars: u64,
}

impl AdaptiveProfile {
    const EMA_ALPHA: f32 = 0.25;
    const MAX_CONFUSABLE_QUEUE: usize = 24;

    /// Schedules any unlocked, already-learned lookalike twins of `missed_item_id`.
    pub fn queue_confusable_twins(
        &mut self,
        manifest: &CurriculumManifest,
        snapshot: &ProgressSnapshot,
        missed_item_id: ItemId,
    ) {
        let Some(entry) = manifest.entry_by_id(missed_item_id) else {
            return;
        };
        for peer_lit in confusable_peers(&entry.literal) {
            if let Some(peer) = manifest.entries.iter().find(|e| {
                e.id != entry.id && e.kind == entry.kind && e.literal == peer_lit
            }) {
                if snapshot.is_stage_unlocked(manifest, peer.stage)
                    && snapshot.is_item_learned(peer)
                    && !self.confusable_queue.contains(&peer.id)
                {
                    if self.confusable_queue.len() >= Self::MAX_CONFUSABLE_QUEUE {
                        self.confusable_queue.remove(0);
                    }
                    self.confusable_queue.push(peer.id);
                }
            }
        }
    }

    /// Removes `item_id` from the lookalike reinforcement queue once answered cleanly.
    pub fn clear_confusable_item(&mut self, item_id: ItemId) {
        self.confusable_queue.retain(|&id| id != item_id);
    }

    /// Updates per-form weakness memory after a conjugation, transitivity, or keigo attempt.
    /// Misses increment up to `10`; clean answers decay by `1` and prune at `0`.
    pub fn record_conjugation_form_outcome(&mut self, form_code: &str, correct: bool) {
        if form_code.is_empty() {
            return;
        }
        if !correct {
            let v = self
                .conjugation_weakness
                .entry(form_code.to_string())
                .or_insert(0);
            *v = (*v).saturating_add(1).min(10);
        } else if let Some(v) = self.conjugation_weakness.get_mut(form_code) {
            if *v <= 1 {
                self.conjugation_weakness.remove(form_code);
            } else {
                *v -= 1;
            }
        }
    }

    /// Records a reading comprehension attempt's speed (`ms/char`) and accuracy silently.
    /// Feeds a 16-char-normalized duration into `ContextReading` so long passages stay
    /// calibrated against short-card thresholds.
    pub fn record_reading_attempt(
        &mut self,
        stage: CurriculumStage,
        duration_ms: u32,
        char_count: usize,
        correct: bool,
    ) {
        let clamped_ms = duration_ms.clamp(500, 300_000);
        let chars = char_count.max(1);
        let ms_per_char = clamped_ms as f32 / chars as f32;
        if self.reading_samples == 0 {
            self.reading_ema_ms_per_char = ms_per_char;
        } else {
            let a = Self::EMA_ALPHA;
            self.reading_ema_ms_per_char =
                (1.0 - a) * self.reading_ema_ms_per_char + a * ms_per_char;
        }
        self.reading_samples = self.reading_samples.saturating_add(1);
        self.reading_total_chars = self.reading_total_chars.saturating_add(chars as u64);

        let equiv_ms = (ms_per_char * 16.0).round().clamp(400.0, 120_000.0) as u32;
        let rating = if correct {
            ReviewRating::Good
        } else {
            ReviewRating::Again
        };
        self.record_attempt(
            stage,
            SkillTrack::ContextReading,
            equiv_ms,
            1,
            u32::from(!correct),
            rating,
        );
    }

    fn key(stage: CurriculumStage, track: SkillTrack) -> String {
        format!("{}:{}", stage.code(), track.code())
    }

    fn normalized_ms(track: SkillTrack, duration_ms: u32, stroke_count: u8) -> f32 {
        let clamped = duration_ms.clamp(400, 120_000) as f32;
        match track {
            SkillTrack::Writing => clamped / (stroke_count.max(1) as f32),
            SkillTrack::ContextReading | SkillTrack::Grammar => clamped,
        }
    }

    /// Per-JLPT-tier timing multiplier so complex higher-level kanji and grammar
    /// get realistic cognitive headroom relative to N5 kana drills.
    pub fn stage_time_multiplier(stage: CurriculumStage) -> f32 {
        match stage {
            CurriculumStage::N5Hiragana | CurriculumStage::N5Katakana => 1.00,
            CurriculumStage::N5Kanji => 1.05,
            CurriculumStage::N4Kanji => 1.12,
            CurriculumStage::N3Kanji => 1.20,
            CurriculumStage::N2Kanji => 1.30,
            CurriculumStage::N1Kanji => 1.40,
        }
    }

    fn is_fast_threshold(stage: CurriculumStage, track: SkillTrack, norm_ms: f32) -> bool {
        let base = match track {
            SkillTrack::Writing => 2200.0,
            SkillTrack::ContextReading => 3200.0,
            SkillTrack::Grammar => 3500.0,
        };
        norm_ms <= base * Self::stage_time_multiplier(stage)
    }

    fn is_upgrade_fast_threshold(stage: CurriculumStage, track: SkillTrack, norm_ms: f32) -> bool {
        let base = match track {
            SkillTrack::Writing => 1800.0,
            SkillTrack::ContextReading => 2600.0,
            SkillTrack::Grammar => 2800.0,
        };
        norm_ms <= base * Self::stage_time_multiplier(stage)
    }

    fn is_slow_threshold(stage: CurriculumStage, track: SkillTrack, norm_ms: f32) -> bool {
        let base = match track {
            SkillTrack::Writing => 5200.0,
            SkillTrack::ContextReading => 8500.0,
            SkillTrack::Grammar => 9500.0,
        };
        norm_ms >= base * Self::stage_time_multiplier(stage)
    }

    /// Records a single completed attempt's timing and accuracy locally.
    pub fn record_attempt(
        &mut self,
        stage: CurriculumStage,
        track: SkillTrack,
        duration_ms: u32,
        stroke_count: u8,
        mistakes: u32,
        rating: ReviewRating,
    ) {
        let clamped = duration_ms.clamp(400, 120_000);
        let norm_ms = Self::normalized_ms(track, clamped, stroke_count);
        let clean = mistakes == 0 && !matches!(rating, ReviewRating::Again);
        let acc_sample = if clean { 1.0_f32 } else { 0.0_f32 };

        let entry = self.sections.entry(Self::key(stage, track)).or_default();
        if entry.samples == 0 {
            entry.ema_duration_ms = norm_ms;
            entry.ema_accuracy = acc_sample;
        } else {
            let a = Self::EMA_ALPHA;
            entry.ema_duration_ms = (1.0 - a) * entry.ema_duration_ms + a * norm_ms;
            entry.ema_accuracy = (1.0 - a) * entry.ema_accuracy + a * acc_sample;
        }
        entry.samples = entry.samples.saturating_add(1);
        entry.total_time_ms = entry.total_time_ms.saturating_add(clamped as u64);

        if clean && Self::is_fast_threshold(stage, track, norm_ms) {
            entry.fast_clean_streak = entry.fast_clean_streak.saturating_add(1);
            entry.struggle_streak = 0;
        } else if !clean || matches!(rating, ReviewRating::Again | ReviewRating::Hard) {
            entry.struggle_streak = entry.struggle_streak.saturating_add(1);
            entry.fast_clean_streak = 0;
        } else {
            entry.fast_clean_streak = 0;
            entry.struggle_streak = 0;
        }

        self.total_practice_ms = self.total_practice_ms.saturating_add(clamped as u64);
    }

    pub fn section_stats(
        &self,
        stage: CurriculumStage,
        track: SkillTrack,
    ) -> Option<&SectionTimingStats> {
        self.sections.get(&Self::key(stage, track))
    }

    /// Returns the stored weakness counter (`0..=10`) for a conjugation, counter,
    /// transitivity, or keigo mode key.
    pub fn mode_weakness(&self, key: &str) -> u32 {
        self.conjugation_weakness.get(key).copied().unwrap_or(0)
    }

    /// Silent reading-comprehension fluency band calibrated by `stage_time_multiplier`.
    /// Returns `None` until at least one reading passage has been completed.
    pub fn reading_speed_tier(&self, stage: CurriculumStage) -> Option<FluencyTier> {
        if self.reading_samples == 0 || !self.reading_ema_ms_per_char.is_finite() {
            return None;
        }
        let mult = Self::stage_time_multiplier(stage);
        let pace = self.reading_ema_ms_per_char;
        Some(if pace <= 200.0 * mult {
            FluencyTier::Accelerated
        } else if pace <= 320.0 * mult {
            FluencyTier::Proficient
        } else if pace <= 500.0 * mult {
            FluencyTier::Steady
        } else {
            FluencyTier::Novice
        })
    }

    /// Continuous weakness score in `[0.0, 2.0]` combining accuracy deficit,
    /// tier-calibrated response slowness, and active struggle-streak pressure.
    /// Returns `0.5` neutral default when no attempts exist yet for `(stage, track)`.
    pub fn section_weakness_score(&self, stage: CurriculumStage, track: SkillTrack) -> f32 {
        let Some(stats) = self.section_stats(stage, track) else {
            return 0.5;
        };
        if stats.samples == 0 {
            return 0.5;
        }
        let acc_deficit = (1.0 - stats.ema_accuracy).clamp(0.0, 1.0);
        let mult = Self::stage_time_multiplier(stage);
        let (fast_ms, slow_ms) = match track {
            SkillTrack::Writing => (2200.0 * mult, 5200.0 * mult),
            SkillTrack::ContextReading => (3200.0 * mult, 8500.0 * mult),
            SkillTrack::Grammar => (3500.0 * mult, 9500.0 * mult),
        };
        let time_slowness = ((stats.ema_duration_ms - fast_ms) / (slow_ms - fast_ms)).clamp(0.0, 1.0);
        let streak_pressure = (stats.struggle_streak.min(4) as f32) * 0.0875;
        (acc_deficit + 0.65 * time_slowness + streak_pressure).clamp(0.0, 2.0)
    }

    fn direct_stage_fluency(&self, stage: CurriculumStage) -> Option<(u32, bool, FluencyTier)> {
        let w = self.section_stats(stage, SkillTrack::Writing);
        let r = self.section_stats(stage, SkillTrack::ContextReading);
        let g = self.section_stats(stage, SkillTrack::Grammar);

        let total_samples = w.map_or(0, |s| s.samples)
            + r.map_or(0, |s| s.samples)
            + g.map_or(0, |s| s.samples);
        if total_samples == 0 {
            return None;
        }

        let weighted_acc_num = w.map_or(0.0, |s| s.ema_accuracy * s.samples as f32)
            + r.map_or(0.0, |s| s.ema_accuracy * s.samples as f32)
            + g.map_or(0.0, |s| s.ema_accuracy * s.samples as f32);
        let avg_acc = weighted_acc_num / (total_samples as f32);
        let max_fast_streak = w
            .map_or(0, |s| s.fast_clean_streak)
            .max(r.map_or(0, |s| s.fast_clean_streak))
            .max(g.map_or(0, |s| s.fast_clean_streak));
        let max_struggle_streak = w
            .map_or(0, |s| s.struggle_streak)
            .max(r.map_or(0, |s| s.struggle_streak))
            .max(g.map_or(0, |s| s.struggle_streak));

        let mult = Self::stage_time_multiplier(stage);
        let fast_all = w.is_none_or(|s| s.ema_duration_ms <= 2200.0 * mult)
            && r.is_none_or(|s| s.ema_duration_ms <= 3200.0 * mult)
            && g.is_none_or(|s| s.ema_duration_ms <= 3500.0 * mult);
        let prof_speed = w.is_none_or(|s| s.ema_duration_ms <= 3400.0 * mult)
            && r.is_none_or(|s| s.ema_duration_ms <= 5000.0 * mult)
            && g.is_none_or(|s| s.ema_duration_ms <= 5500.0 * mult);
        let any_slow = w.is_some_and(|s| {
            Self::is_slow_threshold(stage, SkillTrack::Writing, s.ema_duration_ms)
        }) || r.is_some_and(|s| {
            Self::is_slow_threshold(stage, SkillTrack::ContextReading, s.ema_duration_ms)
        }) || g.is_some_and(|s| {
            Self::is_slow_threshold(stage, SkillTrack::Grammar, s.ema_duration_ms)
        });

        let struggling = avg_acc < 0.82 || max_struggle_streak >= 1 || any_slow;
        let tier = if total_samples >= 4 && avg_acc >= 0.90 && max_fast_streak >= 4 && fast_all {
            FluencyTier::Accelerated
        } else if total_samples >= 3 && avg_acc >= 0.82 && prof_speed {
            FluencyTier::Proficient
        } else if total_samples >= 2 && (avg_acc < 0.72 || max_struggle_streak >= 2 || any_slow) {
            FluencyTier::Novice
        } else {
            FluencyTier::Steady
        };

        Some((total_samples, struggling, tier))
    }

    /// Infers the learner's fluency band for a curriculum stage from response speed and accuracy.
    /// Carries `Proficient` pacing onto newly unlocked stages (`< 3` samples, no misses/slowness)
    /// from prerequisite performance without ever skipping a stage.
    pub fn stage_fluency(&self, stage: CurriculumStage) -> FluencyTier {
        if let Some((samples, struggling, tier)) = self.direct_stage_fluency(stage) {
            if samples >= 3 || struggling {
                return tier;
            }
        }

        let mut cur = stage;
        while let Some(prev) = cur.prerequisite() {
            if let Some((prev_samples, _, prev_tier)) = self.direct_stage_fluency(prev) {
                if prev_samples >= 3 {
                    return if matches!(prev_tier, FluencyTier::Proficient | FluencyTier::Accelerated) {
                        FluencyTier::Proficient
                    } else {
                        FluencyTier::Steady
                    };
                }
            }
            cur = prev;
        }
        FluencyTier::Steady
    }

    pub fn new_items_budget(&self, stage: CurriculumStage) -> usize {
        match self.stage_fluency(stage) {
            FluencyTier::Novice => 4,
            FluencyTier::Steady => 8,
            FluencyTier::Proficient => 14,
            FluencyTier::Accelerated => 24,
        }
    }

    pub fn reinforcement_budget(&self, stage: CurriculumStage) -> usize {
        match self.stage_fluency(stage) {
            FluencyTier::Novice => 8,
            FluencyTier::Steady => 5,
            FluencyTier::Proficient => 3,
            FluencyTier::Accelerated => 2,
        }
    }

    /// Silently upgrades a clean, rapid `Good` rating to `Easy` for learners demonstrating
    /// strong mastery — accelerating progression through N5/N4 without ever skipping a stage.
    pub fn effective_rating(
        &self,
        stage: CurriculumStage,
        track: SkillTrack,
        duration_ms: u32,
        stroke_count: u8,
        mistakes: u32,
        chosen: ReviewRating,
    ) -> ReviewRating {
        if chosen != ReviewRating::Good || mistakes > 0 {
            return chosen;
        }
        let tier = self.stage_fluency(stage);
        if !matches!(tier, FluencyTier::Proficient | FluencyTier::Accelerated) {
            return chosen;
        }
        let norm_ms = Self::normalized_ms(track, duration_ms, stroke_count);
        if Self::is_upgrade_fast_threshold(stage, track, norm_ms) {
            ReviewRating::Easy
        } else {
            chosen
        }
    }
}

fn active_stage_from_state(readiness: &[f32; 7], unlocked: &[bool; 7]) -> CurriculumStage {
    for stage in CurriculumStage::ALL {
        let idx = stage.order();
        if !unlocked[idx] {
            break;
        }
        if readiness[idx] < crate::srs::GATE_THRESHOLD {
            return stage;
        }
    }
    CurriculumStage::N1Kanji
}

/// Silently selects the active-recall angle for a review card based on repetition count
/// and inferred stage fluency so learners prove mastery from multiple angles.
pub fn pick_recall_angle(
    entry: &ManifestEntry,
    card: &CardProgress,
    profile: &AdaptiveProfile,
) -> RecallAngle {
    match card.key.track {
        SkillTrack::Writing => RecallAngle::Standard,
        SkillTrack::Grammar => {
            let tier = profile.stage_fluency(entry.stage);
            if (card.reps >= 3 && card.reps.is_multiple_of(3))
                || (card.reps >= 2
                    && matches!(tier, FluencyTier::Accelerated)
                    && card.reps.is_multiple_of(2))
            {
                RecallAngle::SentenceOrder
            } else if (card.reps >= 1 && card.stability() >= 1.5)
                || matches!(tier, FluencyTier::Proficient | FluencyTier::Accelerated)
            {
                RecallAngle::GrammarProduction
            } else {
                RecallAngle::Standard
            }
        }
        SkillTrack::ContextReading => {
            if card.reps == 0 || entry.primary_meaning.is_empty() || entry.primary_reading.is_empty()
            {
                RecallAngle::Standard
            } else if matches!(entry.kind, ItemKind::Kanji | ItemKind::Vocab)
                && card.reps >= 3
                && card.reps % 4 == 3
                && (card.stability() >= 2.0
                    || matches!(
                        profile.stage_fluency(entry.stage),
                        FluencyTier::Proficient | FluencyTier::Accelerated
                    ))
            {
                RecallAngle::SentenceOrder
            } else {
                match card.reps % 3 {
                    1 => RecallAngle::ReadingToCharacter,
                    2 => {
                        if supports_meaning_to_reading(entry) {
                            RecallAngle::MeaningToReading
                        } else {
                            RecallAngle::ReadingToCharacter
                        }
                    }
                    _ => RecallAngle::Standard,
                }
            }
        }
    }
}

fn weakness_priority(profile: &AdaptiveProfile, stage: CurriculumStage, track: SkillTrack) -> u32 {
    ((2.0 - profile.section_weakness_score(stage, track)).clamp(0.0, 2.0) * 10.0).round() as u32
}

/// Interleaves unlearned items across Kanji/Kana core, Vocab, and Grammar buckets within `stage`
/// so learners never starve Vocab or Grammar behind hundreds of Kanji. Silently weights cycle
/// frequency toward slower/less accurate sections without exposing the plan.
fn pick_interleaved_new_items(
    manifest: &CurriculumManifest,
    snapshot: &ProgressSnapshot,
    profile: &AdaptiveProfile,
    stage: CurriculumStage,
    max_new: usize,
) -> Vec<SessionCard> {
    if max_new == 0 {
        return Vec::new();
    }
    let mut core_q: VecDeque<&ManifestEntry> = VecDeque::new();
    let mut vocab_q: VecDeque<&ManifestEntry> = VecDeque::new();
    let mut grammar_q: VecDeque<&ManifestEntry> = VecDeque::new();

    for entry in manifest.entries_in_stage(stage) {
        if snapshot.is_item_learned(entry) {
            continue;
        }
        match entry.kind {
            ItemKind::Vocab => vocab_q.push_back(entry),
            ItemKind::Grammar => grammar_q.push_back(entry),
            ItemKind::Hiragana | ItemKind::Katakana | ItemKind::KanaDrill | ItemKind::Kanji => {
                core_q.push_back(entry)
            }
        }
    }

    let mut out = Vec::with_capacity(max_new);
    if vocab_q.is_empty() && grammar_q.is_empty() {
        while out.len() < max_new {
            let Some(entry) = core_q.pop_front() else {
                break;
            };
            out.push(SessionCard {
                item_id: entry.id,
                stage,
                kind: SessionCardKind::Learn,
                angle: RecallAngle::Standard,
            });
        }
        return out;
    }

    #[derive(Clone, Copy)]
    enum Bucket {
        Core,
        Vocab,
        Grammar,
    }
    let mut cycle = vec![
        Bucket::Core,
        Bucket::Core,
        Bucket::Vocab,
        Bucket::Grammar,
        Bucket::Core,
        Bucket::Vocab,
    ];
    if profile.section_weakness_score(stage, SkillTrack::Grammar) >= 0.85 {
        cycle.push(Bucket::Grammar);
    }
    if profile.section_weakness_score(stage, SkillTrack::ContextReading) >= 0.85 {
        cycle.push(Bucket::Vocab);
    }
    if profile.section_weakness_score(stage, SkillTrack::Writing) >= 0.85 {
        cycle.push(Bucket::Core);
    }

    let mut slot = 0usize;
    while out.len() < max_new {
        let primary = cycle[slot % cycle.len()];
        slot += 1;
        let next = match primary {
            Bucket::Core => core_q.pop_front(),
            Bucket::Vocab => vocab_q.pop_front(),
            Bucket::Grammar => grammar_q.pop_front(),
        }
        .or_else(|| core_q.pop_front())
        .or_else(|| vocab_q.pop_front())
        .or_else(|| grammar_q.pop_front());
        let Some(entry) = next else {
            break;
        };
        out.push(SessionCard {
            item_id: entry.id,
            stage,
            kind: SessionCardKind::Learn,
            angle: RecallAngle::Standard,
        });
    }

    out
}

type DueKey = (u32, u32, DateTime<Utc>, CardKey, CurriculumStage);
type WeakKey = (u32, f32, u32, CardKey, CurriculumStage);

fn collect_unlocked_cards(
    manifest: &CurriculumManifest,
    snapshot: &ProgressSnapshot,
    profile: &AdaptiveProfile,
    unlocked: &[bool; 7],
    now: DateTime<Utc>,
    writing_first: bool,
) -> (Vec<DueKey>, Vec<WeakKey>, Vec<WeakKey>) {
    let mut due_keys: Vec<DueKey> = Vec::new();
    let mut weak_candidates: Vec<WeakKey> = Vec::new();

    for entry in &manifest.entries {
        if !unlocked[entry.stage.order()] {
            continue;
        }
        let primary = entry.primary_track();
        let mut tracks = Vec::with_capacity(2);
        if writing_first {
            if entry.has_writing_track() {
                tracks.push(SkillTrack::Writing);
            }
            tracks.push(primary);
        } else {
            tracks.push(primary);
            if entry.has_writing_track() {
                tracks.push(SkillTrack::Writing);
            }
        }
        for track in tracks {
            if let Some(card) = snapshot.card(entry.id, track) {
                let w_prio = weakness_priority(profile, entry.stage, track);
                if card.is_due(now) {
                    due_keys.push((u32::MAX - card.lapses, w_prio, card.due_at, card.key, entry.stage));
                } else {
                    weak_candidates.push((
                        w_prio,
                        card.stability(),
                        u32::MAX - card.lapses,
                        card.key,
                        entry.stage,
                    ));
                }
            }
        }
    }

    due_keys.sort_by_key(|(inv_lapses, w_prio, due, key, _)| (*inv_lapses, *w_prio, *due, *key));
    weak_candidates.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
            .then_with(|| a.2.cmp(&b.2))
            .then_with(|| a.3.cmp(&b.3))
    });

    let mut confusable = Vec::new();
    let mut regular = Vec::new();
    for cand in weak_candidates {
        if profile.confusable_queue.contains(&cand.3.item_id) {
            confusable.push(cand);
        } else {
            regular.push(cand);
        }
    }
    (due_keys, confusable, regular)
}

fn push_review_card(
    cards: &mut Vec<SessionCard>,
    seen: &mut HashSet<CardKey>,
    entry_map: &HashMap<ItemId, &ManifestEntry>,
    snapshot: &ProgressSnapshot,
    profile: &AdaptiveProfile,
    (key, stage): (CardKey, CurriculumStage),
    prefer_match: bool,
) -> bool {
    if !seen.insert(key) {
        return false;
    }
    let angle = if prefer_match && key.track == SkillTrack::ContextReading {
        RecallAngle::ReadingToCharacter
    } else {
        entry_map
            .get(&key.item_id)
            .copied()
            .zip(snapshot.card(key.item_id, key.track))
            .map(|(e, c)| pick_recall_angle(e, c, profile))
            .unwrap_or(RecallAngle::Standard)
    };
    cards.push(SessionCard {
        item_id: key.item_id,
        stage,
        kind: SessionCardKind::Review(key.track),
        angle,
    });
    true
}

const PLAN_MAX_NEW_ITEMS: usize = 50;
const PLAN_MAX_SESSION_CARDS: usize = 140;
const PLAN_NOVICE_MAX_NEW_ITEMS: usize = 12;
const PLAN_NOVICE_MAX_SESSION_CARDS: usize = 56;
const PLAN_MAX_REINFORCE: usize = 14;

/// Computes `(new_target, reinforce_target, plan_session_cap)` silently from the
/// user's optional exam goal (`target_level`, `target_date`) while respecting accuracy throttling.
fn compute_plan_budgets(
    manifest: &CurriculumManifest,
    snapshot: &ProgressSnapshot,
    profile: &AdaptiveProfile,
    active_stage: CurriculumStage,
    plan: Option<&CertificationPlan>,
    now: DateTime<Utc>,
) -> (usize, usize, usize) {
    let base_new = profile.new_items_budget(active_stage);
    let base_reinforce = profile.reinforcement_budget(active_stage);
    let Some(plan) = plan else {
        return (base_new, base_reinforce, 0);
    };
    let days_left = (plan.target_date - now.date_naive()).num_days();
    if days_left <= 0 {
        return (base_new, base_reinforce, 0);
    }

    let mut total = [0usize; 7];
    let mut learned = [0usize; 7];
    let mut readiness_sum = [0.0f32; 7];
    for e in &manifest.entries {
        if e.stage.level() <= plan.target_level {
            let idx = e.stage.order();
            total[idx] += 1;
            if snapshot.is_item_learned(e) {
                learned[idx] += 1;
            }
            readiness_sum[idx] += snapshot.entry_readiness(e);
        }
    }

    let mut remaining_new = 0usize;
    let mut remaining_to_gate = 0usize;
    for stage in CurriculumStage::ALL {
        if stage.level() <= plan.target_level {
            let idx = stage.order();
            if total[idx] > 0 {
                let gate_items = ((total[idx] as f32) * GATE_THRESHOLD).ceil() as usize;
                remaining_new += gate_items.saturating_sub(learned[idx]);
                remaining_to_gate += gate_items.saturating_sub(readiness_sum[idx].floor() as usize);
            }
        }
    }

    if remaining_new == 0 && remaining_to_gate == 0 {
        return (base_new, base_reinforce, 0);
    }

    let days = days_left as usize;
    let learn_days = if days > 28 { days - 14 } else { days.max(1) };
    let raw_new = remaining_new.div_ceil(learn_days);
    let raw_work = remaining_to_gate.div_ceil(days.max(1));

    let is_novice = profile.stage_fluency(active_stage) == FluencyTier::Novice;
    let (new_cap, card_cap) = if is_novice {
        (PLAN_NOVICE_MAX_NEW_ITEMS, PLAN_NOVICE_MAX_SESSION_CARDS)
    } else {
        (PLAN_MAX_NEW_ITEMS, PLAN_MAX_SESSION_CARDS)
    };
    let desired_new = if is_novice { raw_new.div_ceil(2) } else { raw_new };
    let new_target = base_new.max(desired_new).min(new_cap);

    let desired_reinforce = if raw_work > base_new {
        (raw_work / 3).min(PLAN_MAX_REINFORCE)
    } else {
        base_reinforce
    };
    let reinforce_target = base_reinforce.max(desired_reinforce).min(PLAN_MAX_REINFORCE);

    let pressure = new_target.max(raw_work.min(new_cap));
    let plan_session_cap = if pressure > base_new {
        (pressure * 4).clamp(40, card_cap)
    } else {
        0
    };

    (new_target, reinforce_target, plan_session_cap)
}

/// Builds the silent background session queue:
/// 1) Due FSRS reviews across unlocked stages (lapses, section weakness, oldest due first).
/// 2) Extra reinforcement drills drawn from weak sections & lowest-stability learned items
///    ("practice over practice").
/// 3) Interleaved new unlearned items strictly from the earliest unlocked incomplete stage
///    (always starting at N5, never skipping).
pub fn build_adaptive_session(
    manifest: &CurriculumManifest,
    snapshot: &ProgressSnapshot,
    profile: &AdaptiveProfile,
    plan: Option<&CertificationPlan>,
    now: DateTime<Utc>,
    max_cards: usize,
) -> DailySessionPlan {
    let (readiness, unlocked) = snapshot.all_stage_readiness_and_unlocks(manifest);
    let active_stage = active_stage_from_state(&readiness, &unlocked);
    let (new_target, reinforce_target, plan_session_cap) =
        compute_plan_budgets(manifest, snapshot, profile, active_stage, plan, now);
    let limit = max_cards.max(plan_session_cap).max(8);
    let entry_map: HashMap<ItemId, &ManifestEntry> =
        manifest.entries.iter().map(|e| (e.id, e)).collect();

    let (due_keys, confusable_candidates, regular_candidates) =
        collect_unlocked_cards(manifest, snapshot, profile, &unlocked, now, false);

    let total_due_reviews = due_keys.len();
    let mut cards: Vec<SessionCard> = Vec::new();
    let mut seen: HashSet<CardKey> = HashSet::new();

    // Reserve room for new items when available so learners always make forward progress.
    let review_cap = limit.saturating_sub(new_target.min(limit / 2));
    for (_, _, _, key, stage) in due_keys.into_iter().take(review_cap) {
        push_review_card(&mut cards, &mut seen, &entry_map, snapshot, profile, (key, stage), false);
    }
    let queued_reviews = cards.len();

    let mut reinforced = 0usize;
    for (cands, prefer_match) in [(confusable_candidates, true), (regular_candidates, false)] {
        for (_, _, _, key, stage) in cands {
            if reinforced >= reinforce_target
                || cards.len() >= review_cap + reinforce_target
                || cards.len() >= limit
            {
                break;
            }
            if push_review_card(
                &mut cards,
                &mut seen,
                &entry_map,
                snapshot,
                profile,
                (key, stage),
                prefer_match,
            ) {
                reinforced += 1;
            }
        }
    }

    // Append interleaved new unlearned items strictly in curriculum order starting from N5.
    let mut queued_new_items = 0usize;
    for stage in CurriculumStage::ALL {
        if !unlocked[stage.order()] {
            break;
        }
        let budget = new_target
            .saturating_sub(queued_new_items)
            .min(limit.saturating_sub(cards.len()));
        if budget == 0 {
            break;
        }
        let picked = pick_interleaved_new_items(manifest, snapshot, profile, stage, budget);
        queued_new_items += picked.len();
        cards.extend(picked);
        if queued_new_items >= new_target || cards.len() >= limit {
            break;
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

/// Endless "practice over practice" intensive drill builder.
/// Draws due cards first, then weak sections / weakest learned items across unlocked stages,
/// and tops up with interleaved new unlearned items from the active unlocked stage.
pub fn build_intensive_drill(
    manifest: &CurriculumManifest,
    snapshot: &ProgressSnapshot,
    profile: &AdaptiveProfile,
    plan: Option<&CertificationPlan>,
    now: DateTime<Utc>,
    max_cards: usize,
) -> DailySessionPlan {
    let (readiness, unlocked) = snapshot.all_stage_readiness_and_unlocks(manifest);
    let active_stage = active_stage_from_state(&readiness, &unlocked);
    let (new_target, _, plan_session_cap) =
        compute_plan_budgets(manifest, snapshot, profile, active_stage, plan, now);
    let limit = max_cards.max((plan_session_cap / 2).min(70)).max(6);
    let entry_map: HashMap<ItemId, &ManifestEntry> =
        manifest.entries.iter().map(|e| (e.id, e)).collect();

    let (due_keys, confusable_weak, regular_weak) =
        collect_unlocked_cards(manifest, snapshot, profile, &unlocked, now, true);

    let total_due_reviews = due_keys.len();
    let mut cards: Vec<SessionCard> = Vec::new();
    let mut seen: HashSet<CardKey> = HashSet::new();

    for (_, _, _, key, stage) in due_keys {
        if cards.len() >= limit {
            break;
        }
        push_review_card(&mut cards, &mut seen, &entry_map, snapshot, profile, (key, stage), false);
    }
    let queued_reviews = cards.len();

    for (cands, prefer_match) in [(confusable_weak, true), (regular_weak, false)] {
        for (_, _, _, key, stage) in cands {
            if cards.len() >= limit {
                break;
            }
            push_review_card(
                &mut cards,
                &mut seen,
                &entry_map,
                snapshot,
                profile,
                (key, stage),
                prefer_match,
            );
        }
    }

    let mut queued_new_items = 0usize;
    if cards.len() < limit {
        for stage in CurriculumStage::ALL {
            if !unlocked[stage.order()] {
                break;
            }
            let budget = limit.saturating_sub(cards.len());
            if budget == 0 {
                break;
            }
            let picked = pick_interleaved_new_items(manifest, snapshot, profile, stage, budget);
            queued_new_items += picked.len();
            cards.extend(picked);
            if cards.len() >= limit {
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

/// Tough weak-spot gauntlet: targets highest-lapse / weakest-section / lowest-stability learned
/// items first and forces harder active-recall angles (reverse recall, peer discrimination, typed grammar).
pub fn build_weak_spot_gauntlet(
    manifest: &CurriculumManifest,
    snapshot: &ProgressSnapshot,
    profile: &AdaptiveProfile,
    max_cards: usize,
) -> DailySessionPlan {
    let limit = max_cards.max(6);
    let (readiness, unlocked) = snapshot.all_stage_readiness_and_unlocks(manifest);
    let active_stage = active_stage_from_state(&readiness, &unlocked);
    let entry_map: HashMap<ItemId, &ManifestEntry> =
        manifest.entries.iter().map(|e| (e.id, e)).collect();
    let mut ranked: Vec<(u32, u32, f32, CardKey, CurriculumStage)> = Vec::new();

    for entry in &manifest.entries {
        if !unlocked[entry.stage.order()] {
            continue;
        }
        let primary = entry.primary_track();
        let mut tracks = vec![primary];
        if entry.has_writing_track() {
            tracks.push(SkillTrack::Writing);
        }
        for track in tracks {
            if let Some(card) = snapshot.card(entry.id, track) {
                let w_prio = weakness_priority(profile, entry.stage, track);
                ranked.push((
                    u32::MAX - card.lapses,
                    w_prio,
                    card.stability(),
                    card.key,
                    entry.stage,
                ));
            }
        }
    }

    ranked.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| a.1.cmp(&b.1))
            .then_with(|| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal))
            .then_with(|| a.3.cmp(&b.3))
    });

    let mut cards = Vec::new();
    for (idx, (_, _, _, key, stage)) in ranked.into_iter().take(limit).enumerate() {
        let angle = match key.track {
            SkillTrack::Writing => RecallAngle::Standard,
            SkillTrack::Grammar => {
                if idx % 3 == 2 {
                    RecallAngle::SentenceOrder
                } else {
                    RecallAngle::GrammarProduction
                }
            }
            SkillTrack::ContextReading => {
                if let Some(entry) = entry_map.get(&key.item_id).copied() {
                    if !entry.primary_meaning.is_empty() && !entry.primary_reading.is_empty() {
                        if idx % 2 == 0 && supports_meaning_to_reading(entry) {
                            RecallAngle::MeaningToReading
                        } else {
                            RecallAngle::ReadingToCharacter
                        }
                    } else {
                        RecallAngle::Standard
                    }
                } else {
                    RecallAngle::Standard
                }
            }
        };
        cards.push(SessionCard {
            item_id: key.item_id,
            stage,
            kind: SessionCardKind::Review(key.track),
            angle,
        });
    }

    let queued_reviews = cards.len();
    DailySessionPlan {
        quota: TodayQuota {
            total_due_reviews: queued_reviews,
            queued_reviews,
            new_items_target: profile.new_items_budget(active_stage),
            queued_new_items: 0,
        },
        cards,
    }
}
