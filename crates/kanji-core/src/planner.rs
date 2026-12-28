use crate::model::{CurriculumManifest, CurriculumStage, JlptLevel};
use crate::srs::ProgressSnapshot;
use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CertificationPlan {
    pub target_level: JlptLevel,
    pub target_date: NaiveDate,
    pub created_at: DateTime<Utc>,
    pub desired_retention: f32,
}

impl CertificationPlan {
    pub fn new(target_level: JlptLevel, target_date: NaiveDate, now: DateTime<Utc>) -> Self {
        Self {
            target_level,
            target_date,
            created_at: now,
            desired_retention: 0.90,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaceAssessment {
    Sustainable,
    Intensive,
    Aggressive,
    Unrealistic,
}

impl PaceAssessment {
    pub fn label(self) -> &'static str {
        match self {
            PaceAssessment::Sustainable => "Sustainable",
            PaceAssessment::Intensive => "Intensive",
            PaceAssessment::Aggressive => "Aggressive",
            PaceAssessment::Unrealistic => "Unrealistic",
        }
    }

    pub fn summary(self) -> &'static str {
        match self {
            PaceAssessment::Sustainable => "Steady daily load with margin for review spikes.",
            PaceAssessment::Intensive => {
                "Demanding daily pace. Missing days will accumulate review backlog quickly."
            }
            PaceAssessment::Aggressive => {
                "Very heavy daily load. Consider extending the target date to protect retention."
            }
            PaceAssessment::Unrealistic => {
                "Timeline is too compressed for reliable FSRS retention. Extend the target date or lower the target level."
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StageMilestone {
    pub stage: CurriculumStage,
    pub total_items: usize,
    pub remaining_unlearned: usize,
    pub projected_unlock_date: NaiveDate,
    pub already_reached_gate: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlanProjection {
    pub target_level: JlptLevel,
    pub target_date: NaiveDate,
    pub days_until_exam: i64,
    pub learning_days: i64,
    pub consolidation_days: i64,
    pub total_required_items: usize,
    pub remaining_unlearned_items: usize,
    pub new_items_per_day: u32,
    /// Projected steady-state daily FSRS review cards (Writing + ContextReading combined).
    pub projected_daily_reviews: u32,
    /// Estimated daily study time in minutes (learn + writing + reading reviews).
    pub estimated_daily_minutes: u32,
    pub pace: PaceAssessment,
    pub milestones: Vec<StageMilestone>,
}

/// Returns the next `count` official JLPT exam dates (first Sunday of July and December).
pub fn upcoming_jlpt_dates(today: NaiveDate, count: usize) -> Vec<NaiveDate> {
    let mut out = Vec::with_capacity(count);
    let mut year = today.year();
    while out.len() < count {
        for month in [7u32, 12u32] {
            let d = first_sunday(year, month);
            if d > today {
                out.push(d);
                if out.len() == count {
                    break;
                }
            }
        }
        year += 1;
    }
    out
}

fn first_sunday(year: i32, month: u32) -> NaiveDate {
    let first = NaiveDate::from_ymd_opt(year, month, 1).expect("valid year/month");
    let offset = (7 - first.weekday().num_days_from_sunday()) % 7;
    first + Duration::days(offset as i64)
}

/// Pure deterministic planner projecting daily new items, steady-state FSRS load, and stage milestones.
pub fn compute_plan_projection(
    plan: &CertificationPlan,
    manifest: &CurriculumManifest,
    snapshot: &ProgressSnapshot,
    today: NaiveDate,
) -> PlanProjection {
    let stages = CurriculumStage::stages_up_to(plan.target_level);
    let days_until_exam = (plan.target_date - today).num_days().max(1);
    let consolidation_days = if days_until_exam >= 35 {
        14
    } else if days_until_exam >= 14 {
        (days_until_exam / 4).max(3)
    } else {
        1
    };
    let learning_days = (days_until_exam - consolidation_days).max(1);

    let mut total_required_items = 0usize;
    let mut remaining_unlearned_items = 0usize;
    let mut remaining_writing_items = 0usize;

    let mut stage_rows = Vec::with_capacity(stages.len());
    for stage in stages {
        let entries = manifest.entries_in_stage(stage);
        let stage_total = entries.len();
        let stage_unlearned = entries.iter().filter(|e| !snapshot.is_item_learned(e)).count();
        let stage_unlearned_writing = entries
            .iter()
            .filter(|e| e.has_writing_track() && !snapshot.is_item_learned(e))
            .count();
        total_required_items += stage_total;
        remaining_unlearned_items += stage_unlearned;
        remaining_writing_items += stage_unlearned_writing;
        let readiness = snapshot.stage_readiness(manifest, stage);
        stage_rows.push((stage, stage_total, stage_unlearned, readiness >= 0.80));
    }

    let new_items_per_day = if remaining_unlearned_items == 0 {
        0
    } else {
        ((remaining_unlearned_items as f64) / (learning_days as f64)).ceil() as u32
    };

    // FSRS steady-state review-to-new amplification at 0.90 retention is ~5.2x per active track.
    let retention_factor = match plan.desired_retention {
        r if r >= 0.93 => 6.4,
        r if r >= 0.90 => 5.2,
        r if r >= 0.85 => 4.1,
        _ => 3.4,
    };
    let writing_ratio = if remaining_unlearned_items == 0 {
        0.0
    } else {
        remaining_writing_items as f64 / remaining_unlearned_items as f64
    };
    let avg_tracks_per_item = 1.0 + writing_ratio;
    let projected_daily_reviews = if new_items_per_day == 0 {
        let existing_active = total_required_items.saturating_sub(remaining_unlearned_items);
        ((existing_active as f64) * 0.08).round() as u32
    } else {
        ((new_items_per_day as f64) * avg_tracks_per_item * retention_factor).round() as u32
    };

    // Deterministic time model: ~55s per new Learn item, ~18s average per review card.
    let est_seconds =
        (new_items_per_day as f64) * 55.0 + (projected_daily_reviews as f64) * 18.0;
    let estimated_daily_minutes = (est_seconds / 60.0).ceil() as u32;

    let pace = if new_items_per_day <= 12 && estimated_daily_minutes <= 50 {
        PaceAssessment::Sustainable
    } else if new_items_per_day <= 22 && estimated_daily_minutes <= 90 {
        PaceAssessment::Intensive
    } else if new_items_per_day <= 35 && estimated_daily_minutes <= 140 {
        PaceAssessment::Aggressive
    } else {
        PaceAssessment::Unrealistic
    };

    // Stage-by-stage projected 80% unlock milestones.
    let mut cumulative_days = 0i64;
    let mut milestones = Vec::with_capacity(stage_rows.len());
    for (stage, stage_total, stage_unlearned, already_reached_gate) in stage_rows {
        let projected_unlock_date = if already_reached_gate {
            today
        } else if new_items_per_day == 0 {
            today + Duration::days(10)
        } else {
            let days_to_learn =
                ((stage_unlearned as f64) / (new_items_per_day as f64)).ceil() as i64;
            cumulative_days += days_to_learn;
            // ~10 days for FSRS stability on the last batch to approach the 80% gate.
            let target = today + Duration::days(cumulative_days + 10);
            target.min(plan.target_date)
        };
        milestones.push(StageMilestone {
            stage,
            total_items: stage_total,
            remaining_unlearned: stage_unlearned,
            projected_unlock_date,
            already_reached_gate,
        });
    }

    PlanProjection {
        target_level: plan.target_level,
        target_date: plan.target_date,
        days_until_exam,
        learning_days,
        consolidation_days,
        total_required_items,
        remaining_unlearned_items,
        new_items_per_day,
        projected_daily_reviews,
        estimated_daily_minutes,
        pace,
        milestones,
    }
}
