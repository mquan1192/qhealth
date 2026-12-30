//! `/don-thuoc`: the PIN-locked prescription vault (docs/brief/04-VAULT.md).
//!
//! - Every unlock attempt runs under one lock, so attempts are sequential and
//!   the persistent guard counts each of them.
//! - A success creates a random 256-bit session id, kept in memory with the
//!   decrypted data; the cookie is `HttpOnly`, `SameSite=Strict`, `Secure`.
//! - Posts must come from this site (`Sec-Fetch-Site: same-origin` or a
//!   matching `Origin`).
//! - Vault pages are never cached and never indexed.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use askama::Template;
use axum::Form;
use axum::http::header::{LOCATION, SET_COOKIE};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use qhealth_content::{Lang, Library};
use qhealth_vault::{
    Envelope, Error, Guard, Member, Pepper, Prescription, VaultData, Verdict, check_pin,
};
use serde::Deserialize;

use crate::app::{Shared, Site, cookie, html};
use crate::config::VaultConfig;
use crate::gate;
use crate::pages::{Chrome, chrome};

const NO_STORE: &str = "no-store";
const MAX_SESSIONS: usize = 32;

pub struct VaultRuntime {
    cfg: VaultConfig,
    pepper: Pepper,
    /// Held for the whole of one unlock attempt (in its own task), so
    /// attempts are sequential and at most one key derivation runs at a time.
    attempt: Arc<tokio::sync::Mutex<()>>,
    sessions: Mutex<HashMap<String, Session>>,
    secure: bool,
}

struct Session {
    /// The account that opened it; for another one the PIN is asked again.
    sub: String,
    data: Arc<VaultData>,
    created: Instant,
    last: Instant,
}

impl VaultRuntime {
    /// Reads the pepper. The vault file and the guard file are read on each
    /// attempt, so `qhealth vault reset-guard` and a new vault file take effect
    /// without a restart, and a broken guard file closes only the vault.
    pub fn new(cfg: VaultConfig, secure: bool) -> Result<Self, Error> {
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
        Ok(Self {
            cfg,
            pepper,
            attempt: Arc::new(tokio::sync::Mutex::new(())),
            sessions: Mutex::new(HashMap::new()),
            secure,
        })
    }

    fn cookie_name(&self) -> &'static str {
        if self.secure {
            "__Host-qh_vault"
        } else {
            "qh_vault"
        }
    }

    /// The data of an open session and the seconds until it must end.
    fn session(&self, headers: &HeaderMap, sub: &str) -> Option<(Arc<VaultData>, u64)> {
        let id = cookie(headers, self.cookie_name())?;
        let mut map = self.sessions.lock().ok()?;
        let now = Instant::now();
        self.prune(&mut map, now);
        let s = map.get_mut(id).filter(|s| s.sub == sub)?;
        s.last = now;
        let max = Duration::from_secs(self.cfg.max_minutes * 60);
        let left = max.saturating_sub(now.duration_since(s.created));
        Some((s.data.clone(), left.as_secs().max(1)))
    }

    fn prune(&self, map: &mut HashMap<String, Session>, now: Instant) {
        let idle = Duration::from_secs(self.cfg.idle_minutes * 60);
        let max = Duration::from_secs(self.cfg.max_minutes * 60);
        map.retain(|_, s| now.duration_since(s.last) < idle && now.duration_since(s.created) < max);
    }

    fn start(&self, sub: String, data: VaultData) -> Option<String> {
        let mut raw = [0u8; 32];
        qhealth_vault::random(&mut raw).ok()?;
        let id: String = raw.iter().map(|b| format!("{b:02x}")).collect();
        let mut map = self.sessions.lock().ok()?;
        let now = Instant::now();
        self.prune(&mut map, now);
        if map.len() >= MAX_SESSIONS {
            // Drop the oldest session rather than refuse the family.
            if let Some(oldest) = map
                .iter()
                .min_by_key(|(_, s)| s.created)
                .map(|(k, _)| k.clone())
            {
                map.remove(&oldest);
            }
        }
        map.insert(
            id.clone(),
            Session {
                sub,
                data: Arc::new(data),
                created: now,
                last: now,
            },
        );
        Some(id)
    }

    fn end(&self, headers: &HeaderMap) {
        if let (Some(id), Ok(mut map)) = (cookie(headers, self.cookie_name()), self.sessions.lock())
        {
            map.remove(id);
        }
    }

    fn set_cookie(&self, value: &str, max_age: u64) -> HeaderValue {
        let secure = if self.secure { "; Secure" } else { "" };
        HeaderValue::from_str(&format!(
            "{}={value}; Path=/; Max-Age={max_age}; HttpOnly; SameSite=Strict{secure}",
            self.cookie_name()
        ))
        .expect("ascii cookie")
    }
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Accepts a form post only when the browser says it comes from this site.
fn same_origin(s: &Site) -> bool {
    let header = |n: &str| s.headers.get(n).and_then(|v| v.to_str().ok());
    match header("sec-fetch-site") {
        Some("same-origin") => true,
        Some(_) => false,
        None => header("origin") == Some(s.cfg.public_origin.as_str()),
    }
}

fn wait_text(lib: &Library, secs: u64) -> String {
    let (text, n) = if secs < 60 {
        ("{0} giây", secs)
    } else if secs < 3600 {
        ("{0} phút", secs.div_ceil(60))
    } else {
        ("{0} giờ", secs.div_ceil(3600))
    };
    lib.f(text, &[&n.to_string()])
}

fn locked_text(lib: &Library, secs: u64) -> String {
    lib.f(
        "Tạm khóa do nhập sai nhiều lần. Thử lại sau {0}.",
        &[&wait_text(lib, secs)],
    )
}

// ---------------------------------------------------------------- pages

#[derive(Template)]
#[template(path = "vault_locked.html")]
struct LockedPage<'a> {
    page: Chrome<'a>,
    configured: bool,
    message: String,
    locked: bool,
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
    idle: u64,
    /// Seconds until the session ends, used or not.
    left: u64,
}

impl OpenPage<'_> {
    fn day(&self, d: &str) -> String {
        date(self.page.lang, d)
    }
}

fn vault_chrome(s: &Site) -> Chrome<'_> {
    let mut page = chrome(
        s,
        "Đơn thuốc gia đình",
        "Khu vực riêng, cần mã PIN.",
        "",
        "/don-thuoc",
    );
    page.noindex = true;
    page
}

fn locked_page(s: &Site, status: StatusCode, message: String, locked: bool) -> Response {
    let mut res = html(
        status,
        LockedPage {
            page: vault_chrome(s),
            configured: s.vault.is_some(),
            message: s.lib().t(&message).to_owned(),
            locked,
        }
        .render(),
        NO_STORE,
    );
    res.headers_mut().insert(
        "x-robots-tag",
        HeaderValue::from_static("noindex, nofollow"),
    );
    res
}

pub async fn show(s: Site) -> Response {
    let sub = match gate::pass(&s, &gate::VAULT).await {
        Ok(sub) => sub,
        Err(shut) => return gate::ask(&s, &gate::VAULT, shut, StatusCode::OK, ""),
    };
    let Some(v) = &s.vault else {
        return locked_page(&s, StatusCode::OK, String::new(), false);
    };
    if let Some((data, left)) = v.session(&s.headers, &sub) {
        let members = data
            .members
            .iter()
            .map(|m| MemberView {
                m,
                list: data.for_member(&m.id),
            })
            .collect();
        let body = OpenPage {
            page: vault_chrome(&s),
            members,
            idle: v.cfg.idle_minutes,
            left,
        }
        .render();
        let mut res = html(StatusCode::OK, body, NO_STORE);
        res.headers_mut().insert(
            "x-robots-tag",
            HeaderValue::from_static("noindex, nofollow"),
        );
        return res;
    }
    let verdict = match Guard::load(&v.cfg.guard_file) {
        Ok(g) => g.check(now_secs()),
        Err(_) => Verdict::Locked(0),
    };
    match verdict {
        Verdict::Locked(secs) => locked_page(&s, StatusCode::OK, locked_text(s.lib(), secs), true),
        Verdict::Allowed => locked_page(&s, StatusCode::OK, String::new(), false),
    }
}

#[derive(Deserialize)]
pub struct PinForm {
    #[serde(default)]
    pin: String,
}

pub async fn unlock(s: Site, Form(form): Form<PinForm>) -> Response {
    if !same_origin(&s) {
        return forbidden(s.lib());
    }
    let sub = match gate::pass(&s, &gate::VAULT).await {
        Ok(sub) => sub,
        Err(shut) => return gate::ask(&s, &gate::VAULT, shut, StatusCode::UNAUTHORIZED, ""),
    };
    let Some(v) = &s.vault else {
        return locked_page(&s, StatusCode::NOT_FOUND, String::new(), false);
    };
    let pin = form.pin.trim().to_owned();
    if check_pin(&pin).is_err() {
        return locked_page(
            &s,
            StatusCode::BAD_REQUEST,
            "Mã PIN gồm đúng 6 chữ số.".into(),
            false,
        );
    }
    // One attempt at a time; a second one while the first runs is refused
    // rather than queued, so aborted requests cannot pile up key derivations.
    let Ok(permit) = v.attempt.clone().try_lock_owned() else {
        return locked_page(
            &s,
            StatusCode::TOO_MANY_REQUESTS,
            "Đang kiểm tra một mã khác. Thử lại sau vài giây.".into(),
            false,
        );
    };
    // The attempt runs in its own task: if the visitor disconnects, it still
    // finishes and is still counted.
    let task = tokio::spawn(attempt(s.shared(), pin, permit));
    let outcome = match task.await {
        Ok(o) => o,
        Err(_) => Outcome::Error("Lỗi máy chủ. Thử lại.".into()),
    };
    match outcome {
        Outcome::Opened(data) => {
            let Some(id) = v.start(sub, data) else {
                return locked_page(
                    &s,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Không tạo được phiên. Thử lại.".into(),
                    false,
                );
            };
            let mut res = StatusCode::SEE_OTHER.into_response();
            res.headers_mut().insert(LOCATION, home(s.lang));
            res.headers_mut()
                .insert(SET_COOKIE, v.set_cookie(&id, v.cfg.max_minutes * 60));
            res.headers_mut()
                .insert("cache-control", HeaderValue::from_static(NO_STORE));
            res
        }
        Outcome::Locked(secs) => locked_page(
            &s,
            StatusCode::TOO_MANY_REQUESTS,
            locked_text(s.lib(), secs),
            true,
        ),
        Outcome::Wrong(Verdict::Locked(secs), _) => locked_page(
            &s,
            StatusCode::UNAUTHORIZED,
            s.lib()
                .f("Sai mã PIN. Tạm khóa {0}.", &[&wait_text(s.lib(), secs)]),
            true,
        ),
        Outcome::Wrong(Verdict::Allowed, failures) => {
            let left = qhealth_vault::guard::FREE_FAILURES.saturating_sub(failures);
            locked_page(
                &s,
                StatusCode::UNAUTHORIZED,
                s.lib().f(
                    "Sai mã PIN. Còn {0} lần thử trước khi bị tạm khóa.",
                    &[&left.to_string()],
                ),
                false,
            )
        }
        Outcome::Unavailable(msg) => locked_page(&s, StatusCode::SERVICE_UNAVAILABLE, msg, true),
        Outcome::Error(msg) => locked_page(&s, StatusCode::INTERNAL_SERVER_ERROR, msg, false),
    }
}

enum Outcome {
    Opened(VaultData),
    Locked(u64),
    /// Wrong PIN: the verdict after counting it, and the failure count.
    Wrong(Verdict, u32),
    Unavailable(String),
    Error(String),
}

/// One unlock attempt, holding the attempt lock until it is fully accounted.
/// The failure is written **before** the key derivation and cleared on
/// success, so no outcome can escape the counter.
async fn attempt(s: Shared, pin: String, _permit: tokio::sync::OwnedMutexGuard<()>) -> Outcome {
    let Some(v) = &s.vault else {
        return Outcome::Error("Khu vực này chưa được bật.".into());
    };
    let mut guard = match Guard::load(&v.cfg.guard_file) {
        Ok(g) => g,
        Err(_) => {
            eprintln!("vault: guard file unreadable; vault closed until it is fixed or reset");
            return Outcome::Unavailable("Máy chủ đang lỗi, chưa thể mở khóa.".into());
        }
    };
    if let Verdict::Locked(secs) = guard.check(now_secs()) {
        return Outcome::Locked(secs);
    }
    let text = match tokio::fs::read_to_string(&v.cfg.file).await {
        Ok(t) => t,
        Err(e) => {
            eprintln!("vault: cannot read vault file: {}", e.kind());
            return Outcome::Unavailable("Chưa có dữ liệu đơn thuốc trên máy chủ.".into());
        }
    };
    // Count the attempt as a failure first (fail closed if it cannot be saved).
    let verdict_if_wrong = match guard.fail(now_secs()) {
        Ok(verdict) => verdict,
        Err(_) => {
            eprintln!("vault: guard file cannot be written; vault closed");
            return Outcome::Unavailable("Máy chủ đang lỗi, chưa thể mở khóa.".into());
        }
    };
    let pepper = v.pepper.clone();
    let opened = tokio::task::spawn_blocking(move || {
        let env = Envelope::parse(&text)?;
        let plain = qhealth_vault::open(&env, &pin, &pepper)?;
        let text = String::from_utf8(plain).map_err(|_| Error::Data(String::new()))?;
        VaultData::parse(&text)
    })
    .await;
    match opened {
        Ok(Ok(data)) => {
            if guard.succeed().is_err() {
                eprintln!("vault: guard file cannot be reset after a success");
            }
            Outcome::Opened(data)
        }
        Ok(Err(Error::Refused)) => Outcome::Wrong(verdict_if_wrong, guard.state().failures),
        Ok(Err(Error::Data(_))) => {
            // The PIN was right but the content does not parse. Never log the
            // message: it quotes decrypted text. The operator checks with
            // `qhealth vault open`.
            let _ = guard.succeed();
            eprintln!(
                "vault: decrypted vault content is invalid (details hidden; check with `qhealth vault open`)"
            );
            Outcome::Unavailable(
                "Dữ liệu đơn thuốc trên máy chủ bị lỗi. Báo người quản trị.".into(),
            )
        }
        Ok(Err(e)) => {
            // Format, pepper and I/O errors carry no decrypted text.
            eprintln!("vault: {e}");
            Outcome::Unavailable(
                "Dữ liệu đơn thuốc trên máy chủ bị lỗi. Báo người quản trị.".into(),
            )
        }
        Err(_) => Outcome::Error("Lỗi máy chủ. Thử lại.".into()),
    }
}

/// The vault page in the visitor's language.
fn home(lang: Lang) -> HeaderValue {
    HeaderValue::from_static(match lang {
        Lang::Vi => "/don-thuoc",
        Lang::En => "/en/don-thuoc",
        Lang::Ja => "/ja/don-thuoc",
    })
}

fn forbidden(lib: &Library) -> Response {
    (
        StatusCode::FORBIDDEN,
        [("cache-control", NO_STORE)],
        lib.t("Yêu cầu không hợp lệ.").to_owned(),
    )
        .into_response()
}

pub async fn lock(s: Site) -> Response {
    if !same_origin(&s) {
        return forbidden(s.lib());
    }
    let mut res = StatusCode::SEE_OTHER.into_response();
    res.headers_mut().insert(LOCATION, home(s.lang));
    res.headers_mut()
        .insert("cache-control", HeaderValue::from_static(NO_STORE));
    if let Some(v) = &s.vault {
        v.end(&s.headers);
        res.headers_mut().insert(SET_COOKIE, v.set_cookie("", 0));
    }
    res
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
