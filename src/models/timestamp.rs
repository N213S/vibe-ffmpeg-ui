use std::borrow::Cow;
use std::sync::OnceLock;

/// Formats a metadata tag value for human readability; converts ISO-8601 UTC timestamps
/// (e.g. `2016-06-06T08:03:06.000000Z`) to `YYYY-MM-DD HH:MM:SS UTC (DD/MM/YYYY HH:MM:SS UTC±H)`.
pub fn format_metadata_value(raw: &str) -> Cow<'_, str> {
    if let Some(formatted) = format_iso_utc_with_offset(raw, local_timezone_offset_minutes()) {
        Cow::Owned(formatted)
    } else {
        Cow::Borrowed(raw)
    }
}

/// Parses an ISO-8601 UTC timestamp and formats it with an optional local timezone offset in minutes.
pub fn format_iso_utc_with_offset(raw: &str, local_offset_minutes: Option<i32>) -> Option<String> {
    let (year, month, day, hour, minute, second) = parse_iso_utc(raw)?;
    let utc_str = format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02} UTC");

    let Some(offset_mins) = local_offset_minutes else {
        return Some(utc_str);
    };

    if offset_mins == 0 {
        return Some(format!("{utc_str} ({day:02}/{month:02}/{year:04})"));
    }

    let utc_days = days_from_civil(year as i64, month, day);
    let utc_secs = utc_days * 86_400 + (hour as i64) * 3600 + (minute as i64) * 60 + (second as i64);
    let local_secs = utc_secs + (offset_mins as i64) * 60;

    let local_days = local_secs.div_euclid(86_400);
    let rem_secs = local_secs.rem_euclid(86_400);
    let (ly, lm, ld) = civil_from_days(local_days);
    let lh = rem_secs / 3600;
    let lmin = (rem_secs % 3600) / 60;
    let lsec = rem_secs % 60;

    let tz_label = format_utc_offset_label(offset_mins);
    Some(format!(
        "{utc_str} ({ld:02}/{lm:02}/{ly:04} {lh:02}:{lmin:02}:{lsec:02} {tz_label})"
    ))
}

fn format_utc_offset_label(offset_mins: i32) -> String {
    let sign = if offset_mins >= 0 { '+' } else { '-' };
    let abs = offset_mins.unsigned_abs();
    let hours = abs / 60;
    let mins = abs % 60;
    if mins == 0 {
        format!("UTC{sign}{hours}")
    } else {
        format!("UTC{sign}{hours}:{mins:02}")
    }
}

fn parse_iso_utc(raw: &str) -> Option<(u32, u32, u32, u32, u32, u32)> {
    let s = raw.trim();
    let body = s.strip_suffix('Z').or_else(|| s.strip_suffix('z'))?;
    let (date_part, time_with_frac) = body.split_once('T').or_else(|| body.split_once(' '))?;

    let mut date_it = date_part.split('-');
    let year_s = date_it.next()?;
    let month_s = date_it.next()?;
    let day_s = date_it.next()?;
    if date_it.next().is_some()
        || year_s.len() != 4
        || month_s.len() != 2
        || day_s.len() != 2
    {
        return None;
    }

    let time_main = match time_with_frac.split_once('.') {
        Some((main, frac)) => {
            if frac.is_empty() || !frac.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            main
        }
        None => time_with_frac,
    };

    let mut time_it = time_main.split(':');
    let hour_s = time_it.next()?;
    let min_s = time_it.next()?;
    let sec_s = time_it.next()?;
    if time_it.next().is_some() || hour_s.len() != 2 || min_s.len() != 2 || sec_s.len() != 2 {
        return None;
    }

    let year: u32 = year_s.parse().ok()?;
    let month: u32 = month_s.parse().ok()?;
    let day: u32 = day_s.parse().ok()?;
    let hour: u32 = hour_s.parse().ok()?;
    let minute: u32 = min_s.parse().ok()?;
    let second: u32 = sec_s.parse().ok()?;

    if !(1..=12).contains(&month) || hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    let max_day = days_in_month(year, month);
    if day == 0 || day > max_day {
        return None;
    }

    Some((year, month, day, hour, minute, second))
}

fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            let leap = (year.is_multiple_of(4) && !year.is_multiple_of(100))
                || year.is_multiple_of(400);
            if leap { 29 } else { 28 }
        }
        _ => 0,
    }
}

/// Howard Hinnant's civil-from-days / days-from-civil algorithm (days since 1970-01-01).
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let m = m as i64;
    let d = d as i64;
    let y = y - i64::from(m <= 2);
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = y + i64::from(m <= 2);
    (y, m as u32, d as u32)
}

fn local_timezone_offset_minutes() -> Option<i32> {
    static OFFSET: OnceLock<Option<i32>> = OnceLock::new();
    *OFFSET.get_or_init(query_os_tz_offset_minutes)
}

#[cfg(windows)]
fn query_os_tz_offset_minutes() -> Option<i32> {
    #[repr(C)]
    struct SystemTime {
        _w_year: u16,
        _w_month: u16,
        _w_day_of_week: u16,
        _w_day: u16,
        _w_hour: u16,
        _w_minute: u16,
        _w_second: u16,
        _w_milliseconds: u16,
    }
    #[repr(C)]
    struct TimeZoneInformation {
        bias: i32,
        standard_name: [u16; 32],
        standard_date: SystemTime,
        standard_bias: i32,
        daylight_name: [u16; 32],
        daylight_date: SystemTime,
        daylight_bias: i32,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetTimeZoneInformation(lp_time_zone_information: *mut TimeZoneInformation) -> u32;
    }

    let mut tzi = std::mem::MaybeUninit::<TimeZoneInformation>::zeroed();
    // SAFETY: `tzi` is a valid, properly aligned output buffer for Win32 `GetTimeZoneInformation`.
    let res = unsafe { GetTimeZoneInformation(tzi.as_mut_ptr()) };
    if res == u32::MAX {
        return None;
    }
    // SAFETY: `GetTimeZoneInformation` succeeded (res != TIME_ZONE_ID_INVALID) and initialized `tzi`.
    let tzi = unsafe { tzi.assume_init() };
    let effective_bias = if res == 2 {
        tzi.bias + tzi.daylight_bias
    } else {
        tzi.bias + tzi.standard_bias
    };
    Some(-effective_bias)
}

#[cfg(not(windows))]
fn query_os_tz_offset_minutes() -> Option<i32> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_iso_utc_with_utc_plus_7_and_rollover() {
        assert_eq!(
            format_iso_utc_with_offset("2016-06-06T08:03:06.000000Z", Some(420)).as_deref(),
            Some("2016-06-06 08:03:06 UTC (06/06/2016 15:03:06 UTC+7)")
        );
        assert_eq!(
            format_iso_utc_with_offset("2025-12-31T20:30:00Z", Some(420)).as_deref(),
            Some("2025-12-31 20:30:00 UTC (01/01/2026 03:30:00 UTC+7)")
        );
    }

    #[test]
    fn formats_negative_half_hour_and_non_timestamps() {
        assert_eq!(
            format_iso_utc_with_offset("2026-09-19 13:49:18Z", Some(-300)).as_deref(),
            Some("2026-09-19 13:49:18 UTC (19/09/2026 08:49:18 UTC-5)")
        );
        assert_eq!(
            format_iso_utc_with_offset("2026-09-19T13:49:18.500Z", Some(330)).as_deref(),
            Some("2026-09-19 13:49:18 UTC (19/09/2026 19:19:18 UTC+5:30)")
        );
        assert_eq!(format_iso_utc_with_offset("libebml v1.3.3", Some(420)), None);
        assert_eq!(format_iso_utc_with_offset("2024-08-08", Some(420)), None);
    }
}
