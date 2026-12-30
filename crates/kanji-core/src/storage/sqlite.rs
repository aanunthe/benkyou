use crate::adaptive::AdaptiveProfile;
use crate::backup::BackupSnapshot;
use crate::exam::ExamAttemptRecord;
use crate::model::{CurriculumStage, ItemId, SkillTrack, ThemeMode};
use crate::planner::CertificationPlan;
use crate::reminders::ReminderSettings;
use crate::srs::{
    CardKey, CardProgress, FsrsMemory, ProgressSnapshot, ReviewLogEntry, ReviewRating,
};
use crate::storage::{StorageError, UserStore};
use crate::update::AppPreferences;
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::{HashMap, HashSet};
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
                CREATE TABLE IF NOT EXISTS exam_attempts (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    stage TEXT NOT NULL,
                    attempted_at TEXT NOT NULL,
                    writing_accuracy REAL NOT NULL,
                    reading_accuracy REAL NOT NULL,
                    combined_accuracy REAL NOT NULL,
                    passed INTEGER NOT NULL,
                    item_count INTEGER NOT NULL
                );
                CREATE TABLE IF NOT EXISTS exam_unlocks (
                    stage TEXT PRIMARY KEY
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

    fn load_theme(&self) -> Result<ThemeMode, StorageError> {
        let Some(raw) = self.get_kv("theme_mode")? else {
            return Ok(ThemeMode::SumiDark);
        };
        Ok(if raw == "dark" {
            ThemeMode::SumiDark
        } else {
            ThemeMode::WashiLight
        })
    }

    fn save_theme(&mut self, theme: ThemeMode) -> Result<(), StorageError> {
        self.set_kv("theme_mode", theme.attr())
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
                let item_id: u32 = row.get(0)?;
                let track_s: String = row.get(1)?;
                let learned_s: String = row.get(2)?;
                let stability: Option<f64> = row.get(3)?;
                let difficulty: Option<f64> = row.get(4)?;
                let due_s: String = row.get(5)?;
                let reps: u32 = row.get(6)?;
                let lapses: u32 = row.get(7)?;
                let last_s: Option<String> = row.get(8)?;
                Ok((
                    item_id,
                    track_s,
                    learned_s,
                    stability,
                    difficulty,
                    due_s,
                    reps,
                    lapses,
                    last_s,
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

        let mut exam_unlocked_stages = HashSet::new();
        let mut u_stmt = self
            .conn
            .prepare("SELECT stage FROM exam_unlocks")
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        let u_rows = u_stmt
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        for r in u_rows {
            let code = r.map_err(|e| StorageError::Backend(e.to_string()))?;
            if let Some(stage) = CurriculumStage::from_code(&code) {
                exam_unlocked_stages.insert(stage);
            }
        }

        Ok(ProgressSnapshot {
            cards,
            exam_unlocked_stages,
        })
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

    fn record_exam_attempt(
        &mut self,
        record: &ExamAttemptRecord,
        unlocked_stage: Option<CurriculumStage>,
    ) -> Result<(), StorageError> {
        let tx = self
            .conn
            .transaction()
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        tx.execute(
            "INSERT INTO exam_attempts (stage, attempted_at, writing_accuracy, reading_accuracy, combined_accuracy, passed, item_count)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                record.stage.code(),
                record.attempted_at.to_rfc3339(),
                record.writing_accuracy as f64,
                record.reading_accuracy as f64,
                record.combined_accuracy as f64,
                i32::from(record.passed),
                record.item_count as i64,
            ],
        )
        .map_err(|e| StorageError::Backend(e.to_string()))?;
        if let Some(stage) = unlocked_stage {
            tx.execute(
                "INSERT OR IGNORE INTO exam_unlocks (stage) VALUES (?1)",
                params![stage.code()],
            )
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        }
        tx.commit()
            .map_err(|e| StorageError::Backend(e.to_string()))
    }

    fn load_exam_records(&self) -> Result<Vec<ExamAttemptRecord>, StorageError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT stage, attempted_at, writing_accuracy, reading_accuracy, combined_accuracy, passed, item_count
                 FROM exam_attempts ORDER BY id ASC",
            )
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, f64>(2)?,
                    r.get::<_, f64>(3)?,
                    r.get::<_, f64>(4)?,
                    r.get::<_, i32>(5)?,
                    r.get::<_, i64>(6)?,
                ))
            })
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        let mut out = Vec::new();
        for row in rows {
            let (stage_s, dt_s, w_acc, r_acc, c_acc, passed, count) =
                row.map_err(|e| StorageError::Backend(e.to_string()))?;
            let Some(stage) = CurriculumStage::from_code(&stage_s) else {
                continue;
            };
            out.push(ExamAttemptRecord {
                stage,
                attempted_at: parse_dt(&dt_s)?,
                writing_accuracy: w_acc as f32,
                reading_accuracy: r_acc as f32,
                combined_accuracy: c_acc as f32,
                passed: passed != 0,
                item_count: count as usize,
            });
        }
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
            .and_then(|_| tx.execute("DELETE FROM exam_attempts", []))
            .and_then(|_| tx.execute("DELETE FROM exam_unlocks", []))
            .map_err(|e| StorageError::Backend(e.to_string()))?;

        if let Some(plan) = &backup.plan {
            let raw = serde_json::to_string(plan)?;
            tx.execute(
                "INSERT INTO kv_meta (key, value) VALUES ('certification_plan', ?1)",
                params![raw],
            )
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        }
        tx.execute(
            "INSERT INTO kv_meta (key, value) VALUES ('theme_mode', ?1)",
            params![backup.theme.attr()],
        )
        .map_err(|e| StorageError::Backend(e.to_string()))?;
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
        for rec in &backup.exam_records {
            tx.execute(
                "INSERT INTO exam_attempts (stage, attempted_at, writing_accuracy, reading_accuracy, combined_accuracy, passed, item_count)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    rec.stage.code(),
                    rec.attempted_at.to_rfc3339(),
                    rec.writing_accuracy as f64,
                    rec.reading_accuracy as f64,
                    rec.combined_accuracy as f64,
                    i32::from(rec.passed),
                    rec.item_count as i64,
                ],
            )
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        }
        for stage in &backup.exam_unlocked_stages {
            tx.execute(
                "INSERT OR IGNORE INTO exam_unlocks (stage) VALUES (?1)",
                params![stage.code()],
            )
            .map_err(|e| StorageError::Backend(e.to_string()))?;
        }
        tx.commit()
            .map_err(|e| StorageError::Backend(e.to_string()))
    }
}
