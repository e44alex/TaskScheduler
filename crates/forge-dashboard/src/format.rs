use std::fmt::Display;

use chrono::{
    DateTime,
    TimeZone,
    Utc,
};

const SHORT_ID_LENGTH: usize = 8;
const MINUTE: u64 = 60;
const HOUR: u64 = 60 * MINUTE;
const DAY: u64 = 24 * HOUR;

/// The end of the id: UUIDv7 ids start with a timestamp, so neighbours share their first digits.
pub fn short_id(id: &str) -> String {
    let start = id.len().saturating_sub(SHORT_ID_LENGTH);
    format!("…{}", &id[start..])
}

pub fn relative_time(at: DateTime<Utc>, now: DateTime<Utc>) -> String {
    let seconds = (at - now).num_seconds();
    let distance = seconds.unsigned_abs();
    let amount = match distance {
        ..MINUTE => return "now".to_string(),
        MINUTE..HOUR => format!("{} min", distance / MINUTE),
        HOUR..DAY => format!("{} h", distance / HOUR),
        DAY.. => format!("{} d", distance / DAY),
    };

    if seconds > 0 {
        format!("in {amount}")
    } else {
        format!("{amount} ago")
    }
}

pub fn clock_time<Tz: TimeZone>(at: &DateTime<Tz>) -> String
where
    Tz::Offset: Display,
{
    at.format("%H:%M:%S").to_string()
}

pub fn date_time<Tz: TimeZone>(at: &DateTime<Tz>) -> String
where
    Tz::Offset: Display,
{
    at.format("%-d %b %Y, %H:%M:%S").to_string()
}

#[cfg(test)]
mod tests {
    use chrono::{
        DateTime,
        Duration,
        TimeZone,
        Utc,
    };

    use super::{
        clock_time,
        date_time,
        relative_time,
        short_id,
    };

    fn at(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(year, month, day, hour, minute, second)
            .single()
            .expect("valid time")
    }

    #[test]
    fn short_id_is_the_end_of_the_id() {
        assert_eq!(
            short_id("0192f0c4-7d1e-7a52-b1c3-5e0d9c41a3f1"),
            "…9c41a3f1"
        );
    }

    #[test]
    fn relative_time_uses_the_largest_whole_unit() {
        let now = at(2026, 12, 30, 12, 0, 0);
        let expected = [
            (Duration::seconds(-59), "now"),
            (Duration::seconds(59), "now"),
            (Duration::minutes(-2), "2 min ago"),
            (Duration::seconds(-(59 * 60 + 59)), "59 min ago"),
            (Duration::hours(1), "in 1 h"),
            (Duration::hours(-25), "1 d ago"),
        ];

        for (offset, text) in expected {
            assert_eq!(relative_time(now + offset, now), text, "{offset}");
        }
    }

    #[test]
    fn clock_time_shows_hours_minutes_and_seconds() {
        assert_eq!(clock_time(&at(2026, 12, 30, 12, 3, 5)), "12:03:05");
    }

    #[test]
    fn date_time_shows_day_without_leading_zero() {
        assert_eq!(
            date_time(&at(2026, 12, 30, 12, 1, 2)),
            "30 Dec 2026, 12:01:02"
        );
        assert_eq!(date_time(&at(2027, 1, 5, 9, 0, 0)), "5 Jan 2027, 09:00:00");
    }
}
