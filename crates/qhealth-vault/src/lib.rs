//! Encrypted store for the family's sample prescriptions
//! (docs/brief/04-VAULT.md).
//!
//! - [`envelope`]: seal and open the vault file. The key comes from a secret of
//!   the server (the pepper), so a stolen vault file alone cannot be read.
//! - [`data`]: what is inside (members and prescriptions), parsed from TOML
//!   and validated.
//!
//! Who may read the vault is decided by the sign-in, outside this crate.
//!
//! The real vault file and pepper live on the server, outside this public
//! repository. Tests and the sample use fake data only.

#![forbid(unsafe_code)]

pub mod data;
pub mod envelope;
mod hex;

pub use data::{Item, Member, Prescription, VaultData};
pub use envelope::{Envelope, Pepper, open, seal};

/// Everything that can go wrong in this crate. Messages are safe to log: they
/// never contain the pepper, a key or decrypted data.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// Wrong pepper or a modified file: the cipher refused it.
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
            Self::Refused => f.write_str("vault refused: wrong pepper or modified file"),
            Self::Format(m) => write!(f, "vault file format: {m}"),
            Self::Pepper(m) => write!(f, "pepper: {m}"),
            Self::Data(m) => write!(f, "vault data: {m}"),
            Self::Random => f.write_str("system random generator failed"),
            Self::Io(m) => write!(f, "io: {m}"),
        }
    }
}

impl std::error::Error for Error {}

/// Fills `buf` from the operating system's random generator.
pub fn random(buf: &mut [u8]) -> Result<(), Error> {
    getrandom::fill(buf).map_err(|_| Error::Random)
}
