//! Sealing and opening the vault file.
//!
//! ```text
//! key = HKDF-SHA256(salt, ikm = pepper).expand("qhealth vault v2 key") -> 32 bytes
//! ct  = XChaCha20-Poly1305(key, nonce 24 bytes, plaintext, aad = header)
//! ```
//!
//! The pepper is 32 random bytes, so the key needs no slow derivation. Files of
//! version 1 (up to 0.1.15) also needed a PIN; this build refuses them by name.
//!
//! The file is JSON (hex fields) so it can be inspected and backed up as text.
//! The header (format, version, KDF, salt) is bound to the ciphertext as
//! associated data: changing any of it makes opening fail.

use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use hkdf::Hkdf;
use serde::{Deserialize, Serialize};
use sha2::Sha256;

use crate::{Error, hex, random};

/// The `format` field of every vault file.
pub const FORMAT: &str = "qhealth-vault";
/// The only version this build writes and reads.
pub const VERSION: u32 = 2;
const ALG: &str = "hkdf-sha256";
const HKDF_INFO: &[u8] = b"qhealth vault v2 key";
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 24;
const KEY_LEN: usize = 32;
const PEPPER_LEN: usize = 32;

/// The server-side secret the key comes from: whoever has it and the vault file
/// can read the vault. 32 random bytes, kept in a file readable only by the
/// service, outside the data directory and outside any backup of the vault file.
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
    pub salt: String,
}

impl Envelope {
    /// Parses the vault file text.
    pub fn parse(text: &str) -> Result<Self, Error> {
        // The version first: an older file has other fields.
        #[derive(Deserialize)]
        struct Head {
            v: u32,
        }
        let bad = |e: serde_json::Error| Error::Format(e.to_string());
        if serde_json::from_str::<Head>(text).map_err(bad)?.v == 1 {
            return Err(Error::Format(
                "made with a PIN by version 0.1.15 or older; open it with that version and seal it again".into(),
            ));
        }
        let env: Self = serde_json::from_str(text).map_err(bad)?;
        if env.format != FORMAT {
            return Err(Error::Format("not a qhealth-vault file".into()));
        }
        if env.v != VERSION {
            return Err(Error::Format(format!("unsupported version {}", env.v)));
        }
        if env.kdf.alg != ALG {
            return Err(Error::Format("unsupported KDF".into()));
        }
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
        format!(
            "{}|{}|{}|{}",
            self.format, self.v, self.kdf.alg, self.kdf.salt
        )
        .into_bytes()
    }
}

fn derive_key(salt: &[u8], pepper: &Pepper) -> Result<[u8; KEY_LEN], Error> {
    let mut key = [0u8; KEY_LEN];
    Hkdf::<Sha256>::new(Some(salt), &pepper.0)
        .expand(HKDF_INFO, &mut key)
        .map_err(|_| Error::Format("HKDF length".into()))?;
    Ok(key)
}

/// Encrypts `plaintext` under `pepper` with a fresh salt and nonce.
pub fn seal(plaintext: &[u8], pepper: &Pepper) -> Result<Envelope, Error> {
    let mut salt = [0u8; SALT_LEN];
    let mut nonce = [0u8; NONCE_LEN];
    random(&mut salt)?;
    random(&mut nonce)?;
    let mut env = Envelope {
        format: FORMAT.into(),
        v: VERSION,
        kdf: Kdf {
            alg: ALG.into(),
            salt: hex::encode(&salt),
        },
        nonce: hex::encode(&nonce),
        ct: String::new(),
    };
    let mut key = derive_key(&salt, pepper)?;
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

/// Decrypts the envelope. A wrong pepper and a modified file both give
/// [`Error::Refused`].
pub fn open(env: &Envelope, pepper: &Pepper) -> Result<Vec<u8>, Error> {
    let salt = hex::decode(&env.kdf.salt)
        .filter(|s| s.len() == SALT_LEN)
        .ok_or_else(|| Error::Format("salt".into()))?;
    let nonce: [u8; NONCE_LEN] = hex::decode(&env.nonce)
        .and_then(|n| n.try_into().ok())
        .ok_or_else(|| Error::Format("nonce".into()))?;
    let ct = hex::decode(&env.ct).ok_or_else(|| Error::Format("ciphertext".into()))?;
    let mut key = derive_key(&salt, pepper)?;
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
        let env = seal(b"hello", &pepper()).unwrap();
        let text = env.to_file_text();
        let parsed = Envelope::parse(&text).unwrap();
        assert_eq!(open(&parsed, &pepper()).unwrap(), b"hello");
        assert!(!text.contains("hello"));
    }

    #[test]
    fn wrong_pepper_and_tamper_are_refused() {
        let env = seal(b"hello", &pepper()).unwrap();
        let other = Pepper::parse(&"cd".repeat(32)).unwrap();
        assert_eq!(open(&env, &other), Err(Error::Refused));

        let flip = |s: &mut String| {
            let last = s.pop().unwrap();
            s.push(if last == '0' { '1' } else { '0' });
        };
        let changes: [fn(&mut Envelope) -> &mut String; 3] =
            [|e| &mut e.ct, |e| &mut e.nonce, |e| &mut e.kdf.salt];
        for field in changes {
            let mut bad = env.clone();
            flip(field(&mut bad));
            assert_eq!(open(&bad, &pepper()), Err(Error::Refused));
        }
        let mut header = env.clone();
        header.v = 3;
        assert_eq!(open(&header, &pepper()), Err(Error::Refused));
    }

    #[test]
    fn fresh_salt_and_nonce_each_time() {
        let a = seal(b"x", &pepper()).unwrap();
        let b = seal(b"x", &pepper()).unwrap();
        assert_ne!(a.kdf.salt, b.kdf.salt);
        assert_ne!(a.nonce, b.nonce);
        assert_ne!(a.ct, b.ct);
    }

    #[test]
    fn rejects_bad_files() {
        assert!(matches!(Envelope::parse("{}"), Err(Error::Format(_))));
        let old = r#"{"format":"qhealth-vault","v":1,"kdf":{"alg":"argon2id","m":65536,"t":3,"p":1,"salt":"00"},"nonce":"00","ct":"00"}"#;
        assert!(matches!(Envelope::parse(old), Err(Error::Format(m)) if m.contains("PIN")));
        let new = seal(b"x", &pepper()).unwrap().to_file_text();
        let later = new.replace("\"v\": 2", "\"v\": 3");
        assert!(
            matches!(Envelope::parse(&later), Err(Error::Format(m)) if m.contains("version 3"))
        );
        assert!(Pepper::parse("abcd").is_err());
        assert!(Pepper::parse(&format!("  {}\n", "0f".repeat(32))).is_ok());
    }
}
