//! Online-guessing guard for the six-digit PIN.
//!
//! One global counter of consecutive failures, persisted to a small JSON file
//! so a restart does not reset it. The first [`FREE_FAILURES`] failures cost
//! nothing; after that each failure locks the vault for 1, 2, 4, … minutes, up
//! to [`MAX_LOCK_SECS`]. A success resets the counter.
//!
//! With this schedule an attacker gets about 14 guesses in the first day and
//! one per day after that: finding one PIN among 1,000,000 is out of reach.
//! The price is that someone who keeps guessing also keeps the family locked
//! out; the operator clears it with `qhealth vault reset-guard`.

use serde::{Deserialize, Serialize};

use crate::Error;

/// Failures allowed before the first lock.
pub const FREE_FAILURES: u32 = 3;
/// Longest lock: 24 hours.
pub const MAX_LOCK_SECS: u64 = 24 * 60 * 60;

/// What the guard says about an attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// The attempt may proceed.
    Allowed,
    /// Locked; seconds until the next attempt is allowed.
    Locked(u64),
}

/// The persisted state.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuardState {
    /// Consecutive failures since the last success.
    pub failures: u32,
    /// Unix time (seconds) before which attempts are refused.
    pub locked_until: u64,
}

/// The guard and the file it persists to.
#[derive(Debug)]
pub struct Guard {
    path: Option<std::path::PathBuf>,
    state: GuardState,
}

impl Guard {
    /// A guard kept in memory only (tests).
    pub fn in_memory() -> Self {
        Self {
            path: None,
            state: GuardState::default(),
        }
    }

    /// A fresh state that will be saved to `path` (used to reset).
    pub fn fresh_at(path: impl Into<std::path::PathBuf>) -> Self {
        Self {
            path: Some(path.into()),
            state: GuardState::default(),
        }
    }

    /// Loads the guard from `path`. A missing file is a fresh state. An
    /// unreadable or corrupt file is an error: failing closed is better than
    /// silently resetting the counter.
    pub fn load(path: impl Into<std::path::PathBuf>) -> Result<Self, Error> {
        let path = path.into();
        let state = match std::fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text)
                .map_err(|e| Error::Io(format!("guard file {}: {e}", path.display())))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => GuardState::default(),
            Err(e) => return Err(Error::Io(format!("guard file {}: {e}", path.display()))),
        };
        Ok(Self {
            path: Some(path),
            state,
        })
    }

    /// The current state.
    pub fn state(&self) -> GuardState {
        self.state
    }

    /// May an attempt be made at `now` (Unix seconds)?
    pub fn check(&self, now: u64) -> Verdict {
        if now < self.state.locked_until {
            // Capped: a clock that jumped backwards cannot lock for longer
            // than the longest lock.
            Verdict::Locked((self.state.locked_until - now).min(MAX_LOCK_SECS))
        } else {
            Verdict::Allowed
        }
    }

    /// Records a failed attempt at `now` and persists it before returning.
    /// Returns the new verdict.
    pub fn fail(&mut self, now: u64) -> Result<Verdict, Error> {
        self.state.failures = self.state.failures.saturating_add(1);
        let lock = lock_secs(self.state.failures);
        if lock > 0 {
            self.state.locked_until = now.saturating_add(lock);
        }
        self.save()?;
        Ok(self.check(now))
    }

    /// Records a success: the counter goes back to zero.
    pub fn succeed(&mut self) -> Result<(), Error> {
        if self.state != GuardState::default() {
            self.state = GuardState::default();
            self.save()?;
        }
        Ok(())
    }

    /// Clears the counter and any lock (operator command).
    pub fn reset(&mut self) -> Result<(), Error> {
        self.state = GuardState::default();
        self.save()
    }

    fn save(&self) -> Result<(), Error> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        let text = serde_json::to_string(&self.state).expect("state serialises");
        let tmp = path.with_extension("tmp");
        let io = |e: std::io::Error| Error::Io(format!("guard file {}: {e}", path.display()));
        {
            use std::io::Write;
            let mut f = std::fs::File::create(&tmp).map_err(io)?;
            f.write_all(text.as_bytes()).map_err(io)?;
            f.sync_all().map_err(io)?;
        }
        std::fs::rename(&tmp, path).map_err(io)
    }
}

/// Lock length after `failures` consecutive failures.
pub fn lock_secs(failures: u32) -> u64 {
    if failures <= FREE_FAILURES {
        return 0;
    }
    let exp = (failures - FREE_FAILURES - 1).min(20);
    (60u64 << exp).min(MAX_LOCK_SECS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schedule() {
        assert_eq!(lock_secs(0), 0);
        assert_eq!(lock_secs(3), 0);
        assert_eq!(lock_secs(4), 60);
        assert_eq!(lock_secs(5), 120);
        assert_eq!(lock_secs(14), 60 * 1024);
        assert_eq!(lock_secs(15), MAX_LOCK_SECS);
        assert_eq!(lock_secs(u32::MAX), MAX_LOCK_SECS);
    }

    #[test]
    fn guesses_per_day_stay_small() {
        // Attacker who retries the moment each lock ends.
        let mut g = Guard::in_memory();
        let mut now = 0u64;
        let mut guesses = 0;
        while now < 24 * 60 * 60 {
            if let Verdict::Locked(wait) = g.check(now) {
                now += wait;
                continue;
            }
            g.fail(now).unwrap();
            guesses += 1;
        }
        assert!(guesses <= 15, "{guesses} guesses in the first day");
    }

    #[test]
    fn lock_and_success() {
        let mut g = Guard::in_memory();
        for _ in 0..3 {
            assert_eq!(g.fail(100).unwrap(), Verdict::Allowed);
        }
        assert_eq!(g.fail(100).unwrap(), Verdict::Locked(60));
        assert_eq!(g.check(159), Verdict::Locked(1));
        assert_eq!(g.check(160), Verdict::Allowed);
        g.succeed().unwrap();
        assert_eq!(g.state(), GuardState::default());
    }

    #[test]
    fn persists_across_restart() {
        let dir = std::env::temp_dir().join(format!("qhealth-guard-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("guard.json");
        let _ = std::fs::remove_file(&path);
        {
            let mut g = Guard::load(&path).unwrap();
            for _ in 0..5 {
                g.fail(1_000).unwrap();
            }
        }
        let g = Guard::load(&path).unwrap();
        assert_eq!(g.state().failures, 5);
        assert_eq!(g.check(1_000), Verdict::Locked(120));
        std::fs::write(&path, "not json").unwrap();
        assert!(Guard::load(&path).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
