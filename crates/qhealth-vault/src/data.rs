//! What the vault holds: family members and their sample prescriptions.
//!
//! The owner edits a plain TOML file on a trusted machine, seals it with
//! `qhealth vault seal`, and deletes the plain copy. See
//! `config/example/vault-sample.toml` (fake data).

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::Error;

/// The decrypted vault.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VaultData {
    #[serde(default)]
    pub members: Vec<Member>,
    #[serde(default)]
    pub prescriptions: Vec<Prescription>,
}

/// A family member.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Member {
    /// Short id used by prescriptions (`bo`, `me`, `con-1`).
    pub id: String,
    /// Display name.
    pub name: String,
    #[serde(default)]
    pub birth_year: Option<u16>,
    /// Allergies, chronic conditions: shown on top of the member's list.
    #[serde(default)]
    pub notes: String,
}

/// One prescription.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prescription {
    pub member: String,
    pub title: String,
    /// `YYYY-MM-DD`.
    pub date: String,
    #[serde(default)]
    pub doctor: String,
    #[serde(default)]
    pub place: String,
    #[serde(default)]
    pub diagnosis: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub notes: String,
    pub items: Vec<Item>,
}

/// One medicine line of a prescription.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    /// Name and strength as written on the prescription.
    pub drug: String,
    #[serde(default)]
    pub dose: String,
    #[serde(default)]
    pub schedule: String,
    #[serde(default)]
    pub duration: String,
    #[serde(default)]
    pub note: String,
}

impl VaultData {
    /// Parses and validates vault TOML.
    pub fn parse(text: &str) -> Result<Self, Error> {
        let data: Self = toml::from_str(text).map_err(|e| Error::Data(e.to_string()))?;
        data.validate()?;
        Ok(data)
    }

    /// The TOML text of this vault.
    pub fn to_toml(&self) -> String {
        toml::to_string_pretty(self).expect("vault serialises")
    }

    /// Member ids unique and non-empty; every prescription names a member,
    /// has a `YYYY-MM-DD` date and at least one item.
    pub fn validate(&self) -> Result<(), Error> {
        let mut ids = HashSet::new();
        for m in &self.members {
            if m.id.trim().is_empty() || m.name.trim().is_empty() {
                return Err(Error::Data("member with empty id or name".into()));
            }
            if !ids.insert(m.id.as_str()) {
                return Err(Error::Data(format!("duplicate member id {:?}", m.id)));
            }
        }
        for (i, p) in self.prescriptions.iter().enumerate() {
            let at = format!("prescription {} ({:?})", i + 1, p.title);
            if !ids.contains(p.member.as_str()) {
                return Err(Error::Data(format!("{at}: unknown member {:?}", p.member)));
            }
            if !is_date(&p.date) {
                return Err(Error::Data(format!("{at}: date must be YYYY-MM-DD")));
            }
            if p.items.is_empty() {
                return Err(Error::Data(format!("{at}: no items")));
            }
            if p.items.iter().any(|it| it.drug.trim().is_empty()) {
                return Err(Error::Data(format!("{at}: item without drug name")));
            }
        }
        Ok(())
    }

    /// Prescriptions of one member, newest first.
    pub fn for_member(&self, id: &str) -> Vec<&Prescription> {
        let mut list: Vec<_> = self
            .prescriptions
            .iter()
            .filter(|p| p.member == id)
            .collect();
        list.sort_by(|a, b| b.date.cmp(&a.date));
        list
    }
}

fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let digits = |r: std::ops::Range<usize>| b[r].iter().all(u8::is_ascii_digit);
    if !(digits(0..4) && digits(5..7) && digits(8..10)) {
        return false;
    }
    let month: u8 = s[5..7].parse().unwrap_or(0);
    let day: u8 = s[8..10].parse().unwrap_or(0);
    (1..=12).contains(&month) && (1..=31).contains(&day)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../../../config/example/vault-sample.toml");

    #[test]
    fn sample_is_valid_and_round_trips() {
        let data = VaultData::parse(SAMPLE).unwrap();
        assert!(!data.members.is_empty());
        assert!(!data.prescriptions.is_empty());
        let again = VaultData::parse(&data.to_toml()).unwrap();
        assert_eq!(data, again);
        let first = &data.members[0].id;
        let list = data.for_member(first);
        assert!(list.windows(2).all(|w| w[0].date >= w[1].date));
    }

    #[test]
    fn validation_errors() {
        let bad_member = "[[prescriptions]]\nmember='x'\ntitle='t'\ndate='2026-01-01'\n[[prescriptions.items]]\ndrug='d'\n";
        assert!(
            matches!(VaultData::parse(bad_member), Err(Error::Data(m)) if m.contains("unknown member"))
        );
        let bad_date = "[[members]]\nid='x'\nname='X'\n[[prescriptions]]\nmember='x'\ntitle='t'\ndate='2026-13-01'\n[[prescriptions.items]]\ndrug='d'\n";
        assert!(matches!(VaultData::parse(bad_date), Err(Error::Data(m)) if m.contains("date")));
        let dup = "[[members]]\nid='x'\nname='X'\n[[members]]\nid='x'\nname='Y'\n";
        assert!(matches!(VaultData::parse(dup), Err(Error::Data(m)) if m.contains("duplicate")));
        assert!(matches!(
            VaultData::parse("unknown = 1"),
            Err(Error::Data(_))
        ));
    }

    #[test]
    fn dates() {
        assert!(is_date("2026-12-19"));
        for bad in [
            "2026-1-19",
            "2026/12/19",
            "2026-00-10",
            "2026-12-32",
            "20261219xx",
        ] {
            assert!(!is_date(bad), "{bad}");
        }
    }
}
