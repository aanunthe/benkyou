use crate::platform;
use chrono::{Duration, Utc};
use dioxus::prelude::*;
use kanji_core::{
    BackupSnapshot, CardKey, CardProgress, CertificationPlan, CurriculumCache, CurriculumManifest,
    CurriculumStage, DailySessionPlan, ExamAttemptRecord, ExamGrade, ItemId, JlptLevel,
    MasteryExamSession, ProgressSnapshot, ReviewRating, SkillTrack, SrsEngine, StudyItem,
    ThemeMode, UserStore,
};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppRoute {
    Onboarding,
    Dashboard,
    Levels,
    Settings,
    /// Mandatory Learn walkthrough for an item (optionally returning into the active session).
    Learn {
        item_id: ItemId,
        in_session: bool,
    },
    /// Active Practice session (either Today's Session or a single-item drill).
    Practice {
        single_item: Option<(ItemId, SkillTrack)>,
    },
    /// Strict proctored Mastery Exam for a locked stage.
    Exam {
        stage: CurriculumStage,
    },
}

impl AppRoute {
    pub fn is_focus_mode(&self) -> bool {
        matches!(
            self,
            AppRoute::Onboarding
                | AppRoute::Learn { .. }
                | AppRoute::Practice { .. }
                | AppRoute::Exam { .. }
        )
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct AppState {
    pub manifest: Signal<Option<CurriculumManifest>>,
    pub cache: Signal<CurriculumCache>,
    pub load_error: Signal<Option<String>>,
    pub loading_level: Signal<Option<JlptLevel>>,
    pub plan: Signal<Option<CertificationPlan>>,
    pub snapshot: Signal<ProgressSnapshot>,
    pub theme: Signal<ThemeMode>,
    pub route: Signal<AppRoute>,
    pub selected_level: Signal<JlptLevel>,
    pub active_session: Signal<Option<DailySessionPlan>>,
    pub session_index: Signal<usize>,
    pub active_exam: Signal<Option<MasteryExamSession>>,
    pub last_exam_grade: Signal<Option<ExamGrade>>,
    pub status_banner: Signal<Option<(String, bool)>>, // (message, is_error)
    pub store: Signal<Rc<RefCell<Box<dyn UserStore>>>>,
}

impl AppState {
    pub fn init() -> Self {
        let store_box = platform::open_user_store();
        let initial_plan = store_box.load_plan().ok().flatten();
        let initial_theme = store_box.load_theme().unwrap_or(ThemeMode::WashiLight);
        let initial_snapshot = store_box.load_snapshot().unwrap_or_default();
        let initial_route = if initial_plan.is_some() {
            AppRoute::Dashboard
        } else {
            AppRoute::Onboarding
        };
        let initial_level = initial_plan
            .as_ref()
            .map(|p| p.target_level)
            .unwrap_or(JlptLevel::N5);

        Self {
            manifest: use_signal(|| None),
            cache: use_signal(CurriculumCache::default),
            load_error: use_signal(|| None),
            loading_level: use_signal(|| None),
            plan: use_signal(|| initial_plan),
            snapshot: use_signal(|| initial_snapshot),
            theme: use_signal(|| initial_theme),
            route: use_signal(|| initial_route),
            selected_level: use_signal(|| initial_level),
            active_session: use_signal(|| None),
            session_index: use_signal(|| 0),
            active_exam: use_signal(|| None),
            last_exam_grade: use_signal(|| None),
            status_banner: use_signal(|| None),
            store: use_signal(|| Rc::new(RefCell::new(store_box))),
        }
    }

    pub fn set_banner(&mut self, msg: impl Into<String>, is_error: bool) {
        self.status_banner.set(Some((msg.into(), is_error)));
    }

    pub fn clear_banner(&mut self) {
        self.status_banner.set(None);
    }

    pub fn toggle_theme(&mut self) {
        let next = self.theme.read().toggle();
        self.theme.set(next);
        let store_rc = self.store.read().clone();
        let _ = store_rc.borrow_mut().save_theme(next);
    }

    pub fn save_plan(&mut self, plan: CertificationPlan) {
        let store_rc = self.store.read().clone();
        if let Err(e) = store_rc.borrow_mut().save_plan(&plan) {
            self.set_banner(format!("Failed to save plan: {e}"), true);
            return;
        }
        self.plan.set(Some(plan));
    }

    pub fn ensure_pack_async(mut self, level: JlptLevel) {
        if self.cache.read().has_pack(level) {
            return;
        }
        self.loading_level.set(Some(level));
        spawn(async move {
            match platform::load_level_pack(level).await {
                Ok(pack) => {
                    self.cache.write().insert_pack(pack);
                    self.load_error.set(None);
                }
                Err(err) => {
                    self.load_error.set(Some(err));
                }
            }
            if *self.loading_level.read() == Some(level) {
                self.loading_level.set(None);
            }
        });
    }

    pub fn item_by_id(&self, id: ItemId) -> Option<StudyItem> {
        self.cache.read().item(id).cloned()
    }

    /// Marks an item as having completed the mandatory Learn walkthrough and schedules its
    /// Writing (if applicable) and ContextReading cards for immediate FSRS review.
    pub fn complete_learn(&mut self, item: &StudyItem) {
        let now = Utc::now();
        let mut to_upsert = Vec::with_capacity(2);
        let r_key = CardKey::new(item.id, SkillTrack::ContextReading);
        if !self.snapshot.read().cards.contains_key(&r_key) {
            to_upsert.push(CardProgress::newly_learned(r_key, now));
        }
        if item.has_writing_track() {
            let w_key = CardKey::new(item.id, SkillTrack::Writing);
            if !self.snapshot.read().cards.contains_key(&w_key) {
                // Space initial writing recall right after reading so both enter active practice.
                let mut wc = CardProgress::newly_learned(w_key, now);
                wc.due_at = now + Duration::seconds(1);
                to_upsert.push(wc);
            }
        }
        if !to_upsert.is_empty() {
            let store_rc = self.store.read().clone();
            if let Err(e) = store_rc.borrow_mut().upsert_cards(&to_upsert) {
                self.set_banner(format!("Failed to save progress: {e}"), true);
                return;
            }
            let mut snap = self.snapshot.write();
            for c in to_upsert {
                snap.cards.insert(c.key, c);
            }
        }
    }

    /// Records a single FSRS review for one independent skill track (`Writing` or `ContextReading`).
    pub fn submit_review(
        &mut self,
        item_id: ItemId,
        track: SkillTrack,
        rating: ReviewRating,
        mistakes: u32,
    ) {
        let now = Utc::now();
        let retention = self
            .plan
            .read()
            .as_ref()
            .map(|p| p.desired_retention)
            .unwrap_or(0.90);
        let engine = SrsEngine::new(retention);
        let key = CardKey::new(item_id, track);
        let existing = self
            .snapshot
            .read()
            .cards
            .get(&key)
            .cloned()
            .unwrap_or_else(|| CardProgress::newly_learned(key, now));
        let (updated, log) = engine.review(&existing, rating, mistakes, now);

        let store_rc = self.store.read().clone();
        {
            let mut st = store_rc.borrow_mut();
            if let Err(e) = st.upsert_card(&updated) {
                self.set_banner(format!("Failed to persist review: {e}"), true);
                return;
            }
            let _ = st.append_review_log(&log);
        }
        self.snapshot.write().cards.insert(key, updated);
    }

    /// Grades and persists a completed Mastery Exam attempt; seeds FSRS cards on strict >= 80% pass.
    pub fn finalize_exam(&mut self, exam: &MasteryExamSession) -> Option<ExamGrade> {
        let manifest = self.manifest.read().clone()?;
        let now = Utc::now();
        let grade = exam.grade(&manifest, now);
        let unlocked = if grade.record.passed {
            Some(exam.stage)
        } else {
            None
        };

        let store_rc = self.store.read().clone();
        {
            let mut st = store_rc.borrow_mut();
            if !grade.seeded_cards.is_empty() {
                if let Err(e) = st.upsert_cards(&grade.seeded_cards) {
                    self.set_banner(format!("Failed to save exam cards: {e}"), true);
                    return None;
                }
            }
            let _ = st.record_exam_attempt(&grade.record, unlocked);
        }

        let mut snap = self.snapshot.write();
        for c in &grade.seeded_cards {
            snap.cards.insert(c.key, c.clone());
        }
        if let Some(stage) = unlocked {
            snap.exam_unlocked_stages.insert(stage);
        }
        drop(snap);

        self.last_exam_grade.set(Some(grade.clone()));
        self.active_exam.set(None);
        Some(grade)
    }

    pub fn load_exam_records(&self) -> Vec<ExamAttemptRecord> {
        self.store
            .read()
            .borrow()
            .load_exam_records()
            .unwrap_or_default()
    }

    pub fn export_backup_json(&self) -> Result<String, String> {
        let snap = self
            .store
            .read()
            .borrow()
            .export_backup()
            .map_err(|e| e.to_string())?;
        snap.export_json().map_err(|e| e.to_string())
    }

    pub fn import_backup_json(&mut self, raw: &str) -> Result<(), String> {
        let snap = BackupSnapshot::import_json(raw).map_err(|e| e.to_string())?;
        self.store
            .read()
            .borrow_mut()
            .import_backup(&snap)
            .map_err(|e| e.to_string())?;

        let new_snapshot = self
            .store
            .read()
            .borrow()
            .load_snapshot()
            .map_err(|e| e.to_string())?;
        self.plan.set(snap.plan);
        self.theme.set(snap.theme);
        self.snapshot.set(new_snapshot);
        if self.plan.read().is_some() {
            self.route.set(AppRoute::Dashboard);
        }
        Ok(())
    }
}
