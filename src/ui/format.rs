//! Amounts with units. The cards show amounts, never a bare percentage of an unknown size.

const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];

/// A size in binary units with one decimal below 10 and for GiB and above, none otherwise: "248 MiB", "56.9 GiB".
pub fn bytes(n: u64) -> String {
    let mut value = n as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{n} B")
    } else if value < 10.0 || unit >= 3 {
        format!("{value:.1} {}", UNITS[unit])
    } else {
        format!("{value:.0} {}", UNITS[unit])
    }
}

/// The same for a size the kernel gives in KiB.
pub fn kib(n: u64) -> String {
    bytes(n.saturating_mul(1024))
}

/// A speed; a negative or NaN value counts as 0.
pub fn rate(bytes_per_second: f64) -> String {
    let n = if bytes_per_second.is_finite() && bytes_per_second > 0.0 {
        bytes_per_second as u64
    } else {
        0
    };
    format!("{}/s", bytes(n))
}

/// A time since boot in its two largest units: `3 d 4 h`, `5 h 12 min`, `8 min`.
pub fn uptime(seconds: u64) -> String {
    let (d, h, m) = (seconds / 86_400, seconds / 3_600 % 24, seconds / 60 % 60);
    match (d, h) {
        (0, 0) => format!("{m} min"),
        (0, _) => format!("{h} h {m} min"),
        _ => format!("{d} d {h} h"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uptime_keeps_the_two_largest_units() {
        assert_eq!(uptime(59), "0 min");
        assert_eq!(uptime(8 * 60), "8 min");
        assert_eq!(uptime(5 * 3600 + 12 * 60 + 30), "5 h 12 min");
        assert_eq!(uptime(3 * 86_400 + 4 * 3600 + 59), "3 d 4 h");
    }

    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

    #[test]
    fn bytes_uses_amounts_not_percent() {
        assert_eq!(bytes((56.9 * GIB) as u64), "56.9 GiB");
        assert_eq!(bytes(248 * 1024 * 1024), "248 MiB");
        assert_eq!(bytes(1536 * 1024), "1.5 MiB");
    }

    #[test]
    fn bytes_edges() {
        assert_eq!(bytes(0), "0 B");
        assert_eq!(bytes(1023), "1023 B");
        assert_eq!(bytes(1024), "1.0 KiB");
        assert_eq!(bytes(u64::MAX), "16777216.0 TiB");
    }

    #[test]
    fn kib_and_rate_reuse_bytes() {
        assert_eq!(kib(8 * 1024 * 1024), "8.0 GiB");
        assert_eq!(rate(15.0 * 1024.0), "15 KiB/s");
        assert_eq!(rate(0.0), "0 B/s");
        assert_eq!(rate(-5.0), "0 B/s");
    }
}
