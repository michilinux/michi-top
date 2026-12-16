//! One general CPU temperature from hwmon.

use std::path::Path;

/// A hwmon chip: its name and its temperatures as (label, millidegrees Celsius).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HwmonChip {
    pub name: String,
    pub temps: Vec<(String, i64)>,
}

/// The chips and labels that stand for the whole CPU, best first.
const GENERAL: [(&str, &str); 5] = [
    ("k10temp", "Tctl"),
    ("k10temp", "Tdie"),
    ("zenpower", "Tdie"),
    ("zenpower", "Tctl"),
    ("coretemp", "Package id 0"),
];

/// The temperature in degrees Celsius of the first general sensor found, or `None`.
pub fn pick(chips: &[HwmonChip]) -> Option<f32> {
    GENERAL.iter().find_map(|(chip, label)| {
        let chip = chips.iter().find(|c| c.name == *chip)?;
        let (_, milli) = chip.temps.iter().find(|(l, _)| l == label)?;
        Some(*milli as f32 / 1000.0)
    })
}

fn read_trim(path: &Path) -> Option<String> {
    Some(std::fs::read_to_string(path).ok()?.trim().to_string())
}

fn chip_at(dir: &Path) -> Option<HwmonChip> {
    let name = read_trim(&dir.join("name"))?;
    let mut temps = Vec::new();
    for entry in std::fs::read_dir(dir).ok()?.flatten() {
        let file = entry.file_name().to_string_lossy().into_owned();
        let Some(n) = file.strip_prefix("temp").and_then(|r| r.strip_suffix("_input")) else {
            continue;
        };
        let Some(milli) = read_trim(&entry.path()).and_then(|s| s.parse::<i64>().ok()) else {
            continue;
        };
        let label = read_trim(&dir.join(format!("temp{n}_label"))).unwrap_or_else(|| format!("temp{n}"));
        temps.push((label, milli));
    }
    Some(HwmonChip { name, temps })
}

/// The general CPU temperature now; `None` when the machine has no known sensor.
pub fn read() -> Option<f32> {
    let chips: Vec<HwmonChip> = std::fs::read_dir("/sys/class/hwmon")
        .ok()?
        .flatten()
        .filter_map(|e| chip_at(&e.path()))
        .collect();
    pick(&chips)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chip(name: &str, temps: &[(&str, i64)]) -> HwmonChip {
        HwmonChip {
            name: name.into(),
            temps: temps.iter().map(|(l, v)| (l.to_string(), *v)).collect(),
        }
    }

    #[test]
    fn thermal_prefers_k10temp_tctl_then_coretemp_package() {
        let intel = chip("coretemp", &[("Core 0", 60000), ("Package id 0", 55000)]);
        let amd = chip("k10temp", &[("Tccd1", 50000), ("Tctl", 43000)]);
        assert_eq!(pick(&[intel.clone(), amd]), Some(43.0));
        assert_eq!(pick(&[intel]), Some(55.0));
    }

    #[test]
    fn thermal_returns_none_without_known_chip() {
        assert_eq!(pick(&[chip("nvme", &[("Composite", 40000)])]), None);
        assert_eq!(pick(&[]), None);
        assert_eq!(pick(&[chip("k10temp", &[("Tccd1", 50000)])]), None);
    }
}
