//! `qhealth vault …`: operator commands for the prescription vault. They run
//! on a trusted machine; none of them is reachable over HTTP.

use std::io::{BufRead, Write};
use std::path::Path;

use qhealth_vault::{Envelope, Guard, KdfParams, Pepper, VaultData, check_pin, open, seal};

pub const VAULT_USAGE: &str = "vault commands:
  qhealth vault pepper --out FILE [--env]               create a new pepper file (mode 0600);
                                                        --env writes QHEALTH_VAULT_PEPPER=<hex>
                                                        for systemd's EnvironmentFile
  qhealth vault seal --in PLAIN.toml --out FILE.qhv --pepper FILE
                                                        check and encrypt the vault TOML
  qhealth vault open --in FILE.qhv --pepper FILE --out PLAIN.toml
                                                        write the decrypted TOML (mode 0600)
  qhealth vault reset-guard --guard FILE                clear the failure counter and lock
The PIN comes from QHEALTH_PIN, or is asked on standard input.";

/// The value after `name` in `args`.
pub fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn need(args: &[String], name: &str) -> Result<String, String> {
    flag(args, name).ok_or_else(|| format!("missing {name}\n\n{VAULT_USAGE}"))
}

pub fn vault(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("pepper") => {
            let out = need(args, "--out")?;
            let pepper = Pepper::generate().map_err(|e| e.to_string())?;
            let text = if args.iter().any(|a| a == "--env") {
                pepper.to_env_line()
            } else {
                pepper.to_file_text()
            };
            write_private(Path::new(&out), text.as_bytes(), false)?;
            eprintln!(
                "pepper written to {out}. Keep it out of the data directory and out of vault backups."
            );
            Ok(())
        }
        Some("seal") => {
            let input = need(args, "--in")?;
            let out = need(args, "--out")?;
            let pepper = read_pepper(&need(args, "--pepper")?)?;
            let text = std::fs::read_to_string(&input).map_err(|e| format!("{input}: {e}"))?;
            let data = VaultData::parse(&text).map_err(|e| format!("{input}: {e}"))?;
            let pin = pin(true)?;
            let env = seal(text.as_bytes(), &pin, &pepper, KdfParams::DEFAULT)
                .map_err(|e| e.to_string())?;
            write_private(Path::new(&out), env.to_file_text().as_bytes(), true)?;
            eprintln!(
                "sealed {} members, {} prescriptions into {out}. Delete the plain file {input} now.",
                data.members.len(),
                data.prescriptions.len()
            );
            Ok(())
        }
        Some("open") => {
            let input = need(args, "--in")?;
            let pepper = read_pepper(&need(args, "--pepper")?)?;
            let text = std::fs::read_to_string(&input).map_err(|e| format!("{input}: {e}"))?;
            let env = Envelope::parse(&text).map_err(|e| e.to_string())?;
            let plain = open(&env, &pin(false)?, &pepper).map_err(|e| e.to_string())?;
            std::io::stdout()
                .write_all(&plain)
                .map_err(|e| e.to_string())
        }
        Some("reset-guard") => {
            let path = need(args, "--guard")?;
            // A fresh state written over whatever is there, a corrupt file included.
            Guard::fresh_at(&path).reset().map_err(|e| e.to_string())?;
            eprintln!(
                "guard reset: 0 failures, unlocked ({path}). The server reads it on the next attempt."
            );
            Ok(())
        }
        _ => Err(VAULT_USAGE.into()),
    }
}

fn read_pepper(path: &str) -> Result<Pepper, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    Pepper::parse(&text).map_err(|e| e.to_string())
}

/// Turns terminal echo off while the PIN is typed (best effort: `stty`, only
/// when standard input is a terminal), and back on when dropped.
struct EchoOff(bool);

impl EchoOff {
    fn new() -> Self {
        use std::io::IsTerminal;
        if !std::io::stdin().is_terminal() {
            return Self(false);
        }
        let ok = std::process::Command::new("stty")
            .arg("-echo")
            .stdin(std::process::Stdio::inherit())
            .status()
            .is_ok_and(|s| s.success());
        Self(ok)
    }
}

impl Drop for EchoOff {
    fn drop(&mut self) {
        if self.0 {
            let _ = std::process::Command::new("stty")
                .arg("echo")
                .stdin(std::process::Stdio::inherit())
                .status();
        }
    }
}

fn pin(confirm: bool) -> Result<String, String> {
    if let Ok(p) = std::env::var("QHEALTH_PIN") {
        check_pin(&p).map_err(|e| e.to_string())?;
        return Ok(p);
    }
    let _echo = EchoOff::new();
    let stdin = std::io::stdin();
    let mut lines = stdin.lock().lines();
    let mut ask = |prompt: &str| -> Result<String, String> {
        eprint!("{prompt}");
        let _ = std::io::stderr().flush();
        lines
            .next()
            .ok_or("no PIN on standard input")?
            .map(|l| l.trim().to_owned())
            .map_err(|e| e.to_string())
    };
    let first = ask("PIN (6 digits): ")?;
    check_pin(&first).map_err(|e| e.to_string())?;
    if confirm && ask("PIN again: ")? != first {
        return Err("the two PINs differ".into());
    }
    Ok(first)
}

/// Writes a file readable only by its owner (mode 0600 on Unix).
/// `overwrite = false` refuses an existing file (a pepper is never replaced
/// by accident: the vault would be lost). Overwriting goes through a new
/// temporary file and a rename, so the old file is never half-written and
/// the result never inherits a wider mode.
fn write_private(path: &Path, bytes: &[u8], overwrite: bool) -> Result<(), String> {
    let create = |p: &Path| {
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        opts.open(p).map_err(|e| format!("{}: {e}", p.display()))
    };
    if !overwrite {
        let mut f = create(path)?;
        f.write_all(bytes).map_err(|e| e.to_string())?;
        return f.sync_all().map_err(|e| e.to_string());
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp-qhealth");
    let tmp = std::path::PathBuf::from(tmp);
    let _ = std::fs::remove_file(&tmp);
    let mut f = create(&tmp)?;
    f.write_all(bytes).map_err(|e| e.to_string())?;
    f.sync_all().map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}
