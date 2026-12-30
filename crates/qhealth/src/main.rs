//! QHealth: one binary that serves the family health knowledge site and
//! manages the prescription vault.
//!
//! ```text
//! qhealth serve [--config /etc/qhome/health.toml]
//! qhealth check
//! qhealth vault pepper --out /etc/qhome/health.env --env
//! qhealth vault seal  --in plain.toml --out vault.qhv --pepper /etc/qhome/health.env
//! qhealth vault open  --in vault.qhv --pepper /etc/qhome/health.env
//! qhealth vault reset-guard --guard /var/lib/health/vault-guard.json
//! ```
//!
//! The PIN is read from `QHEALTH_PIN` if set, otherwise from standard input
//! (asked twice when sealing).

#![forbid(unsafe_code)]

mod account;
mod app;
mod assets;
mod bmi;
mod cli;
mod config;
mod gate;
mod pages;
mod poster;
mod rail;
mod recipe_list;
mod recipes;
mod saved;
mod sun;
mod vault_web;

use std::process::ExitCode;
use std::sync::Arc;

use qhealth_content::Library;

use crate::app::AppState;
use crate::config::Config;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("serve") => serve(&args[1..]),
        Some("check") => check(),
        Some("vault") => cli::vault(&args[1..]),
        Some("--version" | "-V") => {
            println!("qhealth {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        _ => Err(format!(
            "usage: qhealth serve [--config FILE] | check | vault …\n\n{}",
            cli::VAULT_USAGE
        )),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("qhealth: {e}");
            ExitCode::FAILURE
        }
    }
}

fn check() -> Result<(), String> {
    let libs = Library::load_all().map_err(|e| format!("content errors:\n  {}", e.join("\n  ")))?;
    let lib = &libs[0];
    let langs: Vec<&str> = libs.iter().map(|l| l.lang.name()).collect();
    println!(
        "content ok: {} sources, {} nutrients, {} foods, {} dishes, {} recipes, {} life stages, {} medicines, {} supplements, {} channels, {} videos, {} guides, in {}",
        lib.sources.len(),
        lib.nutrients.len(),
        lib.foods.len(),
        lib.dishes.len(),
        lib.recipes.len(),
        lib.stages.len(),
        lib.medicines.len(),
        lib.supplements.len(),
        lib.channels.len(),
        lib.videos.len(),
        lib.guides.len(),
        langs.join(", ")
    );
    assets::Assets::load()?;
    println!("photos ok: {}", assets::PHOTOS.len());
    Ok(())
}

/// Builds the shared state: content, config, assets and the vault runtime.
pub fn state(cfg: Config) -> Result<app::Shared, String> {
    let libs = Library::load_all().map_err(|e| format!("content errors:\n  {}", e.join("\n  ")))?;
    let vault = match &cfg.vault {
        Some(v) => Some(
            vault_web::VaultRuntime::new(v.clone(), cfg.secure_cookies)
                .map_err(|e| format!("vault: {e}"))?,
        ),
        None => None,
    };
    let account = match &cfg.account {
        Some(a) => Some(account::Account::new(a).map_err(|e| format!("account: {e}"))?),
        None => None,
    };
    let secure = cfg.secure_cookies;
    let gate = gate::Gate::new(&gate::MEDICINES, cfg.medicine_password.clone(), secure)?;
    let vault_gate = gate::Gate::new(&gate::VAULT, cfg.vault_password.clone(), secure)?;
    Ok(Arc::new(AppState {
        libs,
        cfg,
        assets: assets::Assets::load()?,
        vault,
        gate,
        vault_gate,
        account,
        pictures: recipes::Pictures::default(),
    }))
}

fn serve(args: &[String]) -> Result<(), String> {
    let mut cfg = match args {
        [] => Config::local(),
        [flag, path] if flag == "--config" => {
            let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
            Config::parse(&text).map_err(|e| format!("{path}: {e}"))?
        }
        _ => return Err("usage: qhealth serve [--config FILE]".into()),
    };
    cfg.medicine_password = std::env::var(gate::MEDICINES.env).ok();
    cfg.vault_password = std::env::var(gate::VAULT.env).ok();
    cfg.account = account::Settings::from_lookup(&cfg.public_origin, |k| std::env::var(k).ok())
        .map_err(|e| format!("account: {e}"))?;
    let listen = cfg.listen;
    let state = state(cfg)?;
    for g in [&state.gate, &state.vault_gate] {
        if !g.configured() {
            eprintln!("qhealth: {} is not set, that part stays closed", g.door.env);
        }
    }
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    rt.block_on(async move {
        let listener = tokio::net::TcpListener::bind(listen)
            .await
            .map_err(|e| format!("bind {listen}: {e}"))?;
        println!(
            "qhealth {} listening on http://{listen}",
            env!("CARGO_PKG_VERSION")
        );
        if let Some(a) = &state.account {
            tokio::spawn(back_up(a.store.clone()));
        }
        axum::serve(
            listener,
            app::router(state).into_make_service_with_connect_info::<std::net::SocketAddr>(),
        )
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .map_err(|e| e.to_string())
    })
}

/// Looks every hour whether tonight's copy of the kept dishes is there.
async fn back_up(store: Arc<saved::Store>) {
    loop {
        let store = store.clone();
        let done = tokio::task::spawn_blocking(move || store.back_up(sun::now())).await;
        if let Err(e) = done.map_err(std::io::Error::other).and_then(|r| r) {
            eprintln!("account: nightly copy: {e}");
        }
        tokio::time::sleep(std::time::Duration::from_secs(3600)).await;
    }
}

#[cfg(test)]
mod tests;
