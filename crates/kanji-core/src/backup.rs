use crate::adaptive::AdaptiveProfile;
use crate::exam::ExamAttemptRecord;
use crate::model::{CurriculumStage, ThemeMode};
use crate::planner::CertificationPlan;
use crate::reminders::ReminderSettings;
use crate::srs::{CardProgress, ReviewLogEntry};
use crate::update::AppPreferences;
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
    #[serde(default)]
    pub reminders: ReminderSettings,
    #[serde(default)]
    pub preferences: AppPreferences,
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
        for (section_key, stats) in &self.adaptive_profile.sections {
            if !stats.ema_duration_ms.is_finite() || stats.ema_duration_ms < 0.0 {
                return Err(BackupError::Validation(format!(
                    "invalid adaptive ema_duration_ms for {section_key}: {}",
                    stats.ema_duration_ms
                )));
            }
            if !stats.ema_accuracy.is_finite() || !(0.0..=1.0).contains(&stats.ema_accuracy) {
                return Err(BackupError::Validation(format!(
                    "invalid adaptive ema_accuracy for {section_key}: {}",
                    stats.ema_accuracy
                )));
            }
        }
        if !self.adaptive_profile.reading_ema_ms_per_char.is_finite()
            || self.adaptive_profile.reading_ema_ms_per_char < 0.0
        {
            return Err(BackupError::Validation(format!(
                "invalid reading_ema_ms_per_char: {}",
                self.adaptive_profile.reading_ema_ms_per_char
            )));
        }
        for (form_code, &count) in &self.adaptive_profile.conjugation_weakness {
            if count > 10 {
                return Err(BackupError::Validation(format!(
                    "conjugation_weakness out of range for {form_code}: {count}"
                )));
            }
        }
        self.reminders
            .validate()
            .map_err(BackupError::Validation)?;
        Ok(())
    }
}
