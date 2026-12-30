//! Server configuration (`/etc/qhome/health.toml`; sample in
//! `config/example/qhealth.toml`).

use std::net::SocketAddr;
use std::path::PathBuf;

use serde::Deserialize;

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Address to listen on. Behind a reverse proxy: a loopback address.
    #[serde(default = "default_listen")]
    pub listen: SocketAddr,
    /// Public origin, e.g. `https://health.qhome.cloud`. Used for canonical
    /// links and to check the `Origin` of vault form posts.
    pub public_origin: String,
    /// Send cookies with `Secure` (default true; false only for plain-http
    /// local testing).
    #[serde(default = "yes")]
    pub secure_cookies: bool,
    /// The prescription vault. Absent: `/don-thuoc` says it is not set up.
    #[serde(default)]
    pub vault: Option<VaultConfig>,
    /// The password of the medicine pages. Never in the file: `serve` reads it
    /// from the environment ([`crate::gate::MEDICINES`]).
    #[serde(skip)]
    pub medicine_password: Option<String>,
    /// Password in front of the vault, from the environment
    /// ([`crate::gate::VAULT`]).
    #[serde(skip)]
    pub vault_password: Option<String>,
    /// Sign-in with the QHome account, from the environment. `None`: off.
    #[serde(skip)]
    pub account: Option<crate::account::Settings>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VaultConfig {
    /// The sealed vault file (`qhealth vault seal` output). Read on every
    /// unlock, so replacing it needs no restart.
    pub file: PathBuf,
    /// The pepper file: 64 hex digits, readable only by the service user,
    /// kept outside the data directory and its backups. Optional: the
    /// environment variable `QHEALTH_VAULT_PEPPER` (set by systemd's
    /// `EnvironmentFile`, a root-owned 0600 file) takes precedence.
    #[serde(default)]
    pub pepper_file: Option<PathBuf>,
    /// The failure counter (written by the server).
    pub guard_file: PathBuf,
    /// Minutes an unlocked session lives without activity (default 10).
    #[serde(default = "default_idle")]
    pub idle_minutes: u64,
    /// Hard limit of an unlocked session in minutes (default 30).
    #[serde(default = "default_max")]
    pub max_minutes: u64,
}

fn default_listen() -> SocketAddr {
    SocketAddr::from(([127, 0, 0, 1], 8095))
}
fn yes() -> bool {
    true
}
fn default_idle() -> u64 {
    10
}
fn default_max() -> u64 {
    30
}

impl Config {
    pub fn parse(text: &str) -> Result<Self, String> {
        let cfg: Self = toml::from_str(text).map_err(|e| e.to_string())?;
        if !cfg.public_origin.starts_with("https://") && !cfg.public_origin.starts_with("http://") {
            return Err("public_origin must start with https:// or http://".into());
        }
        if cfg.public_origin.starts_with("https://") && !cfg.secure_cookies {
            return Err(
                "secure_cookies = false is only allowed with an http:// origin (local testing)"
                    .into(),
            );
        }
        if cfg.public_origin.ends_with('/') {
            return Err("public_origin must not end with /".into());
        }
        if let Some(v) = &cfg.vault
            && (v.idle_minutes == 0 || v.max_minutes < v.idle_minutes || v.max_minutes > 24 * 60)
        {
            return Err("vault: need 0 < idle_minutes <= max_minutes <= 1440".into());
        }
        Ok(cfg)
    }

    /// A config for tests and `qhealth serve` without a file.
    pub fn local() -> Self {
        Self {
            listen: default_listen(),
            public_origin: "http://127.0.0.1:8095".into(),
            secure_cookies: false,
            vault: None,
            medicine_password: None,
            vault_password: None,
            account: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_parses() {
        let cfg = Config::parse(include_str!("../../../config/example/qhealth.toml")).unwrap();
        assert!(cfg.secure_cookies);
        assert_eq!(cfg.vault.unwrap().idle_minutes, 10);
    }

    #[test]
    fn rejects_bad_values() {
        assert!(Config::parse("public_origin = \"health.example\"").is_err());
        assert!(Config::parse("public_origin = \"https://a/\"").is_err());
        assert!(Config::parse("public_origin = \"https://a\"\nunknown = 1").is_err());
        let bad_vault = "public_origin = \"https://a\"\n[vault]\nfile='a'\npepper_file='b'\nguard_file='c'\nidle_minutes=40\nmax_minutes=30\n";
        assert!(Config::parse(bad_vault).is_err());
    }
}
