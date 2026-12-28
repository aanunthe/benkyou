use crate::adaptive::AdaptiveProfile;
use crate::exam::ExamAttemptRecord;
use crate::model::{CurriculumStage, ThemeMode};
use crate::planner::CertificationPlan;
use crate::srs::{CardProgress, ReviewLogEntry};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const BACKUP_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Error)]
pub enum BackupError {
    #[error("invalid backup JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("unsupported backup schema version: {0} (expected {BACKUP_SCHEMA_VERSION})")]
    UnsupportedVersion(u32),
    #[error("backup failed validation: {0}")]
    Validation(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BackupSnapshot {
    pub schema_version: u32,
    pub exported_at: DateTime<Utc>,
    pub plan: Option<CertificationPlan>,
    pub theme: ThemeMode,
    pub cards: Vec<CardProgress>,
    pub review_logs: Vec<ReviewLogEntry>,
    pub exam_records: Vec<ExamAttemptRecord>,
    pub exam_unlocked_stages: Vec<CurriculumStage>,
    #[serde(default)]
    pub adaptive_profile: AdaptiveProfile,
}

impl BackupSnapshot {
    pub fn export_json(&self) -> Result<String, BackupError> {
        self.validate()?;
        Ok(serde_json::to_string_pretty(self)?)
    }

    pub fn import_json(raw: &str) -> Result<Self, BackupError> {
        let snap: BackupSnapshot = serde_json::from_str(raw)?;
        snap.validate()?;
        Ok(snap)
    }

    pub fn validate(&self) -> Result<(), BackupError> {
        if self.schema_version != BACKUP_SCHEMA_VERSION {
            return Err(BackupError::UnsupportedVersion(self.schema_version));
        }
        if let Some(plan) = &self.plan {
            if !(0.75..=0.97).contains(&plan.desired_retention) {
                return Err(BackupError::Validation(format!(
                    "desired_retention out of range: {}",
                    plan.desired_retention
                )));
            }
        }
        for card in &self.cards {
            if let Some(ms) = card.fsrs_state {
                if !ms.stability.is_finite() || ms.stability < 0.0 {
                    return Err(BackupError::Validation(format!(
                        "invalid FSRS stability for item {}: {}",
                        card.key.item_id.raw(),
                        ms.stability
                    )));
                }
                if !ms.difficulty.is_finite() || !(0.0..=12.0).contains(&ms.difficulty) {
                    return Err(BackupError::Validation(format!(
                        "invalid FSRS difficulty for item {}: {}",
                        card.key.item_id.raw(),
                        ms.difficulty
                    )));
                }
            }
        }
        Ok(())
    }
}
