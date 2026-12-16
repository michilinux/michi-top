//! CPU counters from `/proc/stat` and the load average.

/// Cumulative jiffies of one CPU line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CpuCounters {
    pub idle: u64,
    pub total: u64,
}

/// The aggregate line and one entry per hardware thread.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CpuRaw {
    pub all: CpuCounters,
    pub threads: Vec<CpuCounters>,
}

/// One `cpu` or `cpuN` line: user nice system idle iowait irq softirq steal. Guest time is already counted in user.
fn counters(line: &str) -> Option<CpuCounters> {
    let f: Vec<u64> = line.split_whitespace().skip(1).map_while(|n| n.parse().ok()).collect();
    (f.len() >= 8).then(|| CpuCounters {
        idle: f[3] + f[4],
        total: f[..8].iter().sum(),
    })
}

/// The 1, 5 and 15 minute load averages from `/proc/loadavg`.
pub fn parse_loadavg(text: &str) -> Option<[f32; 3]> {
    let mut it = text.split_whitespace().map(|n| n.parse::<f32>());
    Some([it.next()?.ok()?, it.next()?.ok()?, it.next()?.ok()?])
}

/// The aggregate line is required; a thread line that does not parse is skipped.
pub fn parse_stat(stat: &str) -> Option<CpuRaw> {
    let mut all = None;
    let mut threads = Vec::new();
    for line in stat.lines() {
        let name = line.split_whitespace().next().unwrap_or("");
        if name == "cpu" {
            all = counters(line);
        } else if name
            .strip_prefix("cpu")
            .is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()))
        {
            threads.extend(counters(line));
        }
    }
    Some(CpuRaw { all: all?, threads })
}

/// The counters and the load average now; `None` if either file cannot be read or parsed.
pub fn read() -> Option<(CpuRaw, [f32; 3])> {
    let stat = std::fs::read_to_string("/proc/stat").ok()?;
    let load = std::fs::read_to_string("/proc/loadavg").ok()?;
    Some((parse_stat(&stat)?, parse_loadavg(&load)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    const STAT: &str = "cpu  100 0 100 700 100 0 0 0 0 0\n\
                        cpu0 50 0 50 350 50 0 0 0 0 0\n\
                        cpu1 50 0 50 350 50 0 0 0 0 0\n\
                        intr 1\nctxt 2\nbtime 3\n";

    #[test]
    fn parse_stat_reads_total_and_threads() {
        let raw = parse_stat(STAT).unwrap();
        assert_eq!(raw.threads.len(), 2);
        assert_eq!(raw.all, CpuCounters { idle: 800, total: 1000 });
        assert_eq!(raw.threads[0], CpuCounters { idle: 400, total: 500 });
    }

    #[test]
    fn parse_loadavg_reads_three_values() {
        assert_eq!(parse_loadavg("0.48 0.38 0.39 1/700 123\n"), Some([0.48, 0.38, 0.39]));
        assert_eq!(parse_loadavg("0.48 0.38\n"), None);
        assert_eq!(parse_loadavg("a b c\n"), None);
    }

    #[test]
    fn parse_stat_ignores_unrelated_lines() {
        assert_eq!(parse_stat("intr 1\nctxt 2\n"), None);
        assert_eq!(parse_stat("cpu  1 2 3\n"), None); // fewer than eight counters: truncated
    }
}
