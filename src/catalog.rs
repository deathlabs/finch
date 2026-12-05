use std::fs;
use std::path::Path;

use chrono::NaiveDate;

use crate::error::Error;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Scanner {
    Zap,
    Grype,
    Semgrep,
}

pub const SCANNERS: &[Scanner] = &[Scanner::Zap, Scanner::Grype, Scanner::Semgrep];

impl Scanner {
    pub fn find(name: &str) -> Result<Self, Error> {
        SCANNERS
            .iter()
            .copied()
            .find(|scanner| scanner.name().eq_ignore_ascii_case(name.trim()))
            .ok_or_else(|| Error::Invalid(format!("expected a supported scanner, got {name:?}")))
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Zap => "ZAP",
            Self::Grype => "Grype",
            Self::Semgrep => "Semgrep",
        }
    }

    pub fn normalize_rule(self, rule: &str) -> Result<String, Error> {
        let rule: &str = rule.trim();
        let invalid = || {
            Error::Invalid(format!(
                "expected a valid {} rule ID, got {rule:?}",
                self.name()
            ))
        };
        if rule.is_empty() {
            return Err(invalid());
        }
        match self {
            Self::Zap if rule.bytes().all(|byte| byte.is_ascii_digit()) => {
                let normalized: &str = rule.trim_start_matches('0');
                Ok(if normalized.is_empty() {
                    "0"
                } else {
                    normalized
                }
                .to_owned())
            }
            Self::Grype
                if (3..=63).contains(&rule.len())
                    && rule.as_bytes()[0].is_ascii_alphanumeric()
                    && rule.contains('-')
                    && rule
                        .bytes()
                        .all(|byte| is_identifier_byte(byte) || byte == b':') =>
            {
                if rule[..4.min(rule.len())].eq_ignore_ascii_case("CVE-") {
                    Ok(rule.to_ascii_uppercase())
                } else {
                    Ok(rule.to_owned())
                }
            }
            Self::Semgrep if rule.bytes().all(is_identifier_byte) => Ok(rule.to_owned()),
            _ => Err(invalid()),
        }
    }
}

pub(crate) struct RuleCatalog {
    pub(crate) ids: Vec<String>,
    pub(crate) snapshot_date: Option<NaiveDate>,
}

impl RuleCatalog {
    pub(crate) fn load(scanner: Scanner, path: &Path) -> Result<Self, Error> {
        let name: &str = scanner.name();
        let contents: String = fs::read_to_string(path).map_err(|error| {
            Error::Invalid(format!(
                "expected a readable {name} rules file at {}: {error}",
                path.display()
            ))
        })?;
        let mut ids: Vec<String> = Vec::new();
        let mut snapshot_date: Option<NaiveDate> = None;
        for (index, line) in contents.trim_start_matches('\u{feff}').lines().enumerate() {
            let line: &str = line.trim();
            let line_number: usize = index + 1;
            if let Some(date) = line.strip_prefix("# snapshot-date=") {
                snapshot_date =
                    Some(NaiveDate::parse_from_str(date, "%Y-%m-%d").map_err(|_| {
                        Error::Invalid(format!(
                            "{}:{line_number}: expected a snapshot date in YYYY-MM-DD format",
                            path.display()
                        ))
                    })?);
            } else if !line.is_empty() && !line.starts_with('#') {
                ids.push(scanner.normalize_rule(line).map_err(|error| {
                    Error::Invalid(format!("{}:{line_number}: {error}", path.display()))
                })?);
            }
        }
        if ids.is_empty() {
            return Err(Error::Invalid(format!(
                "expected at least one {name} rule ID in {}",
                path.display()
            )));
        }
        ids.sort_unstable();
        ids.dedup();
        Ok(Self { ids, snapshot_date })
    }

    pub(crate) fn matching_ids(&self, prefix: &str) -> &[String] {
        let start: usize = self.ids.partition_point(|id| id.as_str() < prefix);
        let matches: &[String] = &self.ids[start..];
        let end: usize = matches.partition_point(|id| id.starts_with(prefix));
        &matches[..end]
    }
}

fn is_identifier_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_and_normalizes_catalog_rules() {
        assert_eq!(Scanner::Zap.normalize_rule("010038").unwrap(), "10038");
        assert_eq!(Scanner::Zap.normalize_rule("000").unwrap(), "0");
        assert!(Scanner::Zap.normalize_rule("+10038").is_err());

        assert_eq!(
            Scanner::Grype.normalize_rule("cve-2021-44228").unwrap(),
            "CVE-2021-44228"
        );
        assert_eq!(
            Scanner::Grype.normalize_rule("GHSA-a_b.c").unwrap(),
            "GHSA-a_b.c"
        );
        assert!(Scanner::Grype.normalize_rule("GHSA").is_err());
        assert!(Scanner::Grype.normalize_rule("GHSA/a-b").is_err());
        assert!(Scanner::Grype.normalize_rule("-bad").is_err());
        assert!(
            Scanner::Semgrep
                .normalize_rule("python.security.xss")
                .is_ok()
        );
        assert!(Scanner::Semgrep.normalize_rule("two words").is_err());
    }
}
