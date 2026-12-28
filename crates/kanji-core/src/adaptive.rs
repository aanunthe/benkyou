use crate::confusables::confusable_peers;
use crate::model::{CurriculumManifest, CurriculumStage, ItemId, ManifestEntry, SkillTrack};
use crate::session::{DailySessionPlan, RecallAngle, SessionCard, SessionCardKind, TodayQuota};
use crate::srs::{CardKey, CardProgress, ProgressSnapshot, ReviewRating};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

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

    /// Infers the learner's fluency band for a curriculum stage from response speed and accuracy.
    pub fn stage_fluency(&self, stage: CurriculumStage) -> FluencyTier {
        let w = self.section_stats(stage, SkillTrack::Writing);
        let r = self.section_stats(stage, SkillTrack::ContextReading);
        let g = self.section_stats(stage, SkillTrack::Grammar);

        let total_samples = w.map_or(0, |s| s.samples)
            + r.map_or(0, |s| s.samples)
            + g.map_or(0, |s| s.samples);
        if total_samples == 0 {
            return FluencyTier::Steady;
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

        if total_samples >= 4 && avg_acc >= 0.90 && max_fast_streak >= 4 && fast_all {
            FluencyTier::Accelerated
        } else if total_samples >= 3 && avg_acc >= 0.82 && prof_speed {
            FluencyTier::Proficient
        } else if total_samples >= 2 && (avg_acc < 0.72 || max_struggle_streak >= 2 || any_slow) {
            FluencyTier::Novice
        } else {
            FluencyTier::Steady
        }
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

fn active_unlocked_stage(
    manifest: &CurriculumManifest,
    snapshot: &ProgressSnapshot,
) -> CurriculumStage {
    for stage in CurriculumStage::ALL {
        if !snapshot.is_stage_unlocked(manifest, stage) {
            break;
        }
        if snapshot.stage_readiness(manifest, stage) < crate::srs::GATE_THRESHOLD {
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
            if (card.reps >= 1 && card.stability() >= 1.5)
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
            } else {
                match card.reps % 3 {
                    1 => RecallAngle::ReadingToCharacter,
                    2 => RecallAngle::MeaningToReading,
                    _ => RecallAngle::Standard,
                }
            }
        }
    }
}

/// Builds the silent background session queue:
/// 1) Due FSRS reviews across unlocked stages (weakest/oldest first).
/// 2) Extra reinforcement drills drawn from lowest-stability learned items ("practice over practice").
/// 3) New unlearned items strictly from the earliest unlocked incomplete stage (always starting at N5,
///    never skipping).
pub fn build_adaptive_session(
    manifest: &CurriculumManifest,
    snapshot: &ProgressSnapshot,
    profile: &AdaptiveProfile,
    now: DateTime<Utc>,
    max_cards: usize,
) -> DailySessionPlan {
    let limit = max_cards.max(8);
    let active_stage = active_unlocked_stage(manifest, snapshot);
    let new_target = profile.new_items_budget(active_stage);
    let reinforce_target = profile.reinforcement_budget(active_stage);

    let mut due_keys: Vec<(u32, DateTime<Utc>, CardKey, CurriculumStage)> = Vec::new();
    let mut weak_candidates: Vec<(f32, u32, CardKey, CurriculumStage)> = Vec::new();
    let mut seen: HashSet<CardKey> = HashSet::new();

    for entry in &manifest.entries {
        if !snapshot.is_stage_unlocked(manifest, entry.stage) {
            continue;
        }
        let primary = entry.primary_track();
        let mut tracks = vec![primary];
        if entry.has_writing_track() {
            tracks.push(SkillTrack::Writing);
        }
        for track in tracks {
            if let Some(card) = snapshot.card(entry.id, track) {
                if card.is_due(now) {
                    // Prioritize cards with higher lapses first, then oldest due date.
                    due_keys.push((u32::MAX - card.lapses, card.due_at, card.key, entry.stage));
                } else {
                    weak_candidates.push((
                        card.stability(),
                        u32::MAX - card.lapses,
                        card.key,
                        entry.stage,
                    ));
                }
            }
        }
    }

    due_keys.sort_by_key(|(inv_lapses, due, key, _)| (*inv_lapses, *due, *key));
    weak_candidates.sort_by(|a, b| {
        a.0.partial_cmp(&b.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.1.cmp(&b.1))
            .then_with(|| a.2.cmp(&b.2))
    });

    let total_due_reviews = due_keys.len();
    let mut cards: Vec<SessionCard> = Vec::new();

    // Reserve room for new items when available so learners always make forward progress.
    let review_cap = limit.saturating_sub(new_target.min(limit / 2));
    for (_, _, key, stage) in due_keys.into_iter().take(review_cap) {
        if seen.insert(key) {
            let angle = manifest
                .entry_by_id(key.item_id)
                .zip(snapshot.card(key.item_id, key.track))
                .map(|(e, c)| pick_recall_angle(e, c, profile))
                .unwrap_or(RecallAngle::Standard);
            cards.push(SessionCard {
                item_id: key.item_id,
                stage,
                kind: SessionCardKind::Review(key.track),
                angle,
            });
        }
    }
    let queued_reviews = cards.len();

    // Add reinforcement drills prioritizing queued confusable twins first,
    // then weakest/low-stability learned items.
    let mut reinforced = 0usize;
    let mut confusable_candidates: Vec<(f32, u32, CardKey, CurriculumStage)> = Vec::new();
    let mut regular_candidates: Vec<(f32, u32, CardKey, CurriculumStage)> = Vec::new();
    for cand in weak_candidates {
        if profile.confusable_queue.contains(&cand.2.item_id) {
            confusable_candidates.push(cand);
        } else {
            regular_candidates.push(cand);
        }
    }
    for (_, _, key, stage) in confusable_candidates {
        if reinforced >= reinforce_target || cards.len() >= review_cap + reinforce_target {
            break;
        }
        if cards.len() >= limit {
            break;
        }
        if seen.insert(key) {
            let angle = if key.track == SkillTrack::ContextReading {
                RecallAngle::ReadingToCharacter
            } else {
                manifest
                    .entry_by_id(key.item_id)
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
            reinforced += 1;
        }
    }
    for (_, _, key, stage) in regular_candidates {
        if reinforced >= reinforce_target || cards.len() >= review_cap + reinforce_target {
            break;
        }
        if cards.len() >= limit {
            break;
        }
        if seen.insert(key) {
            let angle = manifest
                .entry_by_id(key.item_id)
                .zip(snapshot.card(key.item_id, key.track))
                .map(|(e, c)| pick_recall_angle(e, c, profile))
                .unwrap_or(RecallAngle::Standard);
            cards.push(SessionCard {
                item_id: key.item_id,
                stage,
                kind: SessionCardKind::Review(key.track),
                angle,
            });
            reinforced += 1;
        }
    }

    // Append new unlearned items strictly in curriculum order starting from N5.
    let mut queued_new_items = 0usize;
    for stage in CurriculumStage::ALL {
        if !snapshot.is_stage_unlocked(manifest, stage) {
            break;
        }
        for entry in manifest.entries_in_stage(stage) {
            if queued_new_items >= new_target || cards.len() >= limit {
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
/// Draws due cards first, then weakest learned items across unlocked stages, and tops up
/// with new unlearned items from the active unlocked stage so a drill is never empty.
pub fn build_intensive_drill(
    manifest: &CurriculumManifest,
    snapshot: &ProgressSnapshot,
    profile: &AdaptiveProfile,
    now: DateTime<Utc>,
    max_cards: usize,
) -> DailySessionPlan {
    let limit = max_cards.max(6);
    let active_stage = active_unlocked_stage(manifest, snapshot);

    let mut due_keys: Vec<(u32, DateTime<Utc>, CardKey, CurriculumStage)> = Vec::new();
    let mut weak_keys: Vec<(f32, u32, CardKey, CurriculumStage)> = Vec::new();
    let mut seen: HashSet<CardKey> = HashSet::new();

    for entry in &manifest.entries {
        if !snapshot.is_stage_unlocked(manifest, entry.stage) {
            continue;
        }
        let primary = entry.primary_track();
        let mut tracks = Vec::with_capacity(2);
        if entry.has_writing_track() {
            tracks.push(SkillTrack::Writing);
        }
        tracks.push(primary);
        for track in tracks {
            if let Some(card) = snapshot.card(entry.id, track) {
                if card.is_due(now) {
                    due_keys.push((u32::MAX - card.lapses, card.due_at, card.key, entry.stage));
                } else {
                    weak_keys.push((
                        card.stability(),
                        u32::MAX - card.lapses,
                        card.key,
                        entry.stage,
                    ));
                }
            }
        }
    }

    due_keys.sort_by_key(|(inv_lapses, due, key, _)| (*inv_lapses, *due, *key));
    weak_keys.sort_by(|a, b| {
        a.0.partial_cmp(&b.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.1.cmp(&b.1))
            .then_with(|| a.2.cmp(&b.2))
    });

    let total_due_reviews = due_keys.len();
    let mut cards: Vec<SessionCard> = Vec::new();

    for (_, _, key, stage) in due_keys {
        if cards.len() >= limit {
            break;
        }
        if seen.insert(key) {
            let angle = manifest
                .entry_by_id(key.item_id)
                .zip(snapshot.card(key.item_id, key.track))
                .map(|(e, c)| pick_recall_angle(e, c, profile))
                .unwrap_or(RecallAngle::Standard);
            cards.push(SessionCard {
                item_id: key.item_id,
                stage,
                kind: SessionCardKind::Review(key.track),
                angle,
            });
        }
    }
    let queued_reviews = cards.len();

    let mut confusable_weak: Vec<(f32, u32, CardKey, CurriculumStage)> = Vec::new();
    let mut regular_weak: Vec<(f32, u32, CardKey, CurriculumStage)> = Vec::new();
    for cand in weak_keys {
        if profile.confusable_queue.contains(&cand.2.item_id) {
            confusable_weak.push(cand);
        } else {
            regular_weak.push(cand);
        }
    }
    for (_, _, key, stage) in confusable_weak {
        if cards.len() >= limit {
            break;
        }
        if seen.insert(key) {
            let angle = if key.track == SkillTrack::ContextReading {
                RecallAngle::ReadingToCharacter
            } else {
                manifest
                    .entry_by_id(key.item_id)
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
        }
    }
    for (_, _, key, stage) in regular_weak {
        if cards.len() >= limit {
            break;
        }
        if seen.insert(key) {
            let angle = manifest
                .entry_by_id(key.item_id)
                .zip(snapshot.card(key.item_id, key.track))
                .map(|(e, c)| pick_recall_angle(e, c, profile))
                .unwrap_or(RecallAngle::Standard);
            cards.push(SessionCard {
                item_id: key.item_id,
                stage,
                kind: SessionCardKind::Review(key.track),
                angle,
            });
        }
    }

    let mut queued_new_items = 0usize;
    if cards.len() < limit {
        for stage in CurriculumStage::ALL {
            if !snapshot.is_stage_unlocked(manifest, stage) {
                break;
            }
            for entry in manifest.entries_in_stage(stage) {
                if cards.len() >= limit {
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
            if cards.len() >= limit {
                break;
            }
        }
    }

    DailySessionPlan {
        quota: TodayQuota {
            total_due_reviews,
            queued_reviews,
            new_items_target: profile.new_items_budget(active_stage),
            queued_new_items,
        },
        cards,
    }
}

/// Tough weak-spot gauntlet: targets highest-lapse / lowest-stability learned items first
/// and forces harder active-recall angles (reverse recall, peer discrimination, typed grammar).
pub fn build_weak_spot_gauntlet(
    manifest: &CurriculumManifest,
    snapshot: &ProgressSnapshot,
    profile: &AdaptiveProfile,
    max_cards: usize,
) -> DailySessionPlan {
    let limit = max_cards.max(6);
    let active_stage = active_unlocked_stage(manifest, snapshot);
    let mut ranked: Vec<(u32, f32, CardKey, CurriculumStage)> = Vec::new();

    for entry in &manifest.entries {
        if !snapshot.is_stage_unlocked(manifest, entry.stage) {
            continue;
        }
        let primary = entry.primary_track();
        let mut tracks = vec![primary];
        if entry.has_writing_track() {
            tracks.push(SkillTrack::Writing);
        }
        for track in tracks {
            if let Some(card) = snapshot.card(entry.id, track) {
                ranked.push((u32::MAX - card.lapses, card.stability(), card.key, entry.stage));
            }
        }
    }

    ranked.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
            .then_with(|| a.2.cmp(&b.2))
    });

    let mut cards = Vec::new();
    for (idx, (_, _, key, stage)) in ranked.into_iter().take(limit).enumerate() {
        let angle = match key.track {
            SkillTrack::Writing => RecallAngle::Standard,
            SkillTrack::Grammar => RecallAngle::GrammarProduction,
            SkillTrack::ContextReading => {
                if let Some(entry) = manifest.entry_by_id(key.item_id) {
                    if !entry.primary_meaning.is_empty() && !entry.primary_reading.is_empty() {
                        if idx % 2 == 0 {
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
