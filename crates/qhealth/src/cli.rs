//! `qhealth vault …`: operator commands for the prescription vault. They run
//! on a trusted machine; none of them is reachable over HTTP.

use std::io::Write;
use std::path::Path;

use qhealth_vault::{Envelope, Pepper, VaultData, open, seal};

pub const VAULT_USAGE: &str = "vault commands:
  qhealth vault pepper --out FILE [--env]               create a new pepper file (mode 0600);
                                                        --env writes QHEALTH_VAULT_PEPPER=<hex>
                                                        for systemd's EnvironmentFile
  qhealth vault seal --in PLAIN.toml --out FILE.qhv --pepper FILE
                                                        check and encrypt the vault TOML
  qhealth vault open --in FILE.qhv --pepper FILE --out PLAIN.toml
                                                        write the decrypted TOML to a new file
                                                        (mode 0600)
Use the pepper of the server: a vault sealed with another one does not open there.";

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
            let env = seal(text.as_bytes(), &pepper).map_err(|e| e.to_string())?;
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
            let out = need(args, "--out")?;
            let pepper = read_pepper(&need(args, "--pepper")?)?;
            let text = std::fs::read_to_string(&input).map_err(|e| format!("{input}: {e}"))?;
            let env = Envelope::parse(&text).map_err(|e| e.to_string())?;
            let plain = open(&env, &pepper).map_err(|e| e.to_string())?;
            write_private(Path::new(&out), &plain, false)?;
            eprintln!("decrypted into {out}. Delete this plain file when you are done.");
            Ok(())
        }
        _ => Err(VAULT_USAGE.into()),
    }
}

fn read_pepper(path: &str) -> Result<Pepper, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    Pepper::parse(&text).map_err(|e| e.to_string())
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

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../../../config/example/vault-sample.toml");

    #[test]
    fn pepper_seal_open() {
        let dir = std::env::temp_dir().join(format!("qhealth-cli-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let at = |n: &str| dir.join(n).to_str().unwrap().to_owned();
        let run = |line: &[&str]| {
            let args: Vec<String> = line.iter().map(|a| (*a).to_owned()).collect();
            vault(&args)
        };
        let (env, plain, sealed, back) = (at("env"), at("plain"), at("sealed"), at("back"));
        std::fs::write(&plain, SAMPLE).unwrap();
        run(&["pepper", "--out", &env, "--env"]).unwrap();
        assert!(run(&["pepper", "--out", &env]).is_err(), "never replaced");
        run(&["seal", "--in", &plain, "--out", &sealed, "--pepper", &env]).unwrap();
        let open = ["open", "--in", &sealed, "--pepper", &env];
        assert!(run(&open).unwrap_err().contains("missing --out"));
        let open = [&open[..], &["--out", &back]].concat();
        run(&open).unwrap();
        assert_eq!(std::fs::read_to_string(&back).unwrap(), SAMPLE);
        assert!(run(&open).is_err(), "an existing file stays");
        #[cfg(unix)]
        for f in [&env, &sealed, &back] {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(f).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600, "{f}");
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
