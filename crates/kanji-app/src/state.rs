use crate::platform;
use chrono::{Duration, NaiveDate, Utc};
use dioxus::prelude::*;
use kanji_core::{
    active_unlocked_level, build_native_reminder_payload, build_word_of_day_pool,
    AdaptiveProfile, AppPreferences, BackupSnapshot, CardKey, CardProgress, CertificationPlan,
    CurriculumCache, CurriculumManifest, CurriculumStage, DailySessionPlan, ItemId, JlptLevel,
    ProgressSnapshot, ReminderSettings, ReviewRating, SkillTrack, SrsEngine, StudyItem, UpdateInfo,
    UserStore,
};
use std::cell::RefCell;
use std::rc::Rc;

const MAX_ROUTE_HISTORY: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnboardingStep {
    Privacy,
    Reminders,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppRoute {
    Onboarding {
        step: OnboardingStep,
    },
    Dashboard,
    Levels,
    Settings,
    /// Mandatory first-encounter Learn walkthrough (Trace -> Recall).
    Learn {
        item_id: ItemId,
        in_session: bool,
    },
    /// Active adaptive Practice session (or a single-item drill).
    Practice {
        single_item: Option<(ItemId, SkillTrack)>,
    },
    /// Endless offline verb & adjective conjugation drill scoped to unlocked JLPT levels.
    Conjugation,
    /// Offline JLPT N5-N1 reading comprehension mini-passages with post-answer tap-to-gloss.
    Reading,
}

impl AppRoute {
    pub fn is_focus_mode(&self) -> bool {
        matches!(
            self,
            AppRoute::Onboarding { .. }
                | AppRoute::Learn { .. }
                | AppRoute::Practice { .. }
                | AppRoute::Conjugation
                | AppRoute::Reading
        )
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct AppState {
    pub manifest: Signal<Option<CurriculumManifest>>,
    pub cache: Signal<CurriculumCache>,
    pub load_error: Signal<Option<String>>,
    pub loading_level: Signal<Option<JlptLevel>>,
    pub snapshot: Signal<ProgressSnapshot>,
    /// Silent background timing & fluency profile (never displayed as a plan).
    pub adaptive: Signal<AdaptiveProfile>,
    pub plan: Signal<Option<CertificationPlan>>,
    pub reminders: Signal<ReminderSettings>,
    pub preferences: Signal<AppPreferences>,
    pub route: Signal<AppRoute>,
    pub route_history: Signal<Vec<AppRoute>>,
    pub selected_level: Signal<JlptLevel>,
    pub active_session: Signal<Option<DailySessionPlan>>,
    pub session_index: Signal<usize>,
    pub status_banner: Signal<Option<(String, bool)>>, // (message, is_error)
    pub available_update: Signal<Option<UpdateInfo>>,
    pub update_dismissed: Signal<bool>,
    pub update_check_busy: Signal<bool>,
    pub store: Signal<Rc<RefCell<Box<dyn UserStore>>>>,
}

impl AppState {
    pub fn init() -> Self {
        let mut store_box = platform::open_user_store();
        let initial_snapshot = store_box.load_snapshot().unwrap_or_default();
        let initial_adaptive = store_box.load_adaptive_profile().unwrap_or_default();
        let initial_plan = store_box.load_plan().unwrap_or(None);
        let initial_reminders = store_box.load_reminders().unwrap_or_default();
        let mut initial_prefs = store_box.load_preferences().unwrap_or_default();

        // Silently skip first-boot onboarding for returning users upgrading from older builds.
        if !initial_prefs.onboarding_completed
            && (!initial_snapshot.cards.is_empty()
                || initial_reminders.enabled
                || initial_plan.is_some())
        {
            initial_prefs.onboarding_completed = true;
            let _ = store_box.save_preferences(&initial_prefs);
        }

        let initial_route = if initial_prefs.onboarding_completed {
            AppRoute::Dashboard
        } else {
            AppRoute::Onboarding {
                step: OnboardingStep::Privacy,
            }
        };

        Self {
            manifest: use_signal(|| None),
            cache: use_signal(CurriculumCache::default),
            load_error: use_signal(|| None),
            loading_level: use_signal(|| None),
            snapshot: use_signal(|| initial_snapshot),
            adaptive: use_signal(|| initial_adaptive),
            plan: use_signal(|| initial_plan),
            reminders: use_signal(|| initial_reminders),
            preferences: use_signal(|| initial_prefs),
            route: use_signal(|| initial_route),
            route_history: use_signal(Vec::new),
            selected_level: use_signal(|| JlptLevel::N5),
            active_session: use_signal(|| None),
            session_index: use_signal(|| 0),
            status_banner: use_signal(|| None),
            available_update: use_signal(|| None),
            update_dismissed: use_signal(|| false),
            update_check_busy: use_signal(|| false),
            store: use_signal(|| Rc::new(RefCell::new(store_box))),
        }
    }

    pub fn navigate_to(&mut self, next: AppRoute) {
        let current = self.route.read().clone();
        if current == next {
            return;
        }
        {
            let mut history = self.route_history.write();
            if history.last() != Some(&current) {
                if history.len() >= MAX_ROUTE_HISTORY {
                    history.remove(0);
                }
                history.push(current);
            }
        }
        self.route.set(next);
    }

    pub fn replace_route(&mut self, next: AppRoute) {
        self.route.set(next);
    }

    pub fn reset_to(&mut self, root: AppRoute) {
        self.route_history.write().clear();
        self.active_session.set(None);
        self.route.set(root);
    }

    pub fn navigate_tab(&mut self, tab: AppRoute) {
        match tab {
            AppRoute::Dashboard => self.reset_to(AppRoute::Dashboard),
            AppRoute::Levels | AppRoute::Settings => {
                let current = self.route.read().clone();
                if current == tab {
                    return;
                }
                {
                    let mut history = self.route_history.write();
                    history.retain(|r| r != &tab);
                    if history.is_empty() {
                        history.push(AppRoute::Dashboard);
                    } else if current != AppRoute::Dashboard && history.last() != Some(&current) {
                        if history.len() >= MAX_ROUTE_HISTORY {
                            history.remove(0);
                        }
                        history.push(current);
                    }
                }
                self.active_session.set(None);
                self.route.set(tab);
            }
            other => self.navigate_to(other),
        }
    }

    #[cfg(target_os = "android")]
    pub fn can_go_back(&self) -> bool {
        let current = self.route.read().clone();
        match current {
            AppRoute::Onboarding {
                step: OnboardingStep::Privacy,
            } => false,
            AppRoute::Onboarding {
                step: OnboardingStep::Reminders,
            } => true,
            AppRoute::Dashboard => !self.route_history.read().is_empty(),
            _ => true,
        }
    }

    pub fn go_back(&mut self) -> bool {
        let current = self.route.read().clone();
        match current {
            AppRoute::Onboarding {
                step: OnboardingStep::Privacy,
            } => return false,
            AppRoute::Onboarding {
                step: OnboardingStep::Reminders,
            } => {
                self.route_history.write().clear();
                self.route.set(AppRoute::Onboarding {
                    step: OnboardingStep::Privacy,
                });
                return true;
            }
            _ => {}
        }

        if current.is_focus_mode() {
            self.active_session.set(None);
        }

        let popped = self.route_history.write().pop();
        if let Some(prev) = popped {
            if matches!(prev, AppRoute::Levels) {
                let lvl = *self.selected_level.read();
                self.ensure_pack_async(lvl);
            }
            self.route.set(prev);
            true
        } else if current != AppRoute::Dashboard {
            self.route.set(AppRoute::Dashboard);
            true
        } else {
            false
        }
    }

    pub fn set_banner(&mut self, msg: impl Into<String>, is_error: bool) {
        self.status_banner.set(Some((msg.into(), is_error)));
    }

    pub fn clear_banner(&mut self) {
        self.status_banner.set(None);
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

    /// Marks an item as having completed the Learn walkthrough and schedules its
    /// Writing (if applicable) and ContextReading cards for immediate FSRS review.
    pub fn complete_learn(&mut self, item: &StudyItem) {
        let now = Utc::now();
        let mut to_upsert = Vec::with_capacity(2);
        let p_key = CardKey::new(item.id, item.primary_track());
        if !self.snapshot.read().cards.contains_key(&p_key) {
            to_upsert.push(CardProgress::newly_learned(p_key, now));
        }
        if item.has_writing_track() {
            let w_key = CardKey::new(item.id, SkillTrack::Writing);
            if !self.snapshot.read().cards.contains_key(&w_key) {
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

    /// Completes the Learn walkthrough and marks the Writing track "good to go",
    /// immediately graduating future writing reviews to zero-assistance BlankRecall while
    /// feeding the recall duration silently into the on-device adaptive engine.
    pub fn complete_learn_good_to_go(&mut self, item: &StudyItem, duration_ms: u32) {
        self.complete_learn(item);
        if item.has_writing_track() {
            self.submit_review_timed(
                item.id,
                item.stage,
                SkillTrack::Writing,
                item.stroke_count,
                ReviewRating::Good,
                0,
                duration_ms,
            );
        }
    }

    /// Counts currently due FSRS review cards across all learned items.
    pub fn today_due_count(&self) -> usize {
        let now = Utc::now();
        self.snapshot
            .read()
            .cards
            .values()
            .filter(|c| c.is_due(now))
            .count()
    }

    /// Records a single timed FSRS review locally and updates the silent adaptive profile.
    #[allow(clippy::too_many_arguments)]
    pub fn submit_review_timed(
        &mut self,
        item_id: ItemId,
        stage: CurriculumStage,
        track: SkillTrack,
        stroke_count: u8,
        rating: ReviewRating,
        mistakes: u32,
        duration_ms: u32,
    ) {
        let now = Utc::now();
        let effective = self.adaptive.read().effective_rating(
            stage,
            track,
            duration_ms,
            stroke_count,
            mistakes,
            rating,
        );
        let engine = SrsEngine::default();
        let key = CardKey::new(item_id, track);
        let existing = self
            .snapshot
            .read()
            .cards
            .get(&key)
            .cloned()
            .unwrap_or_else(|| CardProgress::newly_learned(key, now));
        let (updated, log) = engine.review_timed(&existing, effective, mistakes, duration_ms, now);

        let mut next_adaptive = self.adaptive.read().clone();
        next_adaptive.record_attempt(stage, track, duration_ms, stroke_count, mistakes, rating);
        if mistakes > 0 || rating == ReviewRating::Again {
            if let Some(manifest) = self.manifest.read().as_ref() {
                let snap = self.snapshot.read();
                next_adaptive.queue_confusable_twins(manifest, &snap, item_id);
            }
        } else {
            next_adaptive.clear_confusable_item(item_id);
        }

        let prev_level = self.manifest.read().as_ref().map(|m| {
            let snap = self.snapshot.read();
            active_unlocked_level(m, &snap, now)
        });

        let store_rc = self.store.read().clone();
        {
            let mut st = store_rc.borrow_mut();
            if let Err(e) = st.upsert_card(&updated) {
                self.set_banner(format!("Failed to persist review: {e}"), true);
                return;
            }
            let _ = st.append_review_log(&log);
            let _ = st.save_adaptive_profile(&next_adaptive);
        }
        self.snapshot.write().cards.insert(key, updated);
        self.adaptive.set(next_adaptive);

        let next_level = self.manifest.read().as_ref().map(|m| {
            let snap = self.snapshot.read();
            active_unlocked_level(m, &snap, now)
        });
        if prev_level != next_level {
            self.sync_widget_pool();
            self.sync_native_reminders();
        }
    }

    /// Feeds offline conjugation, transitivity, or keigo drill timing & accuracy
    /// silently into the local adaptive profile and per-form weakness map.
    pub fn record_conjugation_attempt(
        &mut self,
        stage: CurriculumStage,
        duration_ms: u32,
        correct: bool,
        form_code: Option<&str>,
    ) {
        let rating = if correct {
            ReviewRating::Good
        } else {
            ReviewRating::Again
        };
        let mistakes = u32::from(!correct);
        let mut next_adaptive = self.adaptive.read().clone();
        next_adaptive.record_attempt(stage, SkillTrack::Grammar, duration_ms, 1, mistakes, rating);
        if let Some(code) = form_code {
            next_adaptive.record_conjugation_form_outcome(code, correct);
        }
        let store_rc = self.store.read().clone();
        let _ = store_rc.borrow_mut().save_adaptive_profile(&next_adaptive);
        self.adaptive.set(next_adaptive);
    }

    /// Records reading comprehension speed (`ms/char`) and accuracy silently on-device.
    pub fn record_reading_attempt(
        &mut self,
        stage: CurriculumStage,
        duration_ms: u32,
        char_count: usize,
        correct: bool,
    ) {
        let mut next_adaptive = self.adaptive.read().clone();
        next_adaptive.record_reading_attempt(stage, duration_ms, char_count, correct);
        let store_rc = self.store.read().clone();
        let _ = store_rc.borrow_mut().save_adaptive_profile(&next_adaptive);
        self.adaptive.set(next_adaptive);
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
        let mut prefs = snap.preferences.clone();
        if !prefs.onboarding_completed
            && (!snap.cards.is_empty() || snap.reminders.enabled || snap.plan.is_some())
        {
            prefs.onboarding_completed = true;
        }
        let mut normalized = snap.clone();
        normalized.preferences = prefs.clone();

        self.store
            .read()
            .borrow_mut()
            .import_backup(&normalized)
            .map_err(|e| e.to_string())?;

        let new_snapshot = self
            .store
            .read()
            .borrow()
            .load_snapshot()
            .map_err(|e| e.to_string())?;
        self.adaptive.set(normalized.adaptive_profile);
        self.plan.set(normalized.plan);
        self.reminders.set(normalized.reminders);
        self.preferences.set(prefs);
        self.snapshot.set(new_snapshot);
        self.sync_widget_pool();
        self.sync_native_reminders();
        self.reset_to(AppRoute::Dashboard);
        Ok(())
    }

    pub fn update_exam_date(&mut self, date: Option<NaiveDate>) -> Result<(), String> {
        let store_rc = self.store.read().clone();
        match date {
            Some(target_date) => {
                let now = Utc::now();
                let active_level = self
                    .manifest
                    .read()
                    .as_ref()
                    .map(|m| active_unlocked_level(m, &self.snapshot.read(), now))
                    .unwrap_or(JlptLevel::N5);
                let mut next_plan = self
                    .plan
                    .read()
                    .clone()
                    .unwrap_or_else(|| CertificationPlan::new(active_level, target_date, now));
                next_plan.target_date = target_date;
                next_plan.target_level = active_level;
                store_rc
                    .borrow_mut()
                    .save_plan(&next_plan)
                    .map_err(|e| e.to_string())?;
                self.plan.set(Some(next_plan));
            }
            None => {
                store_rc
                    .borrow_mut()
                    .clear_plan()
                    .map_err(|e| e.to_string())?;
                self.plan.set(None);
            }
        }
        self.sync_native_reminders();
        Ok(())
    }

    pub fn save_reminders(&mut self, settings: ReminderSettings) -> Result<(), String> {
        settings.validate()?;
        let store_rc = self.store.read().clone();
        store_rc
            .borrow_mut()
            .save_reminders(&settings)
            .map_err(|e| e.to_string())?;
        self.reminders.set(settings);
        self.sync_native_reminders();
        Ok(())
    }

    pub fn save_preferences(&mut self, prefs: AppPreferences) -> Result<(), String> {
        let store_rc = self.store.read().clone();
        store_rc
            .borrow_mut()
            .save_preferences(&prefs)
            .map_err(|e| e.to_string())?;
        self.preferences.set(prefs);
        Ok(())
    }

    pub fn set_auto_check_updates(&mut self, enabled: bool) -> Result<(), String> {
        let mut next = self.preferences.read().clone();
        next.auto_check_updates = enabled;
        self.save_preferences(next)
    }

    pub fn complete_onboarding(&mut self, reminders: ReminderSettings) -> Result<(), String> {
        reminders.validate()?;
        let mut next_prefs = self.preferences.read().clone();
        next_prefs.onboarding_completed = true;

        self.save_reminders(reminders)?;
        self.save_preferences(next_prefs)?;
        self.sync_widget_pool();
        self.reset_to(AppRoute::Dashboard);
        Ok(())
    }

    pub fn sync_native_reminders(&self) {
        let now = Utc::now();
        let active_level = self
            .manifest
            .read()
            .as_ref()
            .map(|m| active_unlocked_level(m, &self.snapshot.read(), now))
            .unwrap_or(JlptLevel::N5);
        let exam_days_left = self
            .plan
            .read()
            .as_ref()
            .map(|p| (p.target_date - now.date_naive()).num_days());
        let payload =
            build_native_reminder_payload(&self.reminders.read(), active_level, exam_days_left);
        platform::sync_native_reminders(&payload);
    }

    pub fn sync_widget_pool(&self) {
        let Some(manifest) = self.manifest.read().clone() else {
            return;
        };
        let snapshot = self.snapshot.read().clone();
        let pool = build_word_of_day_pool(&manifest, &snapshot, Utc::now(), 240);
        platform::sync_native_widget_pool(&pool);
    }

    /// Jumps straight to a specific word's Learn or Practice view (used by Word of the Day widget & card).
    pub fn open_word_item(&mut self, item_id: ItemId) {
        let entry_opt = self
            .manifest
            .read()
            .as_ref()
            .and_then(|m| m.entry_by_id(item_id).cloned());
        let Some(entry) = entry_opt else {
            self.reset_to(AppRoute::Dashboard);
            return;
        };
        self.ensure_pack_async(entry.stage.level());
        self.active_session.set(None);

        let now = Utc::now();
        let target_route = {
            let snap = self.snapshot.read();
            let primary_key = CardKey::new(item_id, entry.primary_track());
            let writing_key = CardKey::new(item_id, SkillTrack::Writing);
            let has_primary = snap.cards.contains_key(&primary_key);
            let has_writing = snap.cards.contains_key(&writing_key);
            if has_writing && snap.cards.get(&writing_key).is_some_and(|c| c.is_due(now)) {
                AppRoute::Practice {
                    single_item: Some((item_id, SkillTrack::Writing)),
                }
            } else if has_primary {
                AppRoute::Practice {
                    single_item: Some((item_id, entry.primary_track())),
                }
            } else if has_writing {
                AppRoute::Practice {
                    single_item: Some((item_id, SkillTrack::Writing)),
                }
            } else {
                AppRoute::Learn {
                    item_id,
                    in_session: false,
                }
            }
        };
        self.navigate_to(target_route);
    }
}
