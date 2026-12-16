//! Network traffic from `/proc/net/dev`.

/// Bytes received and sent since boot, summed over the real interfaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NetRaw {
    pub rx: u64,
    pub tx: u64,
}

/// The two header lines have no `name:` with numbers after it, so they are skipped like any malformed line.
pub fn parse_net_dev(text: &str, is_real: impl Fn(&str) -> bool) -> NetRaw {
    let mut raw = NetRaw { rx: 0, tx: 0 };
    for line in text.lines() {
        let Some((name, counters)) = line.split_once(':') else {
            continue;
        };
        let name = name.trim();
        let f: Vec<u64> = counters.split_whitespace().map_while(|n| n.parse().ok()).collect();
        if f.len() < 9 || !is_real(name) {
            continue;
        }
        raw.rx = raw.rx.saturating_add(f[0]);
        raw.tx = raw.tx.saturating_add(f[8]);
    }
    raw
}

/// A physical or wireless interface: not `lo`, and not one the kernel keeps under `/sys/devices/virtual` (bridges,
/// veth pairs, docker, VPN tunnels), whose traffic would count twice.
pub fn is_real_interface(name: &str) -> bool {
    name != "lo"
        && std::fs::canonicalize(format!("/sys/class/net/{name}")).is_ok_and(|p| !p.starts_with("/sys/devices/virtual"))
}

/// The summed traffic now; `None` if the file cannot be read.
pub fn read() -> Option<NetRaw> {
    let text = std::fs::read_to_string("/proc/net/dev").ok()?;
    Some(parse_net_dev(&text, is_real_interface))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NET_DEV: &str = "\
Inter-|   Receive                                                |  Transmit
 face |bytes    packets errs drop fifo frame compressed multicast|bytes    packets errs drop fifo colls carrier compressed
    lo: 1000 10 0 0 0 0 0 0 1000 10 0 0 0 0 0 0
  eth0: 5000 50 0 0 0 0 0 0 2000 20 0 0 0 0 0 0
 wlan0:300 3 0 0 0 0 0 0 100 1 0 0 0 0 0 0
docker0: 9000 90 0 0 0 0 0 0 9000 90 0 0 0 0 0 0
";

    #[test]
    fn net_dev_sums_real_interfaces() {
        let raw = parse_net_dev(NET_DEV, |n| n != "lo" && n != "docker0");
        assert_eq!(raw, NetRaw { rx: 5300, tx: 2100 });
    }

    #[test]
    fn net_dev_with_no_real_interface_is_zero() {
        assert_eq!(parse_net_dev(NET_DEV, |_| false), NetRaw { rx: 0, tx: 0 });
        assert_eq!(parse_net_dev("", |_| true), NetRaw { rx: 0, tx: 0 });
    }

    #[test]
    fn is_real_rejects_lo() {
        assert!(!is_real_interface("lo"));
    }
}
