use crate::adaptive::AdaptiveProfile;
use crate::backup::{BackupSnapshot, BACKUP_SCHEMA_VERSION};
use crate::exam::ExamAttemptRecord;
use crate::model::{CurriculumStage, ThemeMode};
use crate::planner::CertificationPlan;
use crate::reminders::ReminderSettings;
use crate::srs::{CardProgress, ProgressSnapshot, ReviewLogEntry};
use crate::storage::{InMemoryUserStore, StorageError, UserStore};
use crate::update::AppPreferences;
use chrono::Utc;

const STORAGE_KEY: &str = "benkyou_user_state_v1";

/// Offline browser/PWA store backed by `localStorage` for immediate synchronous persistence
/// alongside a mirrored in-memory state cache. Kept compact (< 1.5 MB even after years of logs).
pub struct WebUserStore {
    inner: InMemoryUserStore,
}

impl WebUserStore {
    pub fn load_or_create() -> Self {
        let mut inner = InMemoryUserStore::default();
        if let Some(raw) = read_local_storage(STORAGE_KEY) {
            if let Ok(snap) = BackupSnapshot::import_json(&raw) {
                let _ = inner.import_backup(&snap);
            }
        }
        Self { inner }
    }

    fn persist(&self) -> Result<(), StorageError> {
        // Cap stored review logs in browser storage to the most recent 10,000 entries to stay well under quota.
        let snapshot = self.inner.load_snapshot()?;
        let mut cards: Vec<CardProgress> = snapshot.cards.into_values().collect();
        cards.sort_by_key(|c| c.key);
        let mut unlocked: Vec<CurriculumStage> =
            snapshot.exam_unlocked_stages.into_iter().collect();
        unlocked.sort();
        let backup = BackupSnapshot {
            schema_version: BACKUP_SCHEMA_VERSION,
            exported_at: Utc::now(),
            plan: self.inner.load_plan()?,
            theme: self.inner.load_theme()?,
            cards,
            review_logs: self.inner.load_review_logs(10_000)?,
            exam_records: self.inner.load_exam_records()?,
            exam_unlocked_stages: unlocked,
            adaptive_profile: self.inner.load_adaptive_profile()?,
            reminders: self.inner.load_reminders()?,
            preferences: self.inner.load_preferences()?,
        };
        let raw = serde_json::to_string(&backup)?;
        write_local_storage(STORAGE_KEY, &raw)
    }
}

#[cfg(feature = "web-storage")]
fn read_local_storage(key: &str) -> Option<String> {
    let window = web_sys::window()?;
    let storage = window.local_storage().ok()??;
    storage.get_item(key).ok()?
}

#[cfg(not(feature = "web-storage"))]
fn read_local_storage(_key: &str) -> Option<String> {
    None
}

#[cfg(feature = "web-storage")]
fn write_local_storage(key: &str, value: &str) -> Result<(), StorageError> {
    let window = web_sys::window().ok_or_else(|| StorageError::Backend("no window".into()))?;
    let storage = window
        .local_storage()
        .map_err(|_| StorageError::Backend("localStorage blocked".into()))?
        .ok_or_else(|| StorageError::Backend("localStorage unavailable".into()))?;
    storage
        .set_item(key, value)
        .map_err(|_| StorageError::Backend("localStorage write quota exceeded".into()))
}

#[cfg(not(feature = "web-storage"))]
fn write_local_storage(_key: &str, _value: &str) -> Result<(), StorageError> {
    Ok(())
}

impl UserStore for WebUserStore {
    fn load_plan(&self) -> Result<Option<CertificationPlan>, StorageError> {
        self.inner.load_plan()
    }

    fn save_plan(&mut self, plan: &CertificationPlan) -> Result<(), StorageError> {
        self.inner.save_plan(plan)?;
        self.persist()
    }

    fn clear_plan(&mut self) -> Result<(), StorageError> {
        self.inner.clear_plan()?;
        self.persist()
    }

    fn load_reminders(&self) -> Result<ReminderSettings, StorageError> {
        self.inner.load_reminders()
    }

    fn save_reminders(&mut self, settings: &ReminderSettings) -> Result<(), StorageError> {
        self.inner.save_reminders(settings)?;
        self.persist()
    }

    fn load_preferences(&self) -> Result<AppPreferences, StorageError> {
        self.inner.load_preferences()
    }

    fn save_preferences(&mut self, prefs: &AppPreferences) -> Result<(), StorageError> {
        self.inner.save_preferences(prefs)?;
        self.persist()
    }

    fn load_theme(&self) -> Result<ThemeMode, StorageError> {
        self.inner.load_theme()
    }

    fn save_theme(&mut self, theme: ThemeMode) -> Result<(), StorageError> {
        self.inner.save_theme(theme)?;
        self.persist()
    }

    fn load_adaptive_profile(&self) -> Result<AdaptiveProfile, StorageError> {
        self.inner.load_adaptive_profile()
    }

    fn save_adaptive_profile(&mut self, profile: &AdaptiveProfile) -> Result<(), StorageError> {
        self.inner.save_adaptive_profile(profile)?;
        self.persist()
    }

    fn load_snapshot(&self) -> Result<ProgressSnapshot, StorageError> {
        self.inner.load_snapshot()
    }

    fn upsert_card(&mut self, card: &CardProgress) -> Result<(), StorageError> {
        self.inner.upsert_card(card)?;
        self.persist()
    }

    fn upsert_cards(&mut self, cards: &[CardProgress]) -> Result<(), StorageError> {
        self.inner.upsert_cards(cards)?;
        self.persist()
    }

    fn append_review_log(&mut self, entry: &ReviewLogEntry) -> Result<(), StorageError> {
        self.inner.append_review_log(entry)?;
        self.persist()
    }

    fn load_review_logs(&self, limit: usize) -> Result<Vec<ReviewLogEntry>, StorageError> {
        self.inner.load_review_logs(limit)
    }

    fn record_exam_attempt(
        &mut self,
        record: &ExamAttemptRecord,
        unlocked_stage: Option<CurriculumStage>,
    ) -> Result<(), StorageError> {
        self.inner.record_exam_attempt(record, unlocked_stage)?;
        self.persist()
    }

    fn load_exam_records(&self) -> Result<Vec<ExamAttemptRecord>, StorageError> {
        self.inner.load_exam_records()
    }

    fn import_backup(&mut self, backup: &BackupSnapshot) -> Result<(), StorageError> {
        self.inner.import_backup(backup)?;
        self.persist()
    }
}
