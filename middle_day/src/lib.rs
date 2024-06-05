extern crate chrono;

use chrono::{Datelike, NaiveDate, Weekday as wd};

pub fn middle_day(year: i32) -> Option<wd> {
    if year < 1 {
        return None;
    }
    let d = NaiveDate::from_ymd_opt(year, 12, 31)?;
    
    if d.ordinal() == 366 {
        return None;
    }

    let middle_date = NaiveDate::from_yo_opt(year, 183)?;

    Some(middle_date.weekday() as wd)
}