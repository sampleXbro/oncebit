//! ISO dates in UTC, the only form the lessons files hold.

const DAY_MS: i64 = 86_400_000;

/// `new Date(ms).toISOString()`
pub fn iso(ms: i64) -> String {
    let (year, month, day) = civil(ms.div_euclid(DAY_MS));
    let rest = ms.rem_euclid(DAY_MS);
    let (hour, minute) = (rest / 3_600_000, rest / 60_000 % 60);
    let (second, milli) = (rest / 1000 % 60, rest % 1000);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{milli:03}Z")
}

/// `Date.parse(text)` for ISO dates. A time without a zone is read as UTC, where
/// JavaScript would use the local zone. Other formats give `None`.
pub fn parse(text: &str) -> Option<i64> {
    let (date, time) = match text.split_once(['T', 't', ' ']) {
        Some((date, time)) => (date, Some(time)),
        None => (text, None),
    };
    let mut parts = date.split('-');
    let year = fixed(parts.next()?, 4)?;
    let month = parts.next().map_or(Some(1), |p| fixed(p, 2))?;
    let day = parts.next().map_or(Some(1), |p| fixed(p, 2))?;
    if parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let ms = days(year, month, day) * DAY_MS;
    time.map_or(Some(ms), |t| Some(ms + time_ms(t)?))
}

fn time_ms(text: &str) -> Option<i64> {
    let (clock, zone_ms) = split_zone(text)?;
    let (clock, milli) = match clock.split_once('.') {
        Some((clock, digits)) if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) => {
            (clock, format!("{digits:0<3}")[..3].parse::<i64>().ok()?)
        }
        Some(_) => return None,
        None => (clock, 0),
    };
    let mut parts = clock.split(':');
    let hour = fixed(parts.next()?, 2)?;
    let minute = fixed(parts.next()?, 2)?;
    let second = parts.next().map_or(Some(0), |p| fixed(p, 2))?;
    let end_of_day = hour == 24 && minute == 0 && second == 0 && milli == 0;
    if parts.next().is_some() || minute > 59 || second > 59 || (hour > 23 && !end_of_day) {
        return None;
    }
    Some(((hour * 60 + minute) * 60 + second) * 1000 + milli - zone_ms)
}

fn split_zone(text: &str) -> Option<(&str, i64)> {
    if let Some(clock) = text.strip_suffix(['Z', 'z']) {
        return Some((clock, 0));
    }
    let Some(at) = text.rfind(['+', '-']) else { return Some((text, 0)) };
    let zone = &text[at + 1..];
    let (hour, minute) = zone.split_once(':').or_else(|| zone.split_at_checked(2))?;
    let (hour, minute) = (fixed(hour, 2)?, fixed(minute, 2)?);
    let ms = (hour * 60 + minute) * 60_000;
    (hour <= 23 && minute <= 59).then_some((&text[..at], if text[at..].starts_with('-') { -ms } else { ms }))
}

fn fixed(text: &str, width: usize) -> Option<i64> {
    let digits = text.len() == width && text.bytes().all(|b| b.is_ascii_digit());
    if digits { text.parse().ok() } else { None }
}

/// Days since 1970-01-01. A day past the end of its month runs into the next one.
fn days(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let year_of_era = y.rem_euclid(400);
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    era * 146_097 + year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year - 719_468
}

fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2), month, doy - (153 * mp + 2) / 5 + 1)
}
