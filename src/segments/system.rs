use std::process::{Command, Stdio};

pub fn format_duration(ms: u64) -> String {
    if ms < 1000 {
        format!("{ms}ms")
    } else if ms < 60_000 {
        format!("{:.1}s", ms as f64 / 1000.0)
    } else if ms < 3_600_000 {
        format!("{}m {:02}s", ms / 60_000, (ms / 1000) % 60)
    } else {
        format!("{}h {:02}m", ms / 3_600_000, (ms / 60_000) % 60)
    }
}

#[cfg(target_os = "macos")]
fn sysctl_raw(name: &str) -> Option<Vec<u8>> {
    let c = std::ffi::CString::new(name).ok()?;
    let mut len: libc::size_t = 0;
    unsafe {
        if libc::sysctlbyname(c.as_ptr(), std::ptr::null_mut(), &mut len, std::ptr::null_mut(), 0) != 0 {
            return None;
        }
        let mut buf = vec![0u8; len];
        if libc::sysctlbyname(c.as_ptr(), buf.as_mut_ptr() as *mut _, &mut len, std::ptr::null_mut(), 0) != 0 {
            return None;
        }
        buf.truncate(len);
        Some(buf)
    }
}

pub fn chip() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let mut b = sysctl_raw("machdep.cpu.brand_string")?;
        while b.last() == Some(&0) {
            b.pop();
        }
        return String::from_utf8(b).ok();
    }
    #[cfg(target_os = "linux")]
    {
        let s = std::fs::read_to_string("/proc/cpuinfo").ok()?;
        return s
            .lines()
            .find(|l| l.starts_with("model name"))
            .and_then(|l| l.split(':').nth(1))
            .map(|x| x.trim().to_string());
    }
    #[allow(unreachable_code)]
    None
}

pub fn memory_gb() -> Option<u64> {
    #[cfg(target_os = "macos")]
    {
        let b = sysctl_raw("hw.memsize")?;
        let arr: [u8; 8] = b.get(..8)?.try_into().ok()?;
        return Some(u64::from_ne_bytes(arr) / (1 << 30));
    }
    #[cfg(target_os = "linux")]
    {
        let s = std::fs::read_to_string("/proc/meminfo").ok()?;
        let kb: u64 = s.lines().next()?.split_whitespace().nth(1)?.parse().ok()?;
        return Some((kb + (1 << 19)) / (1 << 20));
    }
    #[allow(unreachable_code)]
    None
}

/// (percent, on AC power)
pub fn battery() -> Option<(u8, bool)> {
    #[cfg(target_os = "macos")]
    {
        let out = Command::new("pmset")
            .args(["-g", "batt"])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        return parse_pmset(&String::from_utf8_lossy(&out.stdout));
    }
    #[cfg(target_os = "linux")]
    {
        let cap = std::fs::read_to_string("/sys/class/power_supply/BAT0/capacity").ok()?;
        let st = std::fs::read_to_string("/sys/class/power_supply/BAT0/status").unwrap_or_default();
        return Some((cap.trim().parse().ok()?, st.trim() != "Discharging"));
    }
    #[allow(unreachable_code)]
    {
        let _ = (Command::new("true"), Stdio::null());
        None
    }
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn parse_pmset(s: &str) -> Option<(u8, bool)> {
    let pct_at = s.find('%')?;
    let digits: String = s[..pct_at].chars().rev().take_while(|c| c.is_ascii_digit()).collect();
    let pct: u8 = digits.chars().rev().collect::<String>().parse().ok()?;
    let ac = s.contains("AC Power");
    Some((pct, ac))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations() {
        assert_eq!(format_duration(850), "850ms");
        assert_eq!(format_duration(3200), "3.2s");
        assert_eq!(format_duration(64_000), "1m 04s");
        assert_eq!(format_duration(3_720_000), "1h 02m");
    }

    #[test]
    fn pmset() {
        let s = "Now drawing from 'Battery Power'\n -InternalBattery-0 (id=1)\t87%; discharging; 4:20 remaining present: true\n";
        assert_eq!(parse_pmset(s), Some((87, false)));
        assert_eq!(parse_pmset("Now drawing from 'AC Power'\n"), None);
    }
}
