use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug)]
pub struct Local {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    /// 0 = Sunday
    pub wday: u32,
}

impl Local {
    pub fn date_key(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

pub fn now_secs() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

#[cfg(unix)]
pub fn local(t: i64) -> Local {
    unsafe {
        let tt = t as libc::time_t;
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&tt, &mut tm);
        Local {
            year: tm.tm_year + 1900,
            month: tm.tm_mon as u32 + 1,
            day: tm.tm_mday as u32,
            hour: tm.tm_hour as u32,
            minute: tm.tm_min as u32,
            wday: tm.tm_wday as u32,
        }
    }
}

#[cfg(windows)]
pub fn local(t: i64) -> Local {
    crate::win::local(t).unwrap_or_else(|| utc(t))
}

#[cfg(not(any(unix, windows)))]
pub fn local(t: i64) -> Local {
    utc(t)
}

/// UTC, for when the platform can't tell us the local time.
#[cfg(not(unix))]
fn utc(t: i64) -> Local {
    let days = t.div_euclid(86_400);
    let secs = t.rem_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = (yoe + era * 400 + if m <= 2 { 1 } else { 0 }) as i32;
    Local {
        year: y,
        month: m,
        day: d,
        hour: (secs / 3600) as u32,
        minute: ((secs % 3600) / 60) as u32,
        wday: ((days + 4).rem_euclid(7)) as u32,
    }
}

/// The calendar day before a "YYYY-MM-DD" key. Pure date arithmetic, so
/// daylight-saving days (23 or 25 hours long) can't skip or repeat a day.
pub fn prev_day(key: &str) -> Option<String> {
    let mut it = key.splitn(3, '-').map(|p| p.parse::<i32>().ok());
    let (y, m, d) = (it.next()??, it.next()??, it.next()??);
    let leap = |y: i32| (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let days_in = |y: i32, m: i32| match m {
        2 if leap(y) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    let (y, m, d) = match (m, d) {
        (1, 1) => (y - 1, 12, 31),
        (_, 1) => (y, m - 1, days_in(y, m - 1)),
        _ => (y, m, d - 1),
    };
    Some(format!("{y:04}-{m:02}-{d:02}"))
}

pub fn date_key_days_ago(now: i64, days: i64) -> String {
    local(now - days * 86_400).date_key()
}

#[cfg(test)]
mod tests {
    use super::prev_day;

    #[test]
    fn previous_calendar_day() {
        assert_eq!(prev_day("2026-12-14").as_deref(), Some("2026-12-13"));
        assert_eq!(prev_day("2026-03-01").as_deref(), Some("2026-02-28"));
        assert_eq!(prev_day("2028-03-01").as_deref(), Some("2028-02-29"));
        assert_eq!(prev_day("2026-01-01").as_deref(), Some("2025-12-31"));
        assert_eq!(prev_day("2026-05-01").as_deref(), Some("2026-04-30"));
        assert_eq!(prev_day("junk"), None);
    }
}
