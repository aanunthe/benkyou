use crate::model::{
    CurriculumManifest, CurriculumStage, ItemId, JlptLevel, ManifestEntry, SkillTrack,
};
use chrono::{DateTime, Duration, Utc};
use fsrs::{current_retrievability, MemoryState, DEFAULT_PARAMETERS, FSRS};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Prerequisite readiness required to unlock the next curriculum stage (strictly 80%).
pub const GATE_THRESHOLD: f32 = 0.80;

/// FSRS memory stability (in days) at which an item track is classified as Retained.
pub const RETAINED_STABILITY_DAYS: f32 = 14.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct CardKey {
    pub item_id: ItemId,
    pub track: SkillTrack,
}

impl CardKey {
    pub fn new(item_id: ItemId, track: SkillTrack) -> Self {
        Self { item_id, track }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FsrsMemory {
    pub stability: f32,
    pub difficulty: f32,
}

impl From<MemoryState> for FsrsMemory {
    fn from(ms: MemoryState) -> Self {
        Self {
            stability: ms.stability,
            difficulty: ms.difficulty,
        }
    }
}

impl From<FsrsMemory> for MemoryState {
    fn from(m: FsrsMemory) -> Self {
        MemoryState {
            stability: m.stability,
            difficulty: m.difficulty,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewRating {
    Again = 1,
    Hard = 2,
    Good = 3,
    Easy = 4,
}

impl ReviewRating {
    pub fn label(self) -> &'static str {
        match self {
            ReviewRating::Again => "Again",
            ReviewRating::Hard => "Hard",
            ReviewRating::Good => "Good",
            ReviewRating::Easy => "Easy",
        }
    }

    /// Maps handwriting mistake count onto an FSRS rating deterministically.
    pub fn from_writing_mistakes(mistakes: u32) -> Self {
        match mistakes {
            0 => ReviewRating::Good,
            1..=2 => ReviewRating::Hard,
            _ => ReviewRating::Again,
        }
    }
}

/// Progressive strict handwriting scaffold derived strictly from FSRS progress.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WritingScaffold {
    /// Faint canonical KanjiVG guide rendered behind the grid.
    Trace,
    /// Only the active stroke's start-point indicator is shown.
    StartHint,
    /// Blank quadrant grid — zero visual hints.
    BlankRecall,
}

impl WritingScaffold {
    pub fn label(self) -> &'static str {
        match self {
            WritingScaffold::Trace => "Guided trace",
            WritingScaffold::StartHint => "First try · start hint",
            WritingScaffold::BlankRecall => "No assistance",
        }
    }

    pub fn from_progress(progress: Option<&CardProgress>) -> Self {
        let Some(p) = progress else {
            return WritingScaffold::Trace;
        };
        if p.reps == 0 {
            return WritingScaffold::StartHint;
        }
        let stability = p.fsrs_state.map(|m| m.stability).unwrap_or(0.0);
        if stability < 1.0 {
            WritingScaffold::Trace
        } else if stability < 2.0 {
            WritingScaffold::StartHint
        } else {
            WritingScaffold::BlankRecall
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CardProgress {
    pub key: CardKey,
    pub learned_at: DateTime<Utc>,
    pub fsrs_state: Option<FsrsMemory>,
    pub due_at: DateTime<Utc>,
    pub reps: u32,
    pub lapses: u32,
    pub last_reviewed_at: Option<DateTime<Utc>>,
}

impl CardProgress {
    pub fn newly_learned(key: CardKey, now: DateTime<Utc>) -> Self {
        Self {
            key,
            learned_at: now,
            fsrs_state: None,
            due_at: now,
            reps: 0,
            lapses: 0,
            last_reviewed_at: None,
        }
    }

    pub fn stability(&self) -> f32 {
        self.fsrs_state.map(|m| m.stability).unwrap_or(0.0)
    }

    pub fn is_due(&self, now: DateTime<Utc>) -> bool {
        self.due_at <= now
    }

    pub fn retrievability(&self, now: DateTime<Utc>) -> Option<f32> {
        let state = self.fsrs_state?;
        let last = self.last_reviewed_at.unwrap_or(self.learned_at);
        let elapsed_days = ((now - last).num_seconds().max(0) as f32) / 86_400.0;
        Some(current_retrievability(
            state.into(),
            elapsed_days.max(0.0),
            0.90,
        ))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReviewLogEntry {
    pub key: CardKey,
    pub rating: ReviewRating,
    pub reviewed_at: DateTime<Utc>,
    pub elapsed_days: f32,
    pub scheduled_days: f32,
    pub mistakes: u32,
    #[serde(default)]
    pub duration_ms: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct IntervalPreview {
    pub again_days: f32,
    pub hard_days: f32,
    pub good_days: f32,
    pub easy_days: f32,
}

impl IntervalPreview {
    pub fn for_rating(self, rating: ReviewRating) -> f32 {
        match rating {
            ReviewRating::Again => self.again_days,
            ReviewRating::Hard => self.hard_days,
            ReviewRating::Good => self.good_days,
            ReviewRating::Easy => self.easy_days,
        }
    }
}

pub fn format_interval_days(days: f32) -> String {
    if days < 1.0 {
        let mins = (days * 1440.0).round().max(10.0) as u32;
        if mins < 60 {
            format!("{mins}m")
        } else {
            format!("{}h", (mins as f32 / 60.0).round() as u32)
        }
    } else if days < 30.0 {
        format!("{}d", days.round() as u32)
    } else if days < 365.0 {
        let months = days / 30.0;
        format!("{months:.1}mo")
    } else {
        let years = days / 365.0;
        format!("{years:.1}y")
    }
}

/// FSRS-6 spaced repetition scheduler (21 parameters, pure Rust, zero ML runtime overhead).
pub struct SrsEngine {
    fsrs: FSRS,
    desired_retention: f32,
}

impl Default for SrsEngine {
    fn default() -> Self {
        Self::new(0.90)
    }
}

impl SrsEngine {
    pub fn new(desired_retention: f32) -> Self {
        let desired_retention = desired_retention.clamp(0.75, 0.97);
        let fsrs = FSRS::new(&DEFAULT_PARAMETERS)
            .expect("valid FSRS-6 default parameters");
        Self {
            fsrs,
            desired_retention,
        }
    }

    pub fn desired_retention(&self) -> f32 {
        self.desired_retention
    }

    fn elapsed_days_u32(progress: &CardProgress, now: DateTime<Utc>) -> u32 {
        let Some(last) = progress.last_reviewed_at else {
            return 0;
        };
        ((now - last).num_seconds().max(0) / 86_400) as u32
    }

    pub fn preview_intervals(&self, progress: &CardProgress, now: DateTime<Utc>) -> IntervalPreview {
        let prev = progress.fsrs_state.map(MemoryState::from);
        let elapsed = Self::elapsed_days_u32(progress, now);
        match self.fsrs.next_states(prev, self.desired_retention, elapsed) {
            Ok(states) => IntervalPreview {
                again_days: states.again.interval.max(0.01),
                hard_days: states.hard.interval.max(0.01),
                good_days: states.good.interval.max(1.0),
                easy_days: states.easy.interval.max(1.0),
            },
            Err(_) => IntervalPreview {
                again_days: 0.01,
                hard_days: 0.5,
                good_days: 1.0,
                easy_days: 4.0,
            },
        }
    }

    pub fn review(
        &self,
        progress: &CardProgress,
        rating: ReviewRating,
        mistakes: u32,
        now: DateTime<Utc>,
    ) -> (CardProgress, ReviewLogEntry) {
        self.review_timed(progress, rating, mistakes, 0, now)
    }

    pub fn review_timed(
        &self,
        progress: &CardProgress,
        rating: ReviewRating,
        mistakes: u32,
        duration_ms: u32,
        now: DateTime<Utc>,
    ) -> (CardProgress, ReviewLogEntry) {
        let prev = progress.fsrs_state.map(MemoryState::from);
        let elapsed_u32 = Self::elapsed_days_u32(progress, now);
        let elapsed_f32 = progress
            .last_reviewed_at
            .map(|last| ((now - last).num_seconds().max(0) as f32) / 86_400.0)
            .unwrap_or(0.0);

        let next = self
            .fsrs
            .next_states(prev, self.desired_retention, elapsed_u32)
            .expect("FSRS scheduling must succeed for valid parameters");

        let chosen = match rating {
            ReviewRating::Again => next.again,
            ReviewRating::Hard => next.hard,
            ReviewRating::Good => next.good,
            ReviewRating::Easy => next.easy,
        };

        let interval_days = match rating {
            ReviewRating::Again => 10.0 / 1440.0, // Re-queue in 10 minutes
            _ => chosen.interval.max(1.0),
        };
        let due_at = now + Duration::seconds((interval_days * 86_400.0).round() as i64);

        let updated = CardProgress {
            key: progress.key,
            learned_at: progress.learned_at,
            fsrs_state: Some(chosen.memory.into()),
            due_at,
            reps: progress.reps + 1,
            lapses: progress.lapses + u32::from(rating == ReviewRating::Again),
            last_reviewed_at: Some(now),
        };

        let log = ReviewLogEntry {
            key: progress.key,
            rating,
            reviewed_at: now,
            elapsed_days: elapsed_f32,
            scheduled_days: interval_days,
            mistakes,
            duration_ms,
        };

        (updated, log)
    }
}

/// Computes single-track stability-weighted readiness in `[0.0, 1.0]`.
pub fn track_readiness(progress: Option<&CardProgress>) -> f32 {
    let Some(p) = progress else {
        return 0.0;
    };
    let s = p.stability();
    if s < 1.0 {
        0.15
    } else if s < RETAINED_STABILITY_DAYS {
        0.15 + 0.70 * ((1.0 + s).ln() / 15.0_f32.ln()).clamp(0.0, 1.0)
    } else {
        0.85 + 0.15 * ((s - RETAINED_STABILITY_DAYS) / 16.0).clamp(0.0, 1.0)
    }
}

/// Computes combined item readiness in `[0.0, 1.0]`.
/// Items with a writing track weight Writing 50% and ContextReading 50%.
/// Reading-only `KanaDrill` items weight ContextReading 100%.
pub fn item_readiness(
    has_writing_track: bool,
    writing: Option<&CardProgress>,
    reading: Option<&CardProgress>,
) -> f32 {
    if has_writing_track {
        0.5 * track_readiness(writing) + 0.5 * track_readiness(reading)
    } else {
        track_readiness(reading)
    }
}

/// Snapshot of user progress queried by readiness, gating, planner, and session builder.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProgressSnapshot {
    pub cards: HashMap<CardKey, CardProgress>,
    pub exam_unlocked_stages: HashSet<CurriculumStage>,
}

impl ProgressSnapshot {
    pub fn from_cards(
        cards: impl IntoIterator<Item = CardProgress>,
        exam_unlocked_stages: impl IntoIterator<Item = CurriculumStage>,
    ) -> Self {
        Self {
            cards: cards.into_iter().map(|c| (c.key, c)).collect(),
            exam_unlocked_stages: exam_unlocked_stages.into_iter().collect(),
        }
    }

    pub fn card(&self, item_id: ItemId, track: SkillTrack) -> Option<&CardProgress> {
        self.cards.get(&CardKey::new(item_id, track))
    }

    pub fn is_item_learned(&self, entry: &ManifestEntry) -> bool {
        let has_p = self.card(entry.id, entry.primary_track()).is_some();
        if entry.has_writing_track() {
            has_p && self.card(entry.id, SkillTrack::Writing).is_some()
        } else {
            has_p
        }
    }

    pub fn entry_readiness(&self, entry: &ManifestEntry) -> f32 {
        item_readiness(
            entry.has_writing_track(),
            self.card(entry.id, SkillTrack::Writing),
            self.card(entry.id, entry.primary_track()),
        )
    }

    pub fn stage_readiness(&self, manifest: &CurriculumManifest, stage: CurriculumStage) -> f32 {
        let mut sum = 0.0f32;
        let mut count = 0usize;
        for e in manifest.entries.iter().filter(|e| e.stage == stage) {
            sum += self.entry_readiness(e);
            count += 1;
        }
        if count == 0 {
            0.0
        } else {
            sum / (count as f32)
        }
    }

    /// Computes readiness and strict 80%-gated unlock flags for all 7 curriculum stages
    /// in a single O(N) pass over `manifest.entries` (matching `is_stage_unlocked` identically).
    pub fn all_stage_readiness_and_unlocks(
        &self,
        manifest: &CurriculumManifest,
    ) -> ([f32; 7], [bool; 7]) {
        let mut sums = [0.0f32; 7];
        let mut counts = [0usize; 7];
        for e in &manifest.entries {
            let idx = e.stage.order();
            sums[idx] += self.entry_readiness(e);
            counts[idx] += 1;
        }
        let mut readiness = [0.0f32; 7];
        for i in 0..7 {
            if counts[i] > 0 {
                readiness[i] = sums[i] / (counts[i] as f32);
            }
        }
        let mut unlocked = [false; 7];
        for stage in CurriculumStage::ALL {
            let idx = stage.order();
            unlocked[idx] = if self.exam_unlocked_stages.contains(&stage) {
                true
            } else if let Some(prereq) = stage.prerequisite() {
                self.exam_unlocked_stages.contains(&prereq)
                    || readiness[prereq.order()] >= GATE_THRESHOLD
            } else {
                true
            };
        }
        (readiness, unlocked)
    }

    /// Strict 80% prerequisite gating: a stage unlocks only when its prerequisite stage
    /// reaches >= 80.0% readiness (or when the user cleared the prerequisite's Mastery Exam).
    pub fn is_stage_unlocked(&self, manifest: &CurriculumManifest, stage: CurriculumStage) -> bool {
        if self.exam_unlocked_stages.contains(&stage) {
            return true;
        }
        let Some(prereq) = stage.prerequisite() else {
            return true;
        };
        if self.exam_unlocked_stages.contains(&prereq) {
            return true;
        }
        self.stage_readiness(manifest, prereq) >= GATE_THRESHOLD
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StageSummary {
    pub stage: CurriculumStage,
    pub total_items: usize,
    pub retained_count: usize,
    pub learning_count: usize,
    pub new_count: usize,
    pub due_count: usize,
    /// Stability-weighted readiness in `[0.0, 1.0]`.
    pub readiness: f32,
    pub is_unlocked: bool,
    pub unlocked_via_exam: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LevelSummary {
    pub level: JlptLevel,
    pub total_items: usize,
    pub retained_count: usize,
    pub learning_count: usize,
    pub new_count: usize,
    pub due_count: usize,
    pub readiness: f32,
    pub stages: Vec<StageSummary>,
    pub is_unlocked: bool,
}

pub fn summarize_stage(
    manifest: &CurriculumManifest,
    snapshot: &ProgressSnapshot,
    stage: CurriculumStage,
    now: DateTime<Utc>,
) -> StageSummary {
    let entries = manifest.entries_in_stage(stage);
    let mut retained_count = 0usize;
    let mut learning_count = 0usize;
    let mut new_count = 0usize;
    let mut due_count = 0usize;
    let mut readiness_sum = 0.0f32;

    for e in &entries {
        let r = snapshot.entry_readiness(e);
        readiness_sum += r;
        if !snapshot.is_item_learned(e) {
            new_count += 1;
        } else if r >= 0.85 {
            retained_count += 1;
        } else {
            learning_count += 1;
        }

        if let Some(pc) = snapshot.card(e.id, e.primary_track()) {
            if pc.is_due(now) {
                due_count += 1;
            }
        }
        if e.has_writing_track() {
            if let Some(wc) = snapshot.card(e.id, SkillTrack::Writing) {
                if wc.is_due(now) {
                    due_count += 1;
                }
            }
        }
    }

    let total_items = entries.len();
    let readiness = if total_items == 0 {
        0.0
    } else {
        readiness_sum / (total_items as f32)
    };

    StageSummary {
        stage,
        total_items,
        retained_count,
        learning_count,
        new_count,
        due_count,
        readiness,
        is_unlocked: snapshot.is_stage_unlocked(manifest, stage),
        unlocked_via_exam: snapshot.exam_unlocked_stages.contains(&stage),
    }
}

pub fn summarize_level(
    manifest: &CurriculumManifest,
    snapshot: &ProgressSnapshot,
    level: JlptLevel,
    now: DateTime<Utc>,
) -> LevelSummary {
    let stages: Vec<StageSummary> = level
        .stages()
        .iter()
        .map(|&s| summarize_stage(manifest, snapshot, s, now))
        .collect();

    let total_items: usize = stages.iter().map(|s| s.total_items).sum();
    let retained_count: usize = stages.iter().map(|s| s.retained_count).sum();
    let learning_count: usize = stages.iter().map(|s| s.learning_count).sum();
    let new_count: usize = stages.iter().map(|s| s.new_count).sum();
    let due_count: usize = stages.iter().map(|s| s.due_count).sum();

    let weighted_sum: f32 = stages
        .iter()
        .map(|s| s.readiness * s.total_items as f32)
        .sum();
    let readiness = if total_items == 0 {
        0.0
    } else {
        weighted_sum / total_items as f32
    };

    let is_unlocked = stages.first().map(|s| s.is_unlocked).unwrap_or(false);

    LevelSummary {
        level,
        total_items,
        retained_count,
        learning_count,
        new_count,
        due_count,
        readiness,
        stages,
        is_unlocked,
    }
}

/// Computes summaries for all 5 JLPT levels in a single pass over `manifest.entries`,
/// preserving exact sequential stage-gating and readiness formulas.
pub fn summarize_all_levels(
    manifest: &CurriculumManifest,
    snapshot: &ProgressSnapshot,
    now: DateTime<Utc>,
) -> [LevelSummary; 5] {
    #[derive(Clone, Copy, Default)]
    struct StageAcc {
        total_items: usize,
        retained_count: usize,
        learning_count: usize,
        new_count: usize,
        due_count: usize,
        readiness_sum: f32,
    }

    let mut accs = [StageAcc::default(); 7];
    for e in &manifest.entries {
        let acc = &mut accs[e.stage.order()];
        let r = snapshot.entry_readiness(e);
        acc.total_items += 1;
        acc.readiness_sum += r;
        if !snapshot.is_item_learned(e) {
            acc.new_count += 1;
        } else if r >= 0.85 {
            acc.retained_count += 1;
        } else {
            acc.learning_count += 1;
        }
        if let Some(pc) = snapshot.card(e.id, e.primary_track()) {
            if pc.is_due(now) {
                acc.due_count += 1;
            }
        }
        if e.has_writing_track() {
            if let Some(wc) = snapshot.card(e.id, SkillTrack::Writing) {
                if wc.is_due(now) {
                    acc.due_count += 1;
                }
            }
        }
    }

    let mut stage_readiness = [0.0f32; 7];
    for (i, acc) in accs.iter().enumerate() {
        stage_readiness[i] = if acc.total_items == 0 {
            0.0
        } else {
            acc.readiness_sum / (acc.total_items as f32)
        };
    }

    let mut stage_summaries: Vec<StageSummary> = Vec::with_capacity(7);
    for stage in CurriculumStage::ALL {
        let idx = stage.order();
        let acc = accs[idx];
        let unlocked_via_exam = snapshot.exam_unlocked_stages.contains(&stage);
        let is_unlocked = unlocked_via_exam
            || stage.prerequisite().is_none_or(|prereq| {
                snapshot.exam_unlocked_stages.contains(&prereq)
                    || stage_readiness[prereq.order()] >= GATE_THRESHOLD
            });
        stage_summaries.push(StageSummary {
            stage,
            total_items: acc.total_items,
            retained_count: acc.retained_count,
            learning_count: acc.learning_count,
            new_count: acc.new_count,
            due_count: acc.due_count,
            readiness: stage_readiness[idx],
            is_unlocked,
            unlocked_via_exam,
        });
    }

    JlptLevel::ALL.map(|level| {
        let stages: Vec<StageSummary> = level
            .stages()
            .iter()
            .map(|s| stage_summaries[s.order()].clone())
            .collect();
        let total_items: usize = stages.iter().map(|s| s.total_items).sum();
        let retained_count: usize = stages.iter().map(|s| s.retained_count).sum();
        let learning_count: usize = stages.iter().map(|s| s.learning_count).sum();
        let new_count: usize = stages.iter().map(|s| s.new_count).sum();
        let due_count: usize = stages.iter().map(|s| s.due_count).sum();
        let weighted_sum: f32 = stages
            .iter()
            .map(|s| s.readiness * s.total_items as f32)
            .sum();
        let readiness = if total_items == 0 {
            0.0
        } else {
            weighted_sum / total_items as f32
        };
        let is_unlocked = stages.first().map(|s| s.is_unlocked).unwrap_or(false);

        LevelSummary {
            level,
            total_items,
            retained_count,
            learning_count,
            new_count,
            due_count,
            readiness,
            stages,
            is_unlocked,
        }
    })
}
