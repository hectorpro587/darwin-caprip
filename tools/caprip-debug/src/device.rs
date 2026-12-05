use std::collections::HashMap;
use std::process::Command;

use anyhow::Result;
use serde::Serialize;

use crate::util;

/// The phone, as read over adb. It deliberately has no serial, IMEI or account field.
#[derive(Debug, Clone, Default, Serialize)]
pub struct DeviceInfo {
    pub adb_state: String,
    pub brand: String,
    pub model: String,
    pub codename: String,
    pub soc: String,
    pub platform: String,
    pub abi: String,
    pub android: String,
    pub sdk: String,
    pub build: String,
    pub bootloader: String,
    pub verified_boot: String,
    pub flash_locked: String,
    pub root: bool,
    pub display: String,
    pub density: String,
    pub memory_kb: Option<u64>,
}

pub fn available() -> bool {
    which::which("adb").is_ok()
}

pub fn state() -> String {
    match Command::new("adb").args(["get-state"]).output() {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).trim().to_string(),
        _ => "absent".to_string(),
    }
}

/// The serial, read only so it can be redacted. It is never stored in `DeviceInfo` or printed.
pub fn serial() -> Option<String> {
    let out = Command::new("adb").args(["get-serialno"]).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let serial = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if serial.is_empty() || serial == "unknown" || serial.contains("no devices") {
        None
    } else {
        Some(serial)
    }
}

pub fn shell(command: &str) -> Result<String> {
    util::run("adb", &["shell", command], None, &[])
}

fn props() -> Result<HashMap<String, String>> {
    let text = shell("getprop")?;
    let re = regex::Regex::new(r"^\[([^\]]+)\]: \[(.*)\]$").expect("valid getprop regex");
    let mut map = HashMap::new();
    for line in text.lines() {
        if let Some(captures) = re.captures(line) {
            map.insert(captures[1].to_string(), captures[2].to_string());
        }
    }
    Ok(map)
}

fn first_line_after(text: &str, needle: &str) -> Option<String> {
    text.lines()
        .find(|line| line.contains(needle))
        .and_then(|line| line.split(':').nth(1))
        .map(|value| value.trim().to_string())
}

impl DeviceInfo {
    pub fn collect() -> Result<Self> {
        let adb_state = state();
        if adb_state != "device" {
            return Ok(Self {
                adb_state,
                ..Self::default()
            });
        }

        let props = props().unwrap_or_default();
        let get = |key: &str| props.get(key).cloned().unwrap_or_default();

        let soc = {
            let value = get("ro.soc.model");
            if value.is_empty() {
                get("ro.board.platform")
            } else {
                value
            }
        };

        let root = shell("id -u").map(|uid| uid.trim() == "0").unwrap_or(false);

        let memory_kb = shell("cat /proc/meminfo").ok().and_then(|text| {
            text.lines()
                .find(|line| line.starts_with("MemTotal:"))
                .and_then(|line| line.split_whitespace().nth(1))
                .and_then(|value| value.parse::<u64>().ok())
        });

        let display = shell("wm size")
            .ok()
            .and_then(|text| first_line_after(&text, "Physical size"))
            .unwrap_or_default();
        let density = shell("wm density")
            .ok()
            .and_then(|text| first_line_after(&text, "Physical density"))
            .unwrap_or_default();

        Ok(Self {
            adb_state,
            brand: get("ro.product.brand"),
            model: get("ro.product.model"),
            codename: get("ro.product.device"),
            soc,
            platform: get("ro.board.platform"),
            abi: get("ro.product.cpu.abi"),
            android: get("ro.build.version.release"),
            sdk: get("ro.build.version.sdk"),
            build: get("ro.build.display.id"),
            bootloader: get("ro.bootloader"),
            verified_boot: get("ro.boot.verifiedbootstate"),
            flash_locked: get("ro.boot.flash.locked"),
            root,
            display,
            density,
            memory_kb,
        })
    }

    pub fn summary(&self) -> String {
        if self.adb_state != "device" {
            return format!("adb state: {}", self.adb_state);
        }
        format!(
            "{} {} / {} / {} / Android {} (SDK {})",
            self.brand, self.model, self.codename, self.soc, self.android, self.sdk
        )
    }
}
