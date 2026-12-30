//! Offline local practice reminder configuration and casual cheering copy.

use crate::model::JlptLevel;
use serde::{Deserialize, Serialize};

pub const MAX_REMINDER_SLOTS: usize = 8;
pub const ALL_WEEKDAYS_MASK: u8 = 0b111_1111;

/// Casual, friendly, zero-guilt cheering messages rotated through local notifications.
pub const CHEERING_MESSAGES: &[(&str, &str)] = &[
    ("Hey! Quick Japanese check-in", "Five relaxed minutes keeps your kanji fresh. You've got this!"),
    ("Time for a tiny win", "One quick Benkyou round right now beats cramming later. Let's go!"),
    ("頑張って! You're doing great", "Pop in for a few strokes or a fast reading drill."),
    ("Friendly Benkyou nudge", "Your future self is going to love you for practicing today!"),
    ("Ready for a warm-up?", "Even 3 cards count as real progress. Hop in whenever you're ready."),
    ("Little by little, every day", "A short session keeps kana and kanji feeling effortless."),
    ("Quick brain stretch?", "Swap two minutes of scrolling for a couple of crisp kanji reps."),
    ("Let's keep the groove going", "Jump in for a chill practice round — no pressure, just momentum!"),
    ("Nice day to read a little Japanese", "Open Benkyou and knock out a few easy wins."),
    ("Just cheering you on!", "Every single card you review sticks a little deeper. Try a few now!"),
    ("Coffee break = kanji break?", "Take a breath and breeze through a quick Benkyou set."),
    ("Small steps add up fast", "You're closer than you think — come flex those reading skills!"),
    ("Hey, future JLPT champ", "Drop in for a quick stroke or two and keep things moving."),
    ("Quick high-five from Benkyou", "Open the app and see what clicks even faster today!"),
    ("Easy practice check-in", "No perfection needed — just show up and enjoy a few words."),
    ("Let's brush up!", "A few minutes of recall now locks yesterday's words in place."),
    ("You've got this!", "Slide into a short practice round and rack up some clean recalls."),
    ("Keep it light, keep it steady", "One brisk session in Benkyou and you're golden for now!"),
];

/// A single recurring local reminder time and weekday bitmask (`bit 0 = Mon .. bit 6 = Sun`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReminderSlot {
    pub id: u32,
    pub hour: u8,
    pub minute: u8,
    pub weekdays_mask: u8,
}

impl ReminderSlot {
    pub fn new(id: u32, hour: u8, minute: u8, weekdays_mask: u8) -> Self {
        let mask = weekdays_mask & ALL_WEEKDAYS_MASK;
        Self {
            id,
            hour: hour.min(23),
            minute: minute.min(59),
            weekdays_mask: if mask == 0 { ALL_WEEKDAYS_MASK } else { mask },
        }
    }

    pub fn is_day_enabled(&self, day_idx: usize) -> bool {
        if day_idx > 6 {
            return false;
        }
        (self.weekdays_mask & (1u8 << day_idx)) != 0
    }

    /// Toggles a weekday bit (`0 = Mon .. 6 = Sun`), keeping at least one day enabled.
    pub fn toggle_day(&mut self, day_idx: usize) {
        if day_idx > 6 {
            return;
        }
        let bit = 1u8 << day_idx;
        let next = self.weekdays_mask ^ bit;
        if (next & ALL_WEEKDAYS_MASK) != 0 {
            self.weekdays_mask = next & ALL_WEEKDAYS_MASK;
        }
    }

    pub fn format_hhmm(&self) -> String {
        format!("{:02}:{:02}", self.hour.min(23), self.minute.min(59))
    }
}

/// Persisted offline reminder preferences (no skip-if-practiced toggle; slots can be removed anytime).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReminderSettings {
    pub enabled: bool,
    pub slots: Vec<ReminderSlot>,
}

impl Default for ReminderSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            slots: vec![ReminderSlot::new(1, 19, 30, ALL_WEEKDAYS_MASK)],
        }
    }
}

impl ReminderSettings {
    pub fn add_slot(&mut self, hour: u8, minute: u8, weekdays_mask: u8) -> bool {
        if self.slots.len() >= MAX_REMINDER_SLOTS {
            return false;
        }
        let next_id = self.slots.iter().map(|s| s.id).max().unwrap_or(0) + 1;
        self.slots
            .push(ReminderSlot::new(next_id, hour, minute, weekdays_mask));
        true
    }

    pub fn remove_slot(&mut self, id: u32) {
        self.slots.retain(|s| s.id != id);
    }

    pub fn update_slot_time(&mut self, id: u32, hour: u8, minute: u8) {
        if let Some(slot) = self.slots.iter_mut().find(|s| s.id == id) {
            slot.hour = hour.min(23);
            slot.minute = minute.min(59);
        }
    }

    pub fn toggle_slot_day(&mut self, id: u32, day_idx: usize) {
        if let Some(slot) = self.slots.iter_mut().find(|s| s.id == id) {
            slot.toggle_day(day_idx);
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.slots.len() > MAX_REMINDER_SLOTS {
            return Err(format!(
                "too many reminder slots ({}, max {MAX_REMINDER_SLOTS})",
                self.slots.len()
            ));
        }
        for slot in &self.slots {
            if slot.hour > 23 || slot.minute > 59 {
                return Err(format!(
                    "invalid reminder time {:02}:{:02}",
                    slot.hour, slot.minute
                ));
            }
            if (slot.weekdays_mask & ALL_WEEKDAYS_MASK) == 0 {
                return Err(format!(
                    "reminder slot {} has no enabled weekdays",
                    slot.id
                ));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeReminderMessage {
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeReminderSlot {
    pub id: u32,
    pub hour: u8,
    pub minute: u8,
    pub weekdays_mask: u8,
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeReminderPayload {
    pub enabled: bool,
    pub slots: Vec<NativeReminderSlot>,
    pub messages: Vec<NativeReminderMessage>,
}

/// Builds the JSON-serializable local notification schedule sent to Android/iOS native schedulers.
/// When an exam date is set (`exam_days_left > 0`), mixes 3 friendly countdown messages into the pool.
pub fn build_native_reminder_payload(
    settings: &ReminderSettings,
    active_level: JlptLevel,
    exam_days_left: Option<i64>,
) -> NativeReminderPayload {
    let mut messages: Vec<NativeReminderMessage> = CHEERING_MESSAGES
        .iter()
        .map(|(title, body)| NativeReminderMessage {
            title: (*title).to_string(),
            body: (*body).to_string(),
        })
        .collect();

    if let Some(days) = exam_days_left.filter(|&d| d > 0) {
        let day_word = if days == 1 { "day" } else { "days" };
        messages.insert(
            0,
            NativeReminderMessage {
                title: format!("{days} {day_word} until {active_level}!"),
                body: format!(
                    "{days} {day_word} to go — quick 5-minute warm-up? You've totally got this!"
                ),
            },
        );
        messages.insert(
            3.min(messages.len()),
            NativeReminderMessage {
                title: format!("Countdown check-in · {days}d left"),
                body: "Steady reps beat last-minute cramming. Drop in for a chill Benkyou round!"
                    .to_string(),
            },
        );
        messages.insert(
            7.min(messages.len()),
            NativeReminderMessage {
                title: format!("Cheering you on for {active_level}"),
                body: format!(
                    "{days} {day_word} left — a few crisp kanji and reading drills go a long way."
                ),
            },
        );
    }

    let slots = settings
        .slots
        .iter()
        .enumerate()
        .map(|(idx, slot)| {
            let msg = &messages[idx % messages.len()];
            NativeReminderSlot {
                id: slot.id,
                hour: slot.hour.min(23),
                minute: slot.minute.min(59),
                weekdays_mask: slot.weekdays_mask & ALL_WEEKDAYS_MASK,
                title: msg.title.clone(),
                body: msg.body.clone(),
            }
        })
        .collect();

    NativeReminderPayload {
        enabled: settings.enabled && !settings.slots.is_empty(),
        slots,
        messages,
    }
}
