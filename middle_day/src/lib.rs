use chrono::prelude::*;

pub fn middle_day(year: u32) -> Option<chrono::Weekday> {
    let d = NaiveDate::from_ymd_opt(year as i32, 12, 31)?;

    let days = d.ordinal();

    if days % 2 == 0 {
        return None;
    }

    let date = NaiveDate::from_yo_opt(year as i32, middle(days))?;

    Some(date.weekday())
}

pub fn middle(n: u32) -> u32 {
    n / 2 + 1
}