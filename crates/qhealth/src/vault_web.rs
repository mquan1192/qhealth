//! `/don-thuoc`: the family's prescriptions (docs/brief/04-VAULT.md).
//!
//! - Only for people the gate lets in ([`gate::VAULT`]), asked at every view.
//! - The sealed file is read and decrypted for each view and not kept in
//!   memory, so a new file needs no restart.
//! - The pages are never cached and never indexed; the script hides the
//!   prescriptions on a screen that nobody touches.

use askama::Template;
use axum::http::StatusCode;
use axum::response::Response;
use qhealth_content::Lang;
use qhealth_vault::{Envelope, Error, Member, Pepper, Prescription, VaultData};

use crate::app::{Site, html};
use crate::config::VaultConfig;
use crate::gate;
use crate::pages::{Chrome, chrome};

pub struct VaultRuntime {
    cfg: VaultConfig,
    pepper: Pepper,
}

impl VaultRuntime {
    /// Reads the pepper; the vault file may come later.
    pub fn new(cfg: VaultConfig) -> Result<Self, Error> {
        let from_env = std::env::var(Pepper::ENV)
            .ok()
            .filter(|v| !v.trim().is_empty());
        let pepper_text = match (from_env, &cfg.pepper_file) {
            (Some(v), _) => v,
            (None, Some(path)) => std::fs::read_to_string(path)
                .map_err(|e| Error::Pepper(format!("{}: {e}", path.display())))?,
            (None, None) => {
                return Err(Error::Pepper(format!(
                    "set {} or vault.pepper_file",
                    Pepper::ENV
                )));
            }
        };
        let pepper = Pepper::parse(&pepper_text)?;
        Ok(Self { cfg, pepper })
    }

    /// The prescriptions, or what to tell the visitor. Logs name the kind of
    /// the error only: a parse error quotes decrypted text.
    async fn read(&self) -> Result<VaultData, &'static str> {
        let text = tokio::fs::read_to_string(&self.cfg.file)
            .await
            .map_err(|e| {
                eprintln!("vault: cannot read vault file: {}", e.kind());
                "Chưa có dữ liệu đơn thuốc trên máy chủ."
            })?;
        let plain = Envelope::parse(&text).and_then(|env| qhealth_vault::open(&env, &self.pepper));
        let data = plain.and_then(|plain| {
            let text = String::from_utf8(plain).map_err(|_| Error::Data(String::new()))?;
            VaultData::parse(&text)
        });
        data.map_err(|e| {
            match e {
                Error::Data(_) => eprintln!(
                    "vault: decrypted vault content is invalid (details hidden; check with `qhealth vault open`)"
                ),
                e => eprintln!("vault: {e}"),
            }
            "Dữ liệu đơn thuốc trên máy chủ bị lỗi. Báo người quản trị."
        })
    }
}

#[derive(Template)]
#[template(path = "vault_closed.html")]
struct ClosedPage<'a> {
    page: Chrome<'a>,
    message: &'a str,
}

pub struct MemberView<'a> {
    pub m: &'a Member,
    pub list: Vec<&'a Prescription>,
}

#[derive(Template)]
#[template(path = "vault_open.html")]
struct OpenPage<'a> {
    page: Chrome<'a>,
    members: Vec<MemberView<'a>>,
    /// Minutes without a touch until the script hides the prescriptions.
    idle: u64,
}

impl OpenPage<'_> {
    fn day(&self, d: &str) -> String {
        date(self.page.lang, d)
    }
}

pub async fn show(s: Site) -> Response {
    if let Err(shut) = gate::pass(&s, &gate::VAULT).await {
        return gate::ask(&s, &gate::VAULT, shut, StatusCode::OK, "");
    }
    let mut page = chrome(
        &s,
        "Đơn thuốc gia đình",
        "Khu vực riêng, cần đăng nhập.",
        "",
        "/don-thuoc",
    );
    page.noindex = true;
    let closed = |page, status, message| {
        let message = s.lib().t(message);
        let body = ClosedPage { page, message }.render();
        gate::noindex(html(status, body, gate::CACHE))
    };
    let Some(v) = &s.vault else {
        return closed(
            page,
            StatusCode::OK,
            "Khu vực này chưa được bật trên máy chủ.",
        );
    };
    let data = match v.read().await {
        Ok(data) => data,
        Err(message) => return closed(page, StatusCode::SERVICE_UNAVAILABLE, message),
    };
    let members = data
        .members
        .iter()
        .map(|m| MemberView {
            m,
            list: data.for_member(&m.id),
        })
        .collect();
    let body = OpenPage {
        page,
        members,
        idle: v.cfg.idle_minutes,
    }
    .render();
    gate::noindex(html(StatusCode::OK, body, gate::CACHE))
}

/// `2026-09-12` → `12/09/2026` in Vietnamese; the other languages keep the
/// international form, which nobody can misread.
fn date(lang: Lang, d: &str) -> String {
    if lang != Lang::Vi {
        return d.to_owned();
    }
    match d.split('-').collect::<Vec<_>>()[..] {
        [y, m, day] if y.len() == 4 => format!("{day}/{m}/{y}"),
        _ => d.to_owned(),
    }
}
