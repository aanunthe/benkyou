use crate::adaptive::AdaptiveProfile;
use crate::backup::{BackupSnapshot, BACKUP_SCHEMA_VERSION};
use crate::planner::CertificationPlan;
use crate::reminders::ReminderSettings;
use crate::srs::{CardProgress, ProgressSnapshot, ReviewLogEntry};
use crate::storage::{load_web_snapshot_or_rescue, InMemoryUserStore, StorageError, UserStore};
use crate::update::AppPreferences;
use chrono::Utc;

const STORAGE_KEY: &str = "benkyou_user_state_v1";
const RESCUE_KEY: &str = "benkyou_user_state_corrupt_backup";

/// Offline browser/PWA store backed by `localStorage` with a mirrored in-memory cache.
pub struct WebUserStore {
    inner: InMemoryUserStore,
}

impl WebUserStore {
    pub fn load_or_create_with_warning() -> (Self, Option<String>) {
        let raw = read_local_storage(STORAGE_KEY);
        let (inner, rescue_raw, warning) = load_web_snapshot_or_rescue(raw.as_deref());
        if let Some(corrupt) = rescue_raw {
            let _ = write_local_storage(RESCUE_KEY, &corrupt);
        }
        (Self { inner }, warning)
    }

    fn persist(&self) -> Result<(), StorageError> {
        let snapshot = self.inner.load_snapshot()?;
        let mut cards: Vec<CardProgress> = snapshot.cards.into_values().collect();
        cards.sort_by_key(|c| c.key);
        let backup = BackupSnapshot {
            schema_version: BACKUP_SCHEMA_VERSION,
            exported_at: Utc::now(),
            plan: self.inner.load_plan()?,
            cards,
            review_logs: self.inner.load_review_logs(10_000)?,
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

    fn record_review(
        &mut self,
        card: &CardProgress,
        log: &ReviewLogEntry,
        profile: &AdaptiveProfile,
    ) -> Result<(), StorageError> {
        self.inner.upsert_card(card)?;
        self.inner.append_review_log(log)?;
        self.inner.save_adaptive_profile(profile)?;
        self.persist()
    }

    fn load_review_logs(&self, limit: usize) -> Result<Vec<ReviewLogEntry>, StorageError> {
        self.inner.load_review_logs(limit)
    }

    fn import_backup(&mut self, backup: &BackupSnapshot) -> Result<(), StorageError> {
        self.inner.import_backup(backup)?;
        self.persist()
    }
}
