#[cfg(feature = "sqlite")]
pub mod sqlite;
#[cfg(target_arch = "wasm32")]
pub mod web;

use crate::adaptive::AdaptiveProfile;
use crate::backup::BackupSnapshot;
use crate::planner::CertificationPlan;
use crate::reminders::ReminderSettings;
use crate::srs::{CardKey, CardProgress, ProgressSnapshot, ReviewLogEntry};
use crate::update::AppPreferences;
use chrono::Utc;
use std::collections::HashMap;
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

    fn load_adaptive_profile(&self) -> Result<AdaptiveProfile, StorageError>;
    fn save_adaptive_profile(&mut self, profile: &AdaptiveProfile) -> Result<(), StorageError>;

    fn load_snapshot(&self) -> Result<ProgressSnapshot, StorageError>;
    fn upsert_card(&mut self, card: &CardProgress) -> Result<(), StorageError>;
    fn upsert_cards(&mut self, cards: &[CardProgress]) -> Result<(), StorageError>;

    fn append_review_log(&mut self, entry: &ReviewLogEntry) -> Result<(), StorageError>;
    fn load_review_logs(&self, limit: usize) -> Result<Vec<ReviewLogEntry>, StorageError>;

    /// Atomically persists card state, review log, and adaptive profile in one commit/write.
    fn record_review(
        &mut self,
        card: &CardProgress,
        log: &ReviewLogEntry,
        profile: &AdaptiveProfile,
    ) -> Result<(), StorageError> {
        self.upsert_card(card)?;
        self.append_review_log(log)?;
        self.save_adaptive_profile(profile)
    }

    fn export_backup(&self) -> Result<BackupSnapshot, StorageError> {
        let snapshot = self.load_snapshot()?;
        let mut cards: Vec<CardProgress> = snapshot.cards.into_values().collect();
        cards.sort_by_key(|c| c.key);
        Ok(BackupSnapshot {
            schema_version: crate::backup::BACKUP_SCHEMA_VERSION,
            exported_at: Utc::now(),
            plan: self.load_plan()?,
            cards,
            review_logs: self.load_review_logs(50_000)?,
            adaptive_profile: self.load_adaptive_profile()?,
            reminders: self.load_reminders()?,
            preferences: self.load_preferences()?,
        })
    }

    fn import_backup(&mut self, backup: &BackupSnapshot) -> Result<(), StorageError>;
}

/// Parses raw browser storage JSON; if corrupt or incompatible, returns the raw payload
/// to copy into a rescue key plus a user-visible warning so the next write cannot erase it.
pub fn load_web_snapshot_or_rescue(
    raw: Option<&str>,
) -> (InMemoryUserStore, Option<String>, Option<String>) {
    let mut inner = InMemoryUserStore::default();
    let Some(text) = raw else {
        return (inner, None, None);
    };
    if text.trim().is_empty() {
        return (inner, None, None);
    }
    match BackupSnapshot::import_json(text) {
        Ok(snap) => {
            if let Err(err) = inner.import_backup(&snap) {
                (
                    InMemoryUserStore::default(),
                    Some(text.to_string()),
                    Some(format!(
                        "Could not restore saved browser data ({err}). Previous data was kept under a rescue backup key."
                    )),
                )
            } else {
                (inner, None, None)
            }
        }
        Err(err) => (
            inner,
            Some(text.to_string()),
            Some(format!(
                "Saved browser data could not be read ({err}). Previous data was preserved in a rescue backup key instead of being overwritten."
            )),
        ),
    }
}

/// Pure in-memory store useful for unit tests and ephemeral preview sessions.
#[derive(Debug, Default, Clone)]
pub struct InMemoryUserStore {
    plan: Option<CertificationPlan>,
    reminders: ReminderSettings,
    preferences: AppPreferences,
    adaptive_profile: AdaptiveProfile,
    cards: HashMap<CardKey, CardProgress>,
    review_logs: Vec<ReviewLogEntry>,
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

    fn import_backup(&mut self, backup: &BackupSnapshot) -> Result<(), StorageError> {
        self.plan = backup.plan.clone();
        self.reminders = backup.reminders.clone();
        self.preferences = backup.preferences.clone();
        self.adaptive_profile = backup.adaptive_profile.clone();
        self.cards = backup.cards.iter().cloned().map(|c| (c.key, c)).collect();
        self.review_logs = backup.review_logs.clone();
        Ok(())
    }
}
