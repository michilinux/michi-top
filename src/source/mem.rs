//! Memory, cache and swap from `/proc/meminfo`.

/// The values of `/proc/meminfo` the monitor shows, in KiB as the kernel reports them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemRaw {
    pub total_kib: u64,
    pub available_kib: u64,
    pub cached_kib: u64,
    pub swap_total_kib: u64,
    pub swap_free_kib: u64,
}

impl MemRaw {
    /// Used memory is what is not available, as the kernel estimates it.
    pub fn used_kib(&self) -> u64 {
        self.total_kib.saturating_sub(self.available_kib)
    }

    pub fn swap_used_kib(&self) -> u64 {
        self.swap_total_kib.saturating_sub(self.swap_free_kib)
    }
}

/// `MemTotal` and `MemAvailable` are required: without them "used" means nothing. Cache and swap default to 0, since a
/// machine may have no swap.
pub fn parse_meminfo(text: &str) -> Option<MemRaw> {
    let (mut total, mut available) = (None, None);
    let (mut cached, mut swap_total, mut swap_free) = (0, 0, 0);
    for line in text.lines() {
        let mut it = line.split_whitespace();
        let (Some(key), Some(value)) = (it.next(), it.next().and_then(|v| v.parse::<u64>().ok())) else {
            continue;
        };
        match key {
            "MemTotal:" => total = Some(value),
            "MemAvailable:" => available = Some(value),
            "Cached:" => cached = value,
            "SwapTotal:" => swap_total = value,
            "SwapFree:" => swap_free = value,
            _ => {}
        }
    }
    Some(MemRaw {
        total_kib: total?,
        available_kib: available?,
        cached_kib: cached,
        swap_total_kib: swap_total,
        swap_free_kib: swap_free,
    })
}

/// Memory now; `None` if the file cannot be read or lacks the required fields.
pub fn read() -> Option<MemRaw> {
    parse_meminfo(&std::fs::read_to_string("/proc/meminfo").ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MEMINFO: &str = "MemTotal:       16000 kB\n\
                           MemFree:         1000 kB\n\
                           MemAvailable:    7000 kB\n\
                           Cached:          6000 kB\n\
                           SwapTotal:       8000 kB\n\
                           SwapFree:        4000 kB\n";

    #[test]
    fn meminfo_parses_the_five_fields() {
        let m = parse_meminfo(MEMINFO).unwrap();
        assert_eq!(
            m,
            MemRaw {
                total_kib: 16000,
                available_kib: 7000,
                cached_kib: 6000,
                swap_total_kib: 8000,
                swap_free_kib: 4000,
            }
        );
    }

    #[test]
    fn used_is_total_minus_available() {
        let m = parse_meminfo(MEMINFO).unwrap();
        assert_eq!(m.used_kib(), 9000);
        assert_eq!(m.swap_used_kib(), 4000);
    }

    #[test]
    fn missing_swap_lines_mean_zero_swap() {
        let m = parse_meminfo("MemTotal: 100 kB\nMemAvailable: 40 kB\nCached: 10 kB\n").unwrap();
        assert_eq!((m.swap_total_kib, m.swap_free_kib, m.swap_used_kib()), (0, 0, 0));
    }

    #[test]
    fn missing_memtotal_or_available_is_none() {
        assert_eq!(parse_meminfo("MemAvailable: 40 kB\n"), None);
        assert_eq!(parse_meminfo("MemTotal: 100 kB\n"), None);
    }
}
