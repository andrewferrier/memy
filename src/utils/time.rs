use jiff::{Timestamp, civil::Date, civil::DateTime, tz::TimeZone};
use std::time::{SystemTime, UNIX_EPOCH};

use super::types::UnixTimestamp;
use super::types::UnixTimestampHours;

#[allow(
    clippy::cast_possible_wrap,
    reason = "Value is never going to be large enough in practice that it can't be cast"
)]
#[must_use]
pub fn get_timestamp_now() -> UnixTimestamp {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Time went backwards")
        .as_secs() as UnixTimestamp
}

#[must_use]
pub fn get_datetime_local(timestamp: UnixTimestamp) -> jiff::ZonedDateTime {
    Timestamp::from_second(timestamp)
        .expect("valid timestamp")
        .to_zoned_datetime(TimeZone::system())
}

#[must_use]
pub fn get_iso8601(timestamp: UnixTimestamp) -> String {
    get_datetime_local(timestamp).timestamp().to_string()
}

#[must_use]
pub fn timestamp_age_hours(now: UnixTimestamp, timestamp: UnixTimestamp) -> UnixTimestampHours {
    let age_seconds = now - timestamp;
    age_seconds as f64 / 3600.0
}

pub fn parse_newer_than(input: &str) -> Result<UnixTimestamp, Box<dyn core::error::Error>> {
    if let Ok(duration) = awhile::parse_duration(input) {
        let now = get_timestamp_now();
        let cutoff = now - duration.as_secs().cast_signed() as UnixTimestamp;
        return Ok(cutoff);
    }

    // ISO-8601 datetime
    if let Ok(datetime) = input.parse::<Timestamp>() {
        return Ok(datetime.as_second());
    }

    if let Ok(date) = input.parse::<Date>() {
        let datetime = date.at(0, 0, 0, 0);
        let local_datetime = datetime.to_zoned_datetime(TimeZone::system())?;
        return Ok(local_datetime.timestamp().as_second());
    }

    // ISO-8601 datetime without timezone
    if let Ok(datetime) = input.parse::<DateTime>() {
        let local_datetime = datetime.to_zoned_datetime(TimeZone::system())?;
        return Ok(local_datetime.timestamp().as_second());
    }

    Err(format!("Unable to parse '{input}' as a duration or date/time").into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::Timestamp;
    use proptest::prelude::*;

    #[test]
    fn test_parse_newer_than_humantime_hour() {
        let now = get_timestamp_now();
        let cutoff = parse_newer_than("1h").expect("'1h' should parse");
        let diff = now - cutoff;
        assert!(
            (3598..=3602).contains(&diff),
            "expected diff ~3600, got {diff}"
        );
    }

    #[test]
    fn test_parse_newer_than_humantime_days() {
        let now = get_timestamp_now();
        let cutoff = parse_newer_than("2days").expect("'2days' should parse");
        let expected = 2 * 86400_i64;
        let diff = now - cutoff;
        assert!(
            diff >= expected - 2 && diff <= expected + 2,
            "expected diff ~{expected}, got {diff}"
        );
    }

    #[test]
    fn test_parse_newer_than_iso8601_datetime() {
        let cutoff =
            parse_newer_than("2025-01-01T00:00:00Z").expect("ISO 8601 datetime should parse");
        assert_eq!(
            cutoff, 1_735_689_600,
            "unexpected epoch for 2025-01-01T00:00:00Z"
        );
    }

    #[test]
    fn test_parse_newer_than_date_only() {
        let result = parse_newer_than("2025-06-15");
        assert!(
            result.is_ok(),
            "date-only '2025-06-15' should parse, got {result:?}"
        );
    }

    #[test]
    fn test_parse_newer_than_datetime_no_timezone() {
        let result = parse_newer_than("2025-06-15T10:30:00");
        assert!(
            result.is_ok(),
            "datetime without timezone should parse, got {result:?}"
        );
    }

    #[test]
    fn test_parse_newer_than_invalid_returns_error() {
        assert!(parse_newer_than("not-a-date").is_err());
        assert!(parse_newer_than("yesterday").is_err());
        assert!(parse_newer_than("").is_err());
    }

    proptest! {
        #[test]
        fn round_trip_timestamp_serialization(timestamp in 0..=253_402_207_200_i64) {
            let iso8601 = get_iso8601(timestamp);
            let parsed_datetime = iso8601.parse::<Timestamp>().unwrap_or_else(|_| panic!("Failed to parse ISO8601 string {iso8601}"));
            let round_trip_timestamp = parsed_datetime.as_second();

            prop_assert_eq!(timestamp, round_trip_timestamp);
        }
    }
}
