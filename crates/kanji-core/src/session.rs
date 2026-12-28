use crate::model::{CurriculumManifest, CurriculumStage, ItemId, ManifestEntry, SkillTrack};
use crate::planner::PlanProjection;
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
        let stroke_diff = p.stroke_count.abs_diff(target.stroke_count);
        let hash = (p.id.raw().wrapping_mul(2_654_435_761)) ^ target.id.raw().wrapping_mul(40_503);
        (stroke_diff, hash)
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
