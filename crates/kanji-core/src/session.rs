use crate::model::{CurriculumManifest, CurriculumStage, ItemId, SkillTrack};
use crate::planner::PlanProjection;
use crate::srs::{CardKey, ProgressSnapshot};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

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
        if let Some(rc) = snapshot.card(entry.id, SkillTrack::ContextReading) {
            if rc.is_due(now) {
                due_keys.push((rc.due_at, rc.key, entry.stage));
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
