//! PIN-locked, encrypted store for the family's sample prescriptions
//! (docs/brief/04-VAULT.md).
//!
//! - [`envelope`]: seal and open the vault file. The key comes from the
//!   six-digit PIN (Argon2id) **and** a server-side pepper file (HKDF-SHA256),
//!   so a stolen vault file alone cannot be brute-forced offline.
//! - [`data`]: what is inside (members and prescriptions), parsed from TOML
//!   and validated.
//! - [`guard`]: the persistent failure counter and lockout that make online
//!   guessing of a six-digit PIN impractical.
//!
//! The real vault file and pepper live on the server, outside this public
//! repository. Tests and the sample use fake data only.

#![forbid(unsafe_code)]

pub mod data;
pub mod envelope;
pub mod guard;
mod hex;

pub use data::{Item, Member, Prescription, VaultData};
pub use envelope::{Envelope, KdfParams, Pepper, open, seal};
pub use guard::{Guard, GuardState, Verdict};

/// Everything that can go wrong in this crate. Messages are safe to log: they
/// never contain the PIN, the pepper, a key or decrypted data.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// The PIN is not exactly six ASCII digits.
    PinFormat,
    /// Wrong PIN, wrong pepper or a modified file: the cipher refused it.
    /// The three cases are deliberately indistinguishable.
    Refused,
    /// The vault file is not a QHealth vault envelope (format, version, field).
    Format(String),
    /// The pepper file is missing, unreadable or not 64 hex digits.
    Pepper(String),
    /// The decrypted content is not valid vault TOML, or fails validation.
    Data(String),
    /// The operating system's random generator failed.
    Random,
    /// Reading or writing a file failed.
    Io(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PinFormat => f.write_str("PIN must be exactly six digits"),
            Self::Refused => f.write_str("vault refused: wrong PIN, wrong pepper or modified file"),
            Self::Format(m) => write!(f, "vault file format: {m}"),
            Self::Pepper(m) => write!(f, "pepper: {m}"),
            Self::Data(m) => write!(f, "vault data: {m}"),
            Self::Random => f.write_str("system random generator failed"),
            Self::Io(m) => write!(f, "io: {m}"),
        }
    }
}

impl std::error::Error for Error {}

/// Checks that `pin` is exactly six ASCII digits.
pub fn check_pin(pin: &str) -> Result<(), Error> {
    if pin.len() == 6 && pin.bytes().all(|b| b.is_ascii_digit()) {
        Ok(())
    } else {
        Err(Error::PinFormat)
    }
}

/// Fills `buf` from the operating system's random generator.
pub fn random(buf: &mut [u8]) -> Result<(), Error> {
    getrandom::fill(buf).map_err(|_| Error::Random)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pin_format() {
        assert!(check_pin("012345").is_ok());
        for bad in ["", "12345", "1234567", "12a456", "１２３４５６", " 12345"] {
            assert_eq!(check_pin(bad), Err(Error::PinFormat), "{bad:?}");
        }
    }
}
