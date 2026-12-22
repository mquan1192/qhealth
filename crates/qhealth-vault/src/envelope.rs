//! Sealing and opening the vault file.
//!
//! ```text
//! ikm = Argon2id(PIN, salt, m, t, p) -> 32 bytes
//! key = HKDF-SHA256(salt = pepper, ikm).expand("qhealth vault v1 key") -> 32 bytes
//! ct  = XChaCha20-Poly1305(key, nonce 24 bytes, plaintext, aad = header)
//! ```
//!
//! The file is JSON (hex fields) so it can be inspected and backed up as text.
//! The header (format, version, KDF parameters, salt) is bound to the
//! ciphertext as associated data: changing any of it makes opening fail.

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use hkdf::Hkdf;
use serde::{Deserialize, Serialize};
use sha2::Sha256;

use crate::{Error, check_pin, hex, random};

/// The `format` field of every vault file.
pub const FORMAT: &str = "qhealth-vault";
/// The only version this build writes and reads.
pub const VERSION: u32 = 1;
const HKDF_INFO: &[u8] = b"qhealth vault v1 key";
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 24;
const KEY_LEN: usize = 32;
const PEPPER_LEN: usize = 32;

/// Argon2id cost parameters, stored in the file so they can be raised later.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct KdfParams {
    /// Memory in KiB.
    pub m: u32,
    /// Passes.
    pub t: u32,
    /// Lanes.
    pub p: u32,
}

impl KdfParams {
    /// Production cost: 64 MiB, 3 passes, 1 lane (about 0.2–0.5 s on a small
    /// server). Together with the lockout this keeps guessing impractical.
    pub const DEFAULT: Self = Self {
        m: 64 * 1024,
        t: 3,
        p: 1,
    };
    /// Cheapest cost Argon2 accepts; for tests only.
    pub const TEST: Self = Self { m: 8, t: 1, p: 1 };

    /// Refuses parameters that are absurdly low (a downgraded file) or high
    /// (a file that would exhaust memory). Tests may use [`Self::TEST`].
    fn check(self) -> Result<(), Error> {
        let sane = self.p >= 1 && self.p <= 8 && self.t >= 1 && self.t <= 20;
        let memory = self.m >= 8 * self.p && self.m <= 1024 * 1024;
        if sane && memory {
            Ok(())
        } else {
            Err(Error::Format("KDF parameters out of range".into()))
        }
    }
}

/// The server-side secret mixed into the key. 32 random bytes, kept in a file
/// readable only by the service user, outside the data directory and outside
/// any backup of the vault file.
#[derive(Clone)]
pub struct Pepper([u8; PEPPER_LEN]);

/// Name of the pepper's environment variable, usable in `concat!`.
macro_rules! env_var {
    () => {
        "QHEALTH_VAULT_PEPPER"
    };
}

impl Pepper {
    /// A new random pepper.
    pub fn generate() -> Result<Self, Error> {
        let mut bytes = [0u8; PEPPER_LEN];
        random(&mut bytes)?;
        Ok(Self(bytes))
    }

    /// Parses the pepper file content: 64 hex digits, surrounding whitespace
    /// ignored.
    /// Reads 64 hex digits. Also accepts the line of an environment file,
    /// `QHEALTH_VAULT_PEPPER=<hex>`, so the operator keeps one copy.
    pub fn parse(text: &str) -> Result<Self, Error> {
        // An environment file may hold other variables too.
        let text = text
            .lines()
            .find_map(|l| l.trim().strip_prefix(concat!(env_var!(), "=")))
            .unwrap_or(text);
        let bytes = hex::decode(text.trim())
            .ok_or_else(|| Error::Pepper("not hex".into()))?
            .try_into()
            .map_err(|_| Error::Pepper("must be 64 hex digits (32 bytes)".into()))?;
        Ok(Self(bytes))
    }

    /// The pepper file content.
    pub fn to_file_text(&self) -> String {
        let mut s = hex::encode(&self.0);
        s.push('\n');
        s
    }

    /// The pepper as one line of an environment file for systemd's
    /// `EnvironmentFile` (`QHEALTH_VAULT_PEPPER=<hex>`).
    pub fn to_env_line(&self) -> String {
        format!("{}={}\n", Self::ENV, hex::encode(&self.0))
    }

    /// The environment variable the server reads the pepper from.
    pub const ENV: &'static str = env_var!();
}

impl std::fmt::Debug for Pepper {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Pepper(..)")
    }
}

/// The vault file as stored on disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Envelope {
    pub format: String,
    pub v: u32,
    pub kdf: Kdf,
    pub nonce: String,
    pub ct: String,
}

/// The KDF header of an [`Envelope`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kdf {
    pub alg: String,
    #[serde(flatten)]
    pub params: KdfParams,
    pub salt: String,
}

impl Envelope {
    /// Parses the vault file text.
    pub fn parse(text: &str) -> Result<Self, Error> {
        let env: Self = serde_json::from_str(text).map_err(|e| Error::Format(e.to_string()))?;
        if env.format != FORMAT {
            return Err(Error::Format("not a qhealth-vault file".into()));
        }
        if env.v != VERSION {
            return Err(Error::Format(format!("unsupported version {}", env.v)));
        }
        if env.kdf.alg != "argon2id" {
            return Err(Error::Format("unsupported KDF".into()));
        }
        env.kdf.params.check()?;
        Ok(env)
    }

    /// The vault file text.
    pub fn to_file_text(&self) -> String {
        let mut s = serde_json::to_string_pretty(self).expect("envelope serialises");
        s.push('\n');
        s
    }

    /// The associated data: every header field, in a fixed order.
    fn aad(&self) -> Vec<u8> {
        let p = self.kdf.params;
        format!(
            "{}|{}|{}|{}|{}|{}|{}",
            self.format, self.v, self.kdf.alg, p.m, p.t, p.p, self.kdf.salt
        )
        .into_bytes()
    }
}

fn derive_key(
    pin: &str,
    salt: &[u8],
    params: KdfParams,
    pepper: &Pepper,
) -> Result<[u8; KEY_LEN], Error> {
    let argon_params = Params::new(params.m, params.t, params.p, Some(KEY_LEN))
        .map_err(|e| Error::Format(format!("KDF parameters: {e}")))?;
    let mut ikm = [0u8; KEY_LEN];
    Argon2::new(Algorithm::Argon2id, Version::V0x13, argon_params)
        .hash_password_into(pin.as_bytes(), salt, &mut ikm)
        .map_err(|e| Error::Format(format!("KDF: {e}")))?;
    let mut key = [0u8; KEY_LEN];
    Hkdf::<Sha256>::new(Some(&pepper.0), &ikm)
        .expand(HKDF_INFO, &mut key)
        .map_err(|_| Error::Format("HKDF length".into()))?;
    ikm.fill(0);
    Ok(key)
}

/// Encrypts `plaintext` under `pin` and `pepper` with a fresh salt and nonce.
pub fn seal(
    plaintext: &[u8],
    pin: &str,
    pepper: &Pepper,
    params: KdfParams,
) -> Result<Envelope, Error> {
    check_pin(pin)?;
    params.check()?;
    let mut salt = [0u8; SALT_LEN];
    let mut nonce = [0u8; NONCE_LEN];
    random(&mut salt)?;
    random(&mut nonce)?;
    let mut env = Envelope {
        format: FORMAT.into(),
        v: VERSION,
        kdf: Kdf {
            alg: "argon2id".into(),
            params,
            salt: hex::encode(&salt),
        },
        nonce: hex::encode(&nonce),
        ct: String::new(),
    };
    let mut key = derive_key(pin, &salt, params, pepper)?;
    let cipher = XChaCha20Poly1305::new(&key.into());
    key.fill(0);
    let aad = env.aad();
    let ct = cipher
        .encrypt(
            &XNonce::from(nonce),
            Payload {
                msg: plaintext,
                aad: &aad,
            },
        )
        .map_err(|_| Error::Format("encryption failed".into()))?;
    env.ct = hex::encode(&ct);
    Ok(env)
}

/// Decrypts the envelope. A wrong PIN, a wrong pepper and a modified file all
/// give [`Error::Refused`].
pub fn open(env: &Envelope, pin: &str, pepper: &Pepper) -> Result<Vec<u8>, Error> {
    check_pin(pin)?;
    env.kdf.params.check()?;
    let salt = hex::decode(&env.kdf.salt)
        .filter(|s| s.len() == SALT_LEN)
        .ok_or_else(|| Error::Format("salt".into()))?;
    let nonce: [u8; NONCE_LEN] = hex::decode(&env.nonce)
        .and_then(|n| n.try_into().ok())
        .ok_or_else(|| Error::Format("nonce".into()))?;
    let ct = hex::decode(&env.ct).ok_or_else(|| Error::Format("ciphertext".into()))?;
    let mut key = derive_key(pin, &salt, env.kdf.params, pepper)?;
    let cipher = XChaCha20Poly1305::new(&key.into());
    key.fill(0);
    let aad = env.aad();
    cipher
        .decrypt(
            &XNonce::from(nonce),
            Payload {
                msg: &ct,
                aad: &aad,
            },
        )
        .map_err(|_| Error::Refused)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pepper() -> Pepper {
        Pepper::parse(&"ab".repeat(32)).unwrap()
    }

    #[test]
    fn pepper_reads_hex_and_env_line() {
        let p = Pepper::generate().unwrap();
        assert_eq!(Pepper::parse(&p.to_file_text()).unwrap().0, p.0);
        let line = p.to_env_line();
        assert!(line.starts_with("QHEALTH_VAULT_PEPPER="));
        assert_eq!(Pepper::parse(&line).unwrap().0, p.0);
        let shared = format!("OTHER_VAR=abcd\n{line}THIRD=x\n");
        assert_eq!(Pepper::parse(&shared).unwrap().0, p.0);
        assert!(Pepper::parse("OTHER_VAR=abcd").is_err());
    }

    #[test]
    fn seal_then_open() {
        let env = seal(b"hello", "123456", &pepper(), KdfParams::TEST).unwrap();
        let text = env.to_file_text();
        let parsed = Envelope::parse(&text).unwrap();
        assert_eq!(open(&parsed, "123456", &pepper()).unwrap(), b"hello");
        assert!(!text.contains("hello"));
    }

    #[test]
    fn wrong_pin_wrong_pepper_and_tamper_are_refused() {
        let env = seal(b"hello", "123456", &pepper(), KdfParams::TEST).unwrap();
        assert_eq!(open(&env, "123457", &pepper()), Err(Error::Refused));
        let other = Pepper::parse(&"cd".repeat(32)).unwrap();
        assert_eq!(open(&env, "123456", &other), Err(Error::Refused));

        let mut tampered = env.clone();
        tampered.kdf.params.t = 2;
        assert_eq!(open(&tampered, "123456", &pepper()), Err(Error::Refused));

        let mut flipped = env.clone();
        let last = flipped.ct.pop().unwrap();
        flipped.ct.push(if last == '0' { '1' } else { '0' });
        assert_eq!(open(&flipped, "123456", &pepper()), Err(Error::Refused));
    }

    #[test]
    fn fresh_salt_and_nonce_each_time() {
        let a = seal(b"x", "000000", &pepper(), KdfParams::TEST).unwrap();
        let b = seal(b"x", "000000", &pepper(), KdfParams::TEST).unwrap();
        assert_ne!(a.kdf.salt, b.kdf.salt);
        assert_ne!(a.nonce, b.nonce);
        assert_ne!(a.ct, b.ct);
    }

    #[test]
    fn rejects_bad_files_and_pins() {
        assert!(matches!(Envelope::parse("{}"), Err(Error::Format(_))));
        let mut env = seal(b"x", "000000", &pepper(), KdfParams::TEST).unwrap();
        env.kdf.params.m = 4 * 1024 * 1024;
        assert!(matches!(
            Envelope::parse(&env.to_file_text()),
            Err(Error::Format(_))
        ));
        assert_eq!(
            seal(b"x", "12345", &pepper(), KdfParams::TEST).err(),
            Some(Error::PinFormat)
        );
        assert!(Pepper::parse("abcd").is_err());
        assert!(Pepper::parse(&format!("  {}\n", "0f".repeat(32))).is_ok());
    }
}
