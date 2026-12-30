#[cfg(feature = "sqlite")]
pub mod sqlite;
#[cfg(target_arch = "wasm32")]
pub mod web;

use crate::adaptive::AdaptiveProfile;
use crate::backup::BackupSnapshot;
use crate::exam::ExamAttemptRecord;
use crate::model::{CurriculumStage, ThemeMode};
use crate::planner::CertificationPlan;
use crate::reminders::ReminderSettings;
use crate::srs::{CardKey, CardProgress, ProgressSnapshot, ReviewLogEntry};
use crate::update::AppPreferences;
use chrono::Utc;
use std::collections::{HashMap, HashSet};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("storage backend error: {0}")]
    Backend(String),
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
}

/// Platform-agnostic persistent storage contract for Benkyou user data.
pub trait UserStore {
    fn load_plan(&self) -> Result<Option<CertificationPlan>, StorageError>;
    fn save_plan(&mut self, plan: &CertificationPlan) -> Result<(), StorageError>;
    fn clear_plan(&mut self) -> Result<(), StorageError>;

    fn load_reminders(&self) -> Result<ReminderSettings, StorageError>;
    fn save_reminders(&mut self, settings: &ReminderSettings) -> Result<(), StorageError>;

    fn load_preferences(&self) -> Result<AppPreferences, StorageError>;
    fn save_preferences(&mut self, prefs: &AppPreferences) -> Result<(), StorageError>;

    fn load_theme(&self) -> Result<ThemeMode, StorageError>;
    fn save_theme(&mut self, theme: ThemeMode) -> Result<(), StorageError>;

    fn load_adaptive_profile(&self) -> Result<AdaptiveProfile, StorageError>;
    fn save_adaptive_profile(&mut self, profile: &AdaptiveProfile) -> Result<(), StorageError>;

    fn load_snapshot(&self) -> Result<ProgressSnapshot, StorageError>;
    fn upsert_card(&mut self, card: &CardProgress) -> Result<(), StorageError>;
    fn upsert_cards(&mut self, cards: &[CardProgress]) -> Result<(), StorageError>;

    fn append_review_log(&mut self, entry: &ReviewLogEntry) -> Result<(), StorageError>;
    fn load_review_logs(&self, limit: usize) -> Result<Vec<ReviewLogEntry>, StorageError>;

    fn record_exam_attempt(
        &mut self,
        record: &ExamAttemptRecord,
        unlocked_stage: Option<CurriculumStage>,
    ) -> Result<(), StorageError>;
    fn load_exam_records(&self) -> Result<Vec<ExamAttemptRecord>, StorageError>;

    fn export_backup(&self) -> Result<BackupSnapshot, StorageError> {
        let snapshot = self.load_snapshot()?;
        let mut cards: Vec<CardProgress> = snapshot.cards.into_values().collect();
        cards.sort_by_key(|c| c.key);
        let mut unlocked: Vec<CurriculumStage> =
            snapshot.exam_unlocked_stages.into_iter().collect();
        unlocked.sort();
        Ok(BackupSnapshot {
            schema_version: crate::backup::BACKUP_SCHEMA_VERSION,
            exported_at: Utc::now(),
            plan: self.load_plan()?,
            theme: self.load_theme()?,
            cards,
            review_logs: self.load_review_logs(50_000)?,
            exam_records: self.load_exam_records()?,
            exam_unlocked_stages: unlocked,
            adaptive_profile: self.load_adaptive_profile()?,
            reminders: self.load_reminders()?,
            preferences: self.load_preferences()?,
        })
    }

    fn import_backup(&mut self, backup: &BackupSnapshot) -> Result<(), StorageError>;
}

/// Pure in-memory store useful for unit tests and ephemeral preview sessions.
#[derive(Debug, Default, Clone)]
pub struct InMemoryUserStore {
    plan: Option<CertificationPlan>,
    reminders: ReminderSettings,
    preferences: AppPreferences,
    theme: ThemeMode,
    adaptive_profile: AdaptiveProfile,
    cards: HashMap<CardKey, CardProgress>,
    review_logs: Vec<ReviewLogEntry>,
    exam_records: Vec<ExamAttemptRecord>,
    exam_unlocked_stages: HashSet<CurriculumStage>,
}

impl UserStore for InMemoryUserStore {
    fn load_plan(&self) -> Result<Option<CertificationPlan>, StorageError> {
        Ok(self.plan.clone())
    }

    fn save_plan(&mut self, plan: &CertificationPlan) -> Result<(), StorageError> {
        self.plan = Some(plan.clone());
        Ok(())
    }

    fn clear_plan(&mut self) -> Result<(), StorageError> {
        self.plan = None;
        Ok(())
    }

    fn load_reminders(&self) -> Result<ReminderSettings, StorageError> {
        Ok(self.reminders.clone())
    }

    fn save_reminders(&mut self, settings: &ReminderSettings) -> Result<(), StorageError> {
        self.reminders = settings.clone();
        Ok(())
    }

    fn load_preferences(&self) -> Result<AppPreferences, StorageError> {
        Ok(self.preferences.clone())
    }

    fn save_preferences(&mut self, prefs: &AppPreferences) -> Result<(), StorageError> {
        self.preferences = prefs.clone();
        Ok(())
    }

    fn load_theme(&self) -> Result<ThemeMode, StorageError> {
        Ok(self.theme)
    }

    fn save_theme(&mut self, theme: ThemeMode) -> Result<(), StorageError> {
        self.theme = theme;
        Ok(())
    }

    fn load_adaptive_profile(&self) -> Result<AdaptiveProfile, StorageError> {
        Ok(self.adaptive_profile.clone())
    }

    fn save_adaptive_profile(&mut self, profile: &AdaptiveProfile) -> Result<(), StorageError> {
        self.adaptive_profile = profile.clone();
        Ok(())
    }

    fn load_snapshot(&self) -> Result<ProgressSnapshot, StorageError> {
        Ok(ProgressSnapshot {
            cards: self.cards.clone(),
            exam_unlocked_stages: self.exam_unlocked_stages.clone(),
        })
    }

    fn upsert_card(&mut self, card: &CardProgress) -> Result<(), StorageError> {
        self.cards.insert(card.key, card.clone());
        Ok(())
    }

    fn upsert_cards(&mut self, cards: &[CardProgress]) -> Result<(), StorageError> {
        for c in cards {
            self.cards.insert(c.key, c.clone());
        }
        Ok(())
    }

    fn append_review_log(&mut self, entry: &ReviewLogEntry) -> Result<(), StorageError> {
        self.review_logs.push(entry.clone());
        Ok(())
    }

    fn load_review_logs(&self, limit: usize) -> Result<Vec<ReviewLogEntry>, StorageError> {
        let len = self.review_logs.len();
        let start = len.saturating_sub(limit);
        Ok(self.review_logs[start..].to_vec())
    }

    fn record_exam_attempt(
        &mut self,
        record: &ExamAttemptRecord,
        unlocked_stage: Option<CurriculumStage>,
    ) -> Result<(), StorageError> {
        self.exam_records.push(record.clone());
        if let Some(stage) = unlocked_stage {
            self.exam_unlocked_stages.insert(stage);
        }
        Ok(())
    }

    fn load_exam_records(&self) -> Result<Vec<ExamAttemptRecord>, StorageError> {
        Ok(self.exam_records.clone())
    }

    fn import_backup(&mut self, backup: &BackupSnapshot) -> Result<(), StorageError> {
        self.plan = backup.plan.clone();
        self.reminders = backup.reminders.clone();
        self.preferences = backup.preferences.clone();
        self.theme = backup.theme;
        self.adaptive_profile = backup.adaptive_profile.clone();
        self.cards = backup.cards.iter().cloned().map(|c| (c.key, c)).collect();
        self.review_logs = backup.review_logs.clone();
        self.exam_records = backup.exam_records.clone();
        self.exam_unlocked_stages = backup.exam_unlocked_stages.iter().copied().collect();
        Ok(())
    }
}
