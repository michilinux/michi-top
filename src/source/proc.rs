//! Processes from `/proc/<pid>/stat`.

/// One process at one moment. A process is identified by `pid` plus `start_ticks`: Linux reuses pids.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProcRaw {
    pub pid: u32,
    /// Start time in clock ticks since boot.
    pub start_ticks: u64,
    pub ppid: u32,
    pub name: String,
    pub state: char,
    pub uid: u32,
    /// User plus system time in clock ticks, cumulative.
    pub cpu_ticks: u64,
    pub rss_bytes: u64,
}

/// Parse one `/proc/<pid>/stat` line; `uid` is left at 0 for the caller. The name sits between the first `(` and the
/// last `)` because it may hold spaces and parentheses itself. After it the fields are numbered from 3 (state), as
/// `proc(5)` does: ppid 4, utime 14, stime 15, starttime 22, rss 24.
pub fn parse_proc_stat(text: &str, page_size: u64) -> Option<ProcRaw> {
    let open = text.find('(')?;
    let close = text.rfind(')')?;
    if close < open {
        return None;
    }
    let pid = text[..open].trim().parse().ok()?;
    let rest: Vec<&str> = text[close + 1..].split_whitespace().collect();
    let field = |n: usize| rest.get(n - 3).copied();
    let number = |n: usize| field(n)?.parse::<u64>().ok();
    Some(ProcRaw {
        pid,
        start_ticks: number(22)?,
        ppid: number(4)? as u32,
        name: text[open + 1..close].to_string(),
        state: field(3)?.chars().next()?,
        uid: 0,
        cpu_ticks: number(14)?.saturating_add(number(15)?),
        rss_bytes: number(24)?.saturating_mul(page_size),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: u64 = 4096;

    #[test]
    fn stat_name_with_spaces_and_parens() {
        let web = parse_proc_stat(
            "4021 (Web Content) S 1 4021 4021 0 -1 4194560 100 0 0 0 150 50 0 0 20 0 5 0 99999 1000000 250 1",
            PAGE,
        )
        .unwrap();
        assert_eq!(web.pid, 4021);
        assert_eq!(web.name, "Web Content");
        assert_eq!((web.state, web.ppid), ('S', 1));
        assert_eq!(
            (web.cpu_ticks, web.start_ticks, web.rss_bytes),
            (200, 99999, 250 * PAGE)
        );

        let sd = parse_proc_stat(
            "7 ((sd-pam)) S 1 7 7 0 -1 4194304 0 0 0 0 1 2 0 0 20 0 1 0 500 100 30 1",
            PAGE,
        )
        .unwrap();
        assert_eq!(sd.name, "(sd-pam)");
        assert_eq!((sd.cpu_ticks, sd.start_ticks, sd.rss_bytes), (3, 500, 30 * PAGE));
    }

    #[test]
    fn stat_truncated_line_is_none() {
        assert_eq!(parse_proc_stat("4021 (x) S 1 4021", PAGE), None);
        assert_eq!(parse_proc_stat("garbage without parentheses", PAGE), None);
        assert_eq!(parse_proc_stat("", PAGE), None);
    }
}
