//! The files of the kept dishes: one small JSON file for each person, and a
//! copy of all of them every night.
//!
//! ```text
//! <dir>/saved/<sha256 of the account id>.json
//! <dir>/backup/2026-12-31/<the same names>
//! ```
//!
//! No name and no email is written. A file that cannot be read is an error and
//! is never replaced by an empty one.

use std::fs;
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const DAY: i64 = 86_400;
const VN_OFFSET: i64 = 7 * 3600;
/// The copy is made at the first look after 03:00 in Vietnam.
const BACKUP_HOUR: i64 = 3;
const BACKUPS: usize = 7;
const VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    /// The address of the dish: `nau-an/pho-bo`.
    pub key: String,
    /// When it was kept, in seconds since the Unix epoch.
    pub at: i64,
}

#[derive(Serialize, Deserialize)]
struct File {
    version: u32,
    dishes: Vec<Item>,
}

pub struct Store {
    saved: PathBuf,
    backup: PathBuf,
    /// One change at a time; a copy never sees half of one.
    lock: Mutex<()>,
}

impl Store {
    pub fn open(dir: &Path) -> io::Result<Self> {
        let store = Self {
            saved: dir.join("saved"),
            backup: dir.join("backup"),
            lock: Mutex::default(),
        };
        fs::create_dir_all(&store.saved)?;
        fs::create_dir_all(&store.backup)?;
        Ok(store)
    }

    fn hold(&self) -> MutexGuard<'_, ()> {
        self.lock.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Hashed, so that the id can hold any character and is not on the disk.
    fn path(&self, sub: &str) -> PathBuf {
        let hash = Sha256::digest(sub.as_bytes());
        let name: String = hash.iter().map(|b| format!("{b:02x}")).collect();
        self.saved.join(name + ".json")
    }

    /// Oldest first.
    pub fn items(&self, sub: &str) -> io::Result<Vec<Item>> {
        let text = match fs::read_to_string(self.path(sub)) {
            Ok(t) => t,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e),
        };
        let file: File = serde_json::from_str(&text)?;
        if file.version != VERSION {
            return Err(io::Error::new(ErrorKind::InvalidData, "unknown version"));
        }
        Ok(file.dishes)
    }

    fn write(&self, sub: &str, dishes: Vec<Item>) -> io::Result<()> {
        let path = self.path(sub);
        let text = serde_json::to_string(&File {
            version: VERSION,
            dishes,
        })?;
        let tmp = path.with_extension("tmp");
        let mut f = fs::File::create(&tmp)?;
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
        fs::rename(&tmp, &path)
    }

    /// A dish that is already there keeps its place.
    pub fn add(&self, sub: &str, key: &str, at: i64) -> io::Result<()> {
        let _held = self.hold();
        let mut items = self.items(sub)?;
        if items.iter().any(|i| i.key == key) {
            return Ok(());
        }
        items.push(Item {
            key: key.to_owned(),
            at,
        });
        self.write(sub, items)
    }

    pub fn remove(&self, sub: &str, key: &str) -> io::Result<()> {
        let _held = self.hold();
        let mut items = self.items(sub)?;
        let all = items.len();
        items.retain(|i| i.key != key);
        if items.len() == all {
            return Ok(());
        }
        self.write(sub, items)
    }

    /// Removes the file of this person. The nightly copies run out by themselves.
    pub fn erase(&self, sub: &str) -> io::Result<()> {
        let _held = self.hold();
        match fs::remove_file(self.path(sub)) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }

    /// Copies all files once a night and keeps the last [`BACKUPS`] copies.
    /// Called every hour; does nothing when tonight's copy is there.
    pub fn back_up(&self, now: i64) -> io::Result<()> {
        let local = now + VN_OFFSET;
        let to = self.backup.join(date(local.div_euclid(DAY)));
        if local.rem_euclid(DAY) < BACKUP_HOUR * 3600 || to.exists() {
            return Ok(());
        }
        // Under another name until it is whole.
        let part = self.backup.join("part");
        if part.exists() {
            fs::remove_dir_all(&part)?;
        }
        fs::create_dir(&part)?;
        {
            let _held = self.hold();
            for e in fs::read_dir(&self.saved)? {
                let path = e?.path();
                if path.extension().is_some_and(|x| x == "json")
                    && let Some(name) = path.file_name()
                {
                    fs::copy(&path, part.join(name))?;
                }
            }
        }
        fs::rename(&part, &to)?;
        let mut copies = Vec::new();
        for e in fs::read_dir(&self.backup)? {
            let e = e?;
            if e.file_name().to_str().is_some_and(is_date) {
                copies.push(e.path());
            }
        }
        copies.sort();
        let old = copies.len().saturating_sub(BACKUPS);
        copies[..old].iter().try_for_each(fs::remove_dir_all)
    }
}

fn is_date(s: &str) -> bool {
    s.len() == 10
        && s.bytes().enumerate().all(|(i, b)| match i {
            4 | 7 => b == b'-',
            _ => b.is_ascii_digit(),
        })
}

/// Days since 1970-01-01 as `2026-12-31` (Howard Hinnant's civil_from_days).
fn date(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Dir(PathBuf);
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn store(name: &str) -> (Store, Dir) {
        let dir = std::env::temp_dir().join(format!("qhealth-saved-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        (Store::open(&dir).unwrap(), Dir(dir))
    }

    fn keys(s: &Store, sub: &str) -> Vec<String> {
        s.items(sub).unwrap().into_iter().map(|i| i.key).collect()
    }

    #[test]
    fn each_person_has_a_list_of_their_own() {
        let (s, _d) = store("own");
        s.add("an", "nau-an/a", 1).unwrap();
        s.add("an", "nau-an/b", 2).unwrap();
        s.add("an", "nau-an/a", 3).unwrap();
        s.add("../binh", "nau-an/c", 4).unwrap();
        assert_eq!(keys(&s, "an"), ["nau-an/a", "nau-an/b"]);
        assert_eq!(s.items("an").unwrap()[0].at, 1);
        assert_eq!(keys(&s, "../binh"), ["nau-an/c"]);
        s.remove("an", "nau-an/a").unwrap();
        s.remove("an", "nau-an/khong-co").unwrap();
        assert_eq!(keys(&s, "an"), ["nau-an/b"]);
        s.erase("an").unwrap();
        s.erase("an").unwrap();
        assert!(keys(&s, "an").is_empty());
        assert_eq!(keys(&s, "../binh"), ["nau-an/c"]);
    }

    #[test]
    fn a_broken_file_is_not_replaced() {
        let (s, _d) = store("broken");
        for text in ["{", r#"{"version":2,"dishes":[]}"#] {
            fs::write(s.path("an"), text).unwrap();
            assert!(s.add("an", "nau-an/a", 1).is_err());
            assert_eq!(fs::read_to_string(s.path("an")).unwrap(), text);
        }
    }

    #[test]
    fn one_copy_a_night_and_seven_in_all() {
        let (s, _d) = store("copies");
        s.add("an", "nau-an/a", 1).unwrap();
        // 2026-12-31 00:00 in Vietnam.
        let midnight = 1_798_650_000;
        let names = || {
            let mut n: Vec<String> = fs::read_dir(&s.backup)
                .unwrap()
                .map(|e| e.unwrap().file_name().into_string().unwrap())
                .collect();
            n.sort();
            n
        };
        s.back_up(midnight + 2 * 3600).unwrap();
        assert!(names().is_empty(), "not before 03:00");
        fs::create_dir(s.backup.join("part")).unwrap();
        fs::create_dir(s.backup.join("cua-toi")).unwrap();
        for day in 0..9 {
            for hour in [3, 4, 23] {
                s.back_up(midnight + day * DAY + hour * 3600).unwrap();
            }
        }
        let all = names();
        assert_eq!(all.len(), 8, "{all:?}");
        assert_eq!(
            (all[0].as_str(), all[6].as_str()),
            ("2027-01-02", "2027-01-08")
        );
        assert_eq!(all[7], "cua-toi", "other folders are left alone");
        let copy = s
            .backup
            .join(&all[0])
            .join(s.path("an").file_name().unwrap());
        assert!(fs::read_to_string(copy).unwrap().contains("nau-an/a"));
    }

    #[test]
    fn dates() {
        for (days, want) in [
            (0, "1970-01-01"),
            (11_016, "2000-02-29"),
            (20_818, "2026-12-31"),
        ] {
            assert_eq!(date(days), want);
        }
    }
}
