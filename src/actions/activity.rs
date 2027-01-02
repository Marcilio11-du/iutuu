use std::collections::{HashMap, HashSet};

use laravel::model::{create, update};
use laravel::time::{Dates, ToSpan, civil::Date};
use serde::Serialize;

use crate::models::{Activity, User};

const TIMEZONE: &str = "Africa/Luanda";

fn current_date() -> laravel::Result<Date> {
    Ok(laravel::now().in_tz(TIMEZONE)?.date())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Streak {
    pub current: u32,
    pub best: u32,
    pub today_done: bool,
    pub week_days: [bool; 7],
}

#[derive(Serialize)]
pub struct ActivityDay {
    pub date: Date,
    pub minutes: i64,
}

#[derive(Serialize)]
pub struct ActivitySummary {
    pub streak: Streak,
    pub activity: Vec<ActivityDay>,
}

pub async fn record(user: &User, seconds: i64) -> laravel::Result<()> {
    record_on(user, current_date()?, seconds).await
}

pub async fn record_on(user: &User, date: Date, seconds: i64) -> laravel::Result<()> {
    if seconds <= 0 {
        return Ok(());
    }

    let existing = Activity::first_where(Activity::user_id.eq(user.id) & Activity::date.eq(date)).await?;
    if let Some(mut activity) = existing {
        update!(activity {
            seconds: activity.seconds + seconds,
        })
        .await?;
    } else {
        create!(Activity {
            user: user,
            date: date,
            seconds: seconds,
        })
        .await?;
    }

    Ok(())
}

pub async fn summary(user_id: u64) -> laravel::Result<ActivitySummary> {
    let activities = Activity::query().filter(Activity::user_id.eq(user_id)).get().await?;
    let by_date: HashMap<Date, i64> = activities
        .into_iter()
        .filter(|activity| activity.seconds > 0)
        .map(|activity| (activity.date, activity.seconds))
        .collect();
    let active_dates: HashSet<Date> = by_date.keys().copied().collect();

    let current_day = current_date()?;
    let today_done = active_dates.contains(&current_day);

    let mut current = 0;
    let mut cursor = if today_done {
        current_day
    } else {
        current_day.yesterday().unwrap_or(current_day)
    };
    while active_dates.contains(&cursor) {
        current += 1;
        let Some(previous) = cursor.yesterday().ok() else {
            break;
        };
        cursor = previous;
    }

    let mut sorted_dates: Vec<Date> = active_dates.into_iter().collect();
    sorted_dates.sort();
    let mut best = 0;
    let mut run = 0;
    let mut previous: Option<Date> = None;
    for date in sorted_dates {
        run = match previous {
            Some(previous) if previous.diff_in_days(&date) == 1 => run + 1,
            _ => 1,
        };
        best = best.max(run);
        previous = Some(date);
    }

    let offset = current_day.weekday().to_monday_zero_offset();
    let monday = current_day.minus(offset.days());
    let mut week_days = [false; 7];
    for (index, day) in week_days.iter_mut().enumerate() {
        *day = by_date.contains_key(&monday.plus((index as i64).days()));
    }

    let start = current_day.minus(364.days());
    let mut activity = Vec::with_capacity(365);
    for index in 0..365 {
        let date = start.plus(index.days());
        let seconds = by_date.get(&date).copied().unwrap_or(0);
        activity.push(ActivityDay {
            date,
            minutes: seconds / 60,
        });
    }

    Ok(ActivitySummary {
        streak: Streak {
            current,
            best,
            today_done,
            week_days,
        },
        activity,
    })
}
