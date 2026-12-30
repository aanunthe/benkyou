use crate::adaptive::AdaptiveProfile;
use crate::backup::BackupSnapshot;
use crate::model::{ItemId, SkillTrack};
use crate::planner::CertificationPlan;
use crate::reminders::ReminderSettings;
use crate::srs::{
    CardKey, CardProgress, FsrsMemory, ProgressSnapshot, ReviewLogEntry, ReviewRating,
};
use crate::storage::{StorageError, UserStore};
use crate::update::AppPreferences;
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::HashMap;
use std::path::Path;

pub struct SqliteUserStore {
    conn: Connection,
}

impl SqliteUserStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        if let Some(parent) = path.as_ref().parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| StorageError::Backend(e.to_string()))?;
            }
        }
        let conn = Connection::open(path).map_err(|e| StorageError::Backend(e.to_string()))?;
        if conn
            .execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;")
            .is_err()
        {
            let _ = conn.execute_batch("PRAGMA journal_mode = DELETE; PRAGMA synchronous = NORMAL;");
        }
        let store = Self { conn };
        store.migrate()?;
        Ok(store)
    }

    pub fn open_in_memory() -> Result<Self, StorageError> {
        let conn = Connection::open_in_memory().map_err(|e| StorageError::Backend(e.to_string()))?;
        let store = Self { conn };
        store.migrate()?;
        Ok(store)
    }

    fn migrate(&self) -> Result<(), StorageError> {
        self.conn
            .execute_batch(
                "
                CREATE TABLE IF NOT EXISTS kv_meta (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                );
                CREATE TABLE IF NOT EXISTS cards (
                    item_id INTEGER NOT NULL,
                    track TEXT NOT NULL,
                    learned_at TEXT NOT NULL,
                    stability REAL,
                    difficulty REAL,
                    due_at TEXT NOT NULL,
                    reps INTEGER NOT NULL,
                    lapses INTEGER NOT NULL,
                    last_reviewed_at TEXT,
                    PRIMARY KEY (item_id, track)
                );
                CREATE TABLE IF NOT EXISTS review_logs (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    item_id INTEGER NOT NULL,
                    track TEXT NOT NULL,
                    rating INTEGER NOT NULL,
                    reviewed_at TEXT NOT NULL,
                    elapsed_days REAL NOT NULL,
                    scheduled_days REAL NOT NULL,
                    mistakes INTEGER NOT NULL,
                    duration_ms INTEGER NOT NULL DEFAULT 0
                );
                ",
            )
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        let _ = self.conn.execute(
            "ALTER TABLE review_logs ADD COLUMN duration_ms INTEGER NOT NULL DEFAULT 0",
            [],
        );
        Ok(())
    }

    fn get_kv(&self, key: &str) -> Result<Option<String>, StorageError> {
        self.conn
            .query_row("SELECT value FROM kv_meta WHERE key = ?1", [key], |r| {
                r.get::<_, String>(0)
            })
            .optional()
            .map_err(|e| StorageError::Backend(e.to_string()))
    }

    fn set_kv(&self, key: &str, value: &str) -> Result<(), StorageError> {
        self.conn
            .execute(
                "INSERT INTO kv_meta (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![key, value],
            )
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        Ok(())
    }
}

fn parse_dt(s: &str) -> Result<DateTime<Utc>, StorageError> {
    DateTime::parse_from_rfc3339(s)
        .map(|d| d.with_timezone(&Utc))
        .map_err(|e| StorageError::Backend(format!("invalid timestamp '{s}': {e}")))
}

impl UserStore for SqliteUserStore {
    fn load_plan(&self) -> Result<Option<CertificationPlan>, StorageError> {
        let Some(raw) = self.get_kv("certification_plan")? else {
            return Ok(None);
        };
        Ok(Some(serde_json::from_str(&raw)?))
    }

    fn save_plan(&mut self, plan: &CertificationPlan) -> Result<(), StorageError> {
        let raw = serde_json::to_string(plan)?;
        self.set_kv("certification_plan", &raw)
    }

    fn clear_plan(&mut self) -> Result<(), StorageError> {
        self.conn
            .execute("DELETE FROM kv_meta WHERE key = 'certification_plan'", [])
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        Ok(())
    }

    fn load_reminders(&self) -> Result<ReminderSettings, StorageError> {
        let Some(raw) = self.get_kv("reminder_settings")? else {
            return Ok(ReminderSettings::default());
        };
        Ok(serde_json::from_str(&raw)?)
    }

    fn save_reminders(&mut self, settings: &ReminderSettings) -> Result<(), StorageError> {
        let raw = serde_json::to_string(settings)?;
        self.set_kv("reminder_settings", &raw)
    }

    fn load_preferences(&self) -> Result<AppPreferences, StorageError> {
        let Some(raw) = self.get_kv("app_preferences")? else {
            return Ok(AppPreferences::default());
        };
        Ok(serde_json::from_str(&raw)?)
    }

    fn save_preferences(&mut self, prefs: &AppPreferences) -> Result<(), StorageError> {
        let raw = serde_json::to_string(prefs)?;
        self.set_kv("app_preferences", &raw)
    }

    fn load_adaptive_profile(&self) -> Result<AdaptiveProfile, StorageError> {
        let Some(raw) = self.get_kv("adaptive_profile")? else {
            return Ok(AdaptiveProfile::default());
        };
        Ok(serde_json::from_str(&raw)?)
    }

    fn save_adaptive_profile(&mut self, profile: &AdaptiveProfile) -> Result<(), StorageError> {
        let raw = serde_json::to_string(profile)?;
        self.set_kv("adaptive_profile", &raw)
    }

    fn load_snapshot(&self) -> Result<ProgressSnapshot, StorageError> {
        let mut cards = HashMap::new();
        let mut stmt = self
            .conn
            .prepare(
                "SELECT item_id, track, learned_at, stability, difficulty, due_at, reps, lapses, last_reviewed_at FROM cards",
            )
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, u32>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<f64>>(3)?,
                    row.get::<_, Option<f64>>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, u32>(6)?,
                    row.get::<_, u32>(7)?,
                    row.get::<_, Option<String>>(8)?,
                ))
            })
            .map_err(|e| StorageError::Backend(e.to_string()))?;

        for row in rows {
            let (item_id, track_s, learned_s, stability, difficulty, due_s, reps, lapses, last_s) =
                row.map_err(|e| StorageError::Backend(e.to_string()))?;
            let Some(track) = SkillTrack::from_code(&track_s) else {
                continue;
            };
            let fsrs_state = match (stability, difficulty) {
                (Some(s), Some(d)) => Some(FsrsMemory {
                    stability: s as f32,
                    difficulty: d as f32,
                }),
                _ => None,
            };
            let key = CardKey::new(ItemId::new(item_id), track);
            cards.insert(
                key,
                CardProgress {
                    key,
                    learned_at: parse_dt(&learned_s)?,
                    fsrs_state,
                    due_at: parse_dt(&due_s)?,
                    reps,
                    lapses,
                    last_reviewed_at: last_s.as_deref().map(parse_dt).transpose()?,
                },
            );
        }

        Ok(ProgressSnapshot { cards })
    }

    fn upsert_card(&mut self, card: &CardProgress) -> Result<(), StorageError> {
        let stability = card.fsrs_state.map(|m| m.stability as f64);
        let difficulty = card.fsrs_state.map(|m| m.difficulty as f64);
        self.conn
            .execute(
                "INSERT INTO cards (item_id, track, learned_at, stability, difficulty, due_at, reps, lapses, last_reviewed_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                 ON CONFLICT(item_id, track) DO UPDATE SET
                    stability = excluded.stability,
                    difficulty = excluded.difficulty,
                    due_at = excluded.due_at,
                    reps = excluded.reps,
                    lapses = excluded.lapses,
                    last_reviewed_at = excluded.last_reviewed_at",
                params![
                    card.key.item_id.raw(),
                    card.key.track.code(),
                    card.learned_at.to_rfc3339(),
                    stability,
                    difficulty,
                    card.due_at.to_rfc3339(),
                    card.reps,
                    card.lapses,
                    card.last_reviewed_at.map(|d| d.to_rfc3339()),
                ],
            )
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        Ok(())
    }

    fn upsert_cards(&mut self, cards: &[CardProgress]) -> Result<(), StorageError> {
        let tx = self
            .conn
            .transaction()
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        for card in cards {
            let stability = card.fsrs_state.map(|m| m.stability as f64);
            let difficulty = card.fsrs_state.map(|m| m.difficulty as f64);
            tx.execute(
                "INSERT INTO cards (item_id, track, learned_at, stability, difficulty, due_at, reps, lapses, last_reviewed_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                 ON CONFLICT(item_id, track) DO UPDATE SET
                    stability = excluded.stability,
                    difficulty = excluded.difficulty,
                    due_at = excluded.due_at,
                    reps = excluded.reps,
                    lapses = excluded.lapses,
                    last_reviewed_at = excluded.last_reviewed_at",
                params![
                    card.key.item_id.raw(),
                    card.key.track.code(),
                    card.learned_at.to_rfc3339(),
                    stability,
                    difficulty,
                    card.due_at.to_rfc3339(),
                    card.reps,
                    card.lapses,
                    card.last_reviewed_at.map(|d| d.to_rfc3339()),
                ],
            )
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        }
        tx.commit()
            .map_err(|e| StorageError::Backend(e.to_string()))
    }

    fn append_review_log(&mut self, entry: &ReviewLogEntry) -> Result<(), StorageError> {
        self.conn
            .execute(
                "INSERT INTO review_logs (item_id, track, rating, reviewed_at, elapsed_days, scheduled_days, mistakes, duration_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    entry.key.item_id.raw(),
                    entry.key.track.code(),
                    entry.rating as i32,
                    entry.reviewed_at.to_rfc3339(),
                    entry.elapsed_days as f64,
                    entry.scheduled_days as f64,
                    entry.mistakes,
                    entry.duration_ms,
                ],
            )
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        Ok(())
    }

    fn record_review(
        &mut self,
        card: &CardProgress,
        log: &ReviewLogEntry,
        profile: &AdaptiveProfile,
    ) -> Result<(), StorageError> {
        let adaptive_raw = serde_json::to_string(profile)?;
        let tx = self
            .conn
            .transaction()
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        let stability = card.fsrs_state.map(|m| m.stability as f64);
        let difficulty = card.fsrs_state.map(|m| m.difficulty as f64);
        tx.execute(
            "INSERT INTO cards (item_id, track, learned_at, stability, difficulty, due_at, reps, lapses, last_reviewed_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(item_id, track) DO UPDATE SET
                stability = excluded.stability,
                difficulty = excluded.difficulty,
                due_at = excluded.due_at,
                reps = excluded.reps,
                lapses = excluded.lapses,
                last_reviewed_at = excluded.last_reviewed_at",
            params![
                card.key.item_id.raw(),
                card.key.track.code(),
                card.learned_at.to_rfc3339(),
                stability,
                difficulty,
                card.due_at.to_rfc3339(),
                card.reps,
                card.lapses,
                card.last_reviewed_at.map(|d| d.to_rfc3339()),
            ],
        )
        .map_err(|e| StorageError::Backend(e.to_string()))?;
        tx.execute(
            "INSERT INTO review_logs (item_id, track, rating, reviewed_at, elapsed_days, scheduled_days, mistakes, duration_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                log.key.item_id.raw(),
                log.key.track.code(),
                log.rating as i32,
                log.reviewed_at.to_rfc3339(),
                log.elapsed_days as f64,
                log.scheduled_days as f64,
                log.mistakes,
                log.duration_ms,
            ],
        )
        .map_err(|e| StorageError::Backend(e.to_string()))?;
        tx.execute(
            "INSERT INTO kv_meta (key, value) VALUES ('adaptive_profile', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![adaptive_raw],
        )
        .map_err(|e| StorageError::Backend(e.to_string()))?;
        tx.commit()
            .map_err(|e| StorageError::Backend(e.to_string()))
    }

    fn load_review_logs(&self, limit: usize) -> Result<Vec<ReviewLogEntry>, StorageError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT item_id, track, rating, reviewed_at, elapsed_days, scheduled_days, mistakes, duration_ms
                 FROM review_logs ORDER BY id DESC LIMIT ?1",
            )
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        let rows = stmt
            .query_map([limit as i64], |r| {
                Ok((
                    r.get::<_, u32>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i32>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, f64>(4)?,
                    r.get::<_, f64>(5)?,
                    r.get::<_, u32>(6)?,
                    r.get::<_, u32>(7)?,
                ))
            })
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        let mut out = Vec::new();
        for row in rows {
            let (item_id, track_s, rating_i, dt_s, elapsed, sched, mistakes, duration_ms) =
                row.map_err(|e| StorageError::Backend(e.to_string()))?;
            let Some(track) = SkillTrack::from_code(&track_s) else {
                continue;
            };
            let rating = match rating_i {
                1 => ReviewRating::Again,
                2 => ReviewRating::Hard,
                3 => ReviewRating::Good,
                _ => ReviewRating::Easy,
            };
            out.push(ReviewLogEntry {
                key: CardKey::new(ItemId::new(item_id), track),
                rating,
                reviewed_at: parse_dt(&dt_s)?,
                elapsed_days: elapsed as f32,
                scheduled_days: sched as f32,
                mistakes,
                duration_ms,
            });
        }
        out.reverse();
        Ok(out)
    }

    fn import_backup(&mut self, backup: &BackupSnapshot) -> Result<(), StorageError> {
        let tx = self
            .conn
            .transaction()
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        tx.execute("DELETE FROM kv_meta", [])
            .and_then(|_| tx.execute("DELETE FROM cards", []))
            .and_then(|_| tx.execute("DELETE FROM review_logs", []))
            .map_err(|e| StorageError::Backend(e.to_string()))?;

        if let Some(plan) = &backup.plan {
            let raw = serde_json::to_string(plan)?;
            tx.execute(
                "INSERT INTO kv_meta (key, value) VALUES ('certification_plan', ?1)",
                params![raw],
            )
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        }
        let adaptive_raw = serde_json::to_string(&backup.adaptive_profile)?;
        tx.execute(
            "INSERT INTO kv_meta (key, value) VALUES ('adaptive_profile', ?1)",
            params![adaptive_raw],
        )
        .map_err(|e| StorageError::Backend(e.to_string()))?;
        let reminders_raw = serde_json::to_string(&backup.reminders)?;
        tx.execute(
            "INSERT INTO kv_meta (key, value) VALUES ('reminder_settings', ?1)",
            params![reminders_raw],
        )
        .map_err(|e| StorageError::Backend(e.to_string()))?;
        let prefs_raw = serde_json::to_string(&backup.preferences)?;
        tx.execute(
            "INSERT INTO kv_meta (key, value) VALUES ('app_preferences', ?1)",
            params![prefs_raw],
        )
        .map_err(|e| StorageError::Backend(e.to_string()))?;

        for card in &backup.cards {
            let stability = card.fsrs_state.map(|m| m.stability as f64);
            let difficulty = card.fsrs_state.map(|m| m.difficulty as f64);
            tx.execute(
                "INSERT INTO cards (item_id, track, learned_at, stability, difficulty, due_at, reps, lapses, last_reviewed_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    card.key.item_id.raw(),
                    card.key.track.code(),
                    card.learned_at.to_rfc3339(),
                    stability,
                    difficulty,
                    card.due_at.to_rfc3339(),
                    card.reps,
                    card.lapses,
                    card.last_reviewed_at.map(|d| d.to_rfc3339()),
                ],
            )
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        }
        for log in &backup.review_logs {
            tx.execute(
                "INSERT INTO review_logs (item_id, track, rating, reviewed_at, elapsed_days, scheduled_days, mistakes, duration_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    log.key.item_id.raw(),
                    log.key.track.code(),
                    log.rating as i32,
                    log.reviewed_at.to_rfc3339(),
                    log.elapsed_days as f64,
                    log.scheduled_days as f64,
                    log.mistakes,
                    log.duration_ms,
                ],
            )
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        }
        tx.commit()
            .map_err(|e| StorageError::Backend(e.to_string()))
    }
}
