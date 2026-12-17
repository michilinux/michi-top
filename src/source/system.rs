//! What the machine is, read once: host name, distribution, kernel and processor.

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SystemInfo {
    pub host: Option<String>,
    pub os: Option<String>,
    pub kernel: Option<String>,
    pub cpu: Option<String>,
    pub arch: &'static str,
    /// Physical cores and hardware threads.
    pub cores: Option<u32>,
    pub threads: Option<u32>,
    /// Seconds since boot, at the moment the program started; it is not refreshed.
    pub uptime: Option<u64>,
}

/// `PRETTY_NAME` of an os-release file, without its quotes.
pub fn parse_os_release(text: &str) -> Option<String> {
    let value = text.lines().find_map(|l| l.strip_prefix("PRETTY_NAME="))?;
    let value = value.trim().trim_matches(|c| c == '"' || c == '\'');
    (!value.is_empty()).then(|| value.to_string())
}

/// The first `model name` of `/proc/cpuinfo`, with its runs of spaces collapsed.
pub fn parse_cpu_model(text: &str) -> Option<String> {
    let line = text.lines().find(|l| l.starts_with("model name"))?;
    let name = line.split_once(':')?.1.split_whitespace().collect::<Vec<_>>().join(" ");
    (!name.is_empty()).then_some(name)
}

/// Physical cores (the `cpu cores` of a package times the packages) and hardware threads of `/proc/cpuinfo`.
pub fn parse_topology(text: &str) -> (Option<u32>, Option<u32>) {
    let value = |l: &str| l.split_once(':').and_then(|(_, v)| v.trim().parse::<u32>().ok());
    let threads = text.lines().filter(|l| l.starts_with("processor")).count() as u32;
    let per_package = text.lines().find(|l| l.starts_with("cpu cores")).and_then(value);
    let mut packages: Vec<u32> = text
        .lines()
        .filter(|l| l.starts_with("physical id"))
        .filter_map(value)
        .collect();
    packages.sort_unstable();
    packages.dedup();
    let cores = per_package.map(|c| c * packages.len().max(1) as u32);
    (cores, (threads > 0).then_some(threads))
}

/// Whole seconds of the first number of `/proc/uptime`.
pub fn parse_uptime(text: &str) -> Option<u64> {
    text.split_whitespace().next()?.split('.').next()?.parse().ok()
}

fn first_line(path: &str) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let line = text.trim();
    (!line.is_empty()).then(|| line.to_string())
}

pub fn read() -> SystemInfo {
    let text = |path: &str| std::fs::read_to_string(path).ok();
    let cpuinfo = text("/proc/cpuinfo");
    let (cores, threads) = cpuinfo.as_deref().map(parse_topology).unwrap_or_default();
    SystemInfo {
        arch: std::env::consts::ARCH,
        cores,
        threads,
        uptime: text("/proc/uptime").as_deref().and_then(parse_uptime),
        host: first_line("/proc/sys/kernel/hostname"),
        os: text("/etc/os-release").as_deref().and_then(parse_os_release),
        kernel: first_line("/proc/sys/kernel/osrelease"),
        cpu: cpuinfo.as_deref().and_then(parse_cpu_model),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_release_gives_the_pretty_name_without_quotes() {
        let text = "NAME=\"Fedora Linux\"\nPRETTY_NAME=\"Fedora Linux 45 (Forty Five)\"\nID=fedora\n";
        assert_eq!(parse_os_release(text).as_deref(), Some("Fedora Linux 45 (Forty Five)"));
        assert_eq!(parse_os_release("NAME=x\n"), None);
        assert_eq!(parse_os_release("PRETTY_NAME=\n"), None);
    }

    #[test]
    fn topology_counts_cores_per_package_and_threads() {
        let one = "processor : 0\nphysical id : 0\ncpu cores : 20\nprocessor : 1\nphysical id : 0\ncpu cores : 20\n";
        assert_eq!(parse_topology(one), (Some(20), Some(2)));
        let two = "processor : 0\nphysical id : 0\ncpu cores : 4\nprocessor : 1\nphysical id : 1\ncpu cores : 4\n";
        assert_eq!(parse_topology(two), (Some(8), Some(2)));
        assert_eq!(parse_topology("processor : 0\n"), (None, Some(1)));
        assert_eq!(parse_topology(""), (None, None));
    }

    #[test]
    fn uptime_is_the_whole_seconds_of_the_first_number() {
        assert_eq!(parse_uptime("12345.67 99999.00\n"), Some(12345));
        assert_eq!(parse_uptime(""), None);
    }

    #[test]
    fn cpu_model_is_the_first_one_with_spaces_collapsed() {
        let text = "processor\t: 0\nmodel name\t: Intel(R) Core(TM)  i7-14700K\nmodel name\t: other\n";
        assert_eq!(parse_cpu_model(text).as_deref(), Some("Intel(R) Core(TM) i7-14700K"));
        assert_eq!(parse_cpu_model("processor : 0\n"), None);
    }
}
