use std::sync::OnceLock;

use regex::Regex;

fn key_value() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)\b(serial(?:no)?|imei|meid|iccid|msisdn|android[_-]?id|adb_?id)\b\s*[:=]\s*\S+",
        )
        .expect("valid redaction regex")
    })
}

/// Removes the phone's serial and obvious personal identifiers from text before it is printed,
/// written to a bundle or pasted into a tracker command.
#[derive(Debug, Clone, Default)]
pub struct Redactor {
    secrets: Vec<String>,
}

impl Redactor {
    pub fn new<I: IntoIterator<Item = String>>(secrets: I) -> Self {
        let mut secrets: Vec<String> = secrets
            .into_iter()
            .map(|s| s.trim().to_string())
            .filter(|s| s.len() >= 6)
            .collect();
        // Longest first so a serial is replaced before any prefix of it.
        secrets.sort_by_key(|s| std::cmp::Reverse(s.len()));
        Self { secrets }
    }

    pub fn redact(&self, text: &str) -> String {
        let mut out = text.to_string();
        for secret in &self.secrets {
            if !secret.is_empty() {
                out = out.replace(secret, "<redacted>");
            }
        }
        key_value().replace_all(&out, "$1=<redacted>").into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hides_the_serial_and_key_values() {
        let r = Redactor::new(vec!["SERIAL123456".to_string()]);
        let out = r.redact("serialno=SERIAL123456 imei: 123456789012345");
        assert!(!out.contains("SERIAL123456"), "{out}");
        assert!(out.contains("<redacted>"), "{out}");
    }

    #[test]
    fn leaves_hashes_alone() {
        let r = Redactor::new(Vec::<String>::new());
        let hash = "644a421f17ba291ee72180ef4cff139d16e842f0073ca25116f6086b0740d26a";
        assert_eq!(r.redact(hash), hash);
    }
}
