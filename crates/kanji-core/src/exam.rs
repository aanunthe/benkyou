use crate::model::{CurriculumManifest, CurriculumStage, ItemId, SkillTrack};
use crate::srs::{CardKey, CardProgress, FsrsMemory, GATE_THRESHOLD};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MasteryExamItem {
    pub item_id: ItemId,
    pub has_writing_track: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExamItemResult {
    pub item_id: ItemId,
    pub writing_passed: Option<bool>,
    pub reading_passed: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExamAttemptRecord {
    pub stage: CurriculumStage,
    pub attempted_at: DateTime<Utc>,
    pub writing_accuracy: f32,
    pub reading_accuracy: f32,
    pub combined_accuracy: f32,
    pub passed: bool,
    pub item_count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExamGrade {
    pub record: ExamAttemptRecord,
    /// Populated only when `record.passed == true`; seeds realistic FSRS states across the stage.
    pub seeded_cards: Vec<CardProgress>,
}

/// Deterministic stratified proctored exam to prove prior mastery of a stage without free skips.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasteryExamSession {
    pub stage: CurriculumStage,
    pub items: Vec<MasteryExamItem>,
    pub results: Vec<ExamItemResult>,
}

impl MasteryExamSession {
    pub const PASS_THRESHOLD: f32 = GATE_THRESHOLD;

    /// Selects up to `max_items` stratified items across the entire stage (deterministic spacing).
    pub fn generate(
        manifest: &CurriculumManifest,
        stage: CurriculumStage,
        max_items: usize,
    ) -> Self {
        let mut entries = manifest.entries_in_stage(stage);
        entries.sort_by_key(|e| e.order_index);
        let max_items = max_items.clamp(5, 30);

        let selected: Vec<MasteryExamItem> = if entries.len() <= max_items {
            entries
                .into_iter()
                .map(|e| MasteryExamItem {
                    item_id: e.id,
                    has_writing_track: e.has_writing_track(),
                })
                .collect()
        } else {
            let mut out = Vec::with_capacity(max_items);
            let last_idx = entries.len() - 1;
            for i in 0..max_items {
                let idx = (i * last_idx) / (max_items - 1);
                let e = entries[idx];
                out.push(MasteryExamItem {
                    item_id: e.id,
                    has_writing_track: e.has_writing_track(),
                });
            }
            out
        };

        Self {
            stage,
            items: selected,
            results: Vec::new(),
        }
    }

    pub fn record_result(
        &mut self,
        item_id: ItemId,
        writing_passed: Option<bool>,
        reading_passed: bool,
    ) {
        if let Some(existing) = self.results.iter_mut().find(|r| r.item_id == item_id) {
            existing.writing_passed = writing_passed;
            existing.reading_passed = reading_passed;
        } else {
            self.results.push(ExamItemResult {
                item_id,
                writing_passed,
                reading_passed,
            });
        }
    }

    pub fn is_complete(&self) -> bool {
        self.results.len() >= self.items.len()
    }

    /// Strict grading: BOTH writing accuracy and reading accuracy must be >= 80%.
    pub fn grade(&self, manifest: &CurriculumManifest, now: DateTime<Utc>) -> ExamGrade {
        let mut writing_total = 0usize;
        let mut writing_ok = 0usize;
        let mut reading_total = 0usize;
        let mut reading_ok = 0usize;

        for item in &self.items {
            let res = self.results.iter().find(|r| r.item_id == item.item_id);
            if item.has_writing_track {
                writing_total += 1;
                if matches!(res.and_then(|r| r.writing_passed), Some(true)) {
                    writing_ok += 1;
                }
            }
            reading_total += 1;
            if matches!(res.map(|r| r.reading_passed), Some(true)) {
                reading_ok += 1;
            }
        }

        let writing_accuracy = if writing_total == 0 {
            1.0
        } else {
            writing_ok as f32 / writing_total as f32
        };
        let reading_accuracy = if reading_total == 0 {
            0.0
        } else {
            reading_ok as f32 / reading_total as f32
        };
        let combined_accuracy = if writing_total == 0 {
            reading_accuracy
        } else {
            0.5 * writing_accuracy + 0.5 * reading_accuracy
        };

        let passed =
            writing_accuracy >= Self::PASS_THRESHOLD && reading_accuracy >= Self::PASS_THRESHOLD;

        let seeded_cards = if passed {
            seed_stage_cards(manifest, self.stage, now)
        } else {
            Vec::new()
        };

        ExamGrade {
            record: ExamAttemptRecord {
                stage: self.stage,
                attempted_at: now,
                writing_accuracy,
                reading_accuracy,
                combined_accuracy,
                passed,
                item_count: self.items.len(),
            },
            seeded_cards,
        }
    }
}

/// Seeds realistic FSRS memory states (`stability = 18.0d`, staggered due over 7–21d)
/// so passing a proctored Mastery Exam brings stage readiness cleanly above 80% while still
/// requiring future FSRS verification reviews.
fn seed_stage_cards(
    manifest: &CurriculumManifest,
    stage: CurriculumStage,
    now: DateTime<Utc>,
) -> Vec<CardProgress> {
    let entries = manifest.entries_in_stage(stage);
    let mut cards = Vec::with_capacity(entries.len() * 2);
    for (idx, entry) in entries.into_iter().enumerate() {
        let stagger_days = 7 + (idx as i64 % 15);
        let due_at = now + Duration::days(stagger_days);
        let memory = FsrsMemory {
            stability: 18.0,
            difficulty: 4.5,
        };
        cards.push(CardProgress {
            key: CardKey::new(entry.id, SkillTrack::ContextReading),
            learned_at: now,
            fsrs_state: Some(memory),
            due_at,
            reps: 4,
            lapses: 0,
            last_reviewed_at: Some(now),
        });
        if entry.has_writing_track() {
            cards.push(CardProgress {
                key: CardKey::new(entry.id, SkillTrack::Writing),
                learned_at: now,
                fsrs_state: Some(memory),
                due_at: due_at + Duration::days(1),
                reps: 4,
                lapses: 0,
                last_reviewed_at: Some(now),
            });
        }
    }
    cards
}
