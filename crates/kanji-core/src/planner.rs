use crate::model::JlptLevel;
use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CertificationPlan {
    pub target_level: JlptLevel,
    pub target_date: NaiveDate,
    pub created_at: DateTime<Utc>,
    pub desired_retention: f32,
}

impl CertificationPlan {
    pub fn new(target_level: JlptLevel, target_date: NaiveDate, now: DateTime<Utc>) -> Self {
        Self {
            target_level,
            target_date,
            created_at: now,
            desired_retention: 0.90,
        }
    }
}

/// Returns the next `count` official JLPT exam dates (first Sunday of July and December).
pub fn upcoming_jlpt_dates(today: NaiveDate, count: usize) -> Vec<NaiveDate> {
    let mut out = Vec::with_capacity(count);
    let mut year = today.year();
    while out.len() < count {
        for month in [7u32, 12u32] {
            let d = first_sunday(year, month);
            if d > today {
                out.push(d);
                if out.len() == count {
                    break;
                }
            }
        }
        year += 1;
    }
    out
}

fn first_sunday(year: i32, month: u32) -> NaiveDate {
    let first = NaiveDate::from_ymd_opt(year, month, 1).expect("valid year/month");
    let offset = (7 - first.weekday().num_days_from_sunday()) % 7;
    first + Duration::days(offset as i64)
}
