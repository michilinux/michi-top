//! The real mount points and how full they are.

/// A mounted block device: where it is mounted and which device it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mount {
    pub path: String,
    pub device: String,
}

/// `/proc/self/mountinfo` writes a space, a tab, a newline and a backslash in a path as `\040`, `\011`, `\012` and `\134`.
fn unescape(path: &str) -> String {
    let mut out = String::new();
    let mut rest = path;
    while let Some(i) = rest.find('\\') {
        out.push_str(&rest[..i]);
        let code = rest.get(i + 1..i + 4).and_then(|c| u8::from_str_radix(c, 8).ok());
        match code {
            Some(byte) => {
                out.push(byte as char);
                rest = &rest[i + 4..];
            }
            None => {
                out.push('\\');
                rest = &rest[i + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// The block devices that hold a real filesystem, once each, at their shortest mount path. Loop devices and squashfs
/// images are left out, as are pseudo filesystems (they have no `/dev/` source).
pub fn parse_mounts(mountinfo: &str) -> Vec<Mount> {
    let mut mounts: Vec<Mount> = Vec::new();
    for line in mountinfo.lines() {
        let Some((left, right)) = line.split_once(" - ") else {
            continue;
        };
        let mut left = left.split_whitespace();
        let mut right = right.split_whitespace();
        let (Some(path), Some(fstype), Some(device)) = (left.nth(4), right.next(), right.next()) else {
            continue;
        };
        if !device.starts_with("/dev/") || device.starts_with("/dev/loop") || fstype == "squashfs" {
            continue;
        }
        let path = unescape(path);
        match mounts.iter_mut().find(|m| m.device == device) {
            Some(known) if path.len() < known.path.len() => known.path = path,
            Some(_) => {}
            None => mounts.push(Mount {
                path,
                device: device.to_string(),
            }),
        }
    }
    mounts
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOUNTINFO: &str = "\
22 1 0:21 / /proc rw,nosuid - proc proc rw
23 1 0:22 / /sys rw,nosuid - sysfs sysfs rw
24 1 0:5 / /dev rw - devtmpfs devtmpfs rw
25 1 259:2 /root / rw,noatime shared:1 - btrfs /dev/nvme0n1p2 rw,subvol=/root
26 1 259:2 /home /home rw,noatime shared:1 - btrfs /dev/nvme0n1p2 rw,subvol=/home
27 1 259:1 / /boot/efi rw - vfat /dev/nvme0n1p1 rw
28 1 7:0 / /var/lib/snapd/snap/core/1 ro - squashfs /dev/loop0 ro
29 1 7:1 / /mnt/image ro - ext4 /dev/loop1 ro
30 1 0:30 / /run/user/1000 rw - tmpfs tmpfs rw
31 1 8:1 / /mnt/Mi\\040Disco rw - ext4 /dev/sda1 rw
";

    fn paths(m: &[Mount]) -> Vec<&str> {
        m.iter().map(|m| m.path.as_str()).collect()
    }

    #[test]
    fn mounts_exclude_loop_and_squashfs() {
        let m = parse_mounts(MOUNTINFO);
        assert!(!paths(&m).iter().any(|p| p.contains("snap") || p.contains("image")));
    }

    #[test]
    fn mounts_count_a_device_once() {
        let m = parse_mounts(MOUNTINFO);
        let root: Vec<_> = m.iter().filter(|m| m.device == "/dev/nvme0n1p2").collect();
        assert_eq!(root.len(), 1);
        assert_eq!(root[0].path, "/");
    }

    #[test]
    fn mounts_ignore_virtual_filesystems() {
        let m = parse_mounts(MOUNTINFO);
        assert_eq!(paths(&m), vec!["/", "/boot/efi", "/mnt/Mi Disco"]);
    }
}
