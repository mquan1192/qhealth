//! A password in front of a part of the site, asked for by the owner:
//! the medicine pages ([`MEDICINES`]) and the prescription vault ([`VAULT`]).
//!
//! It keeps passers-by out. For the medicines it is the only lock (the texts
//! are in this public repository). For the vault it stands before the PIN.
//! Limits and cookie follow the QHome site contract, rule 15a, as on QStock;
//! the password itself is the vault's own, as that rule asks for private data.
//!
//! - The password comes from the environment only ([`Door::env`]). Without
//!   it the part stays closed.
//! - One random key per process and door is the proof of a visitor who knew
//!   the password; a restart, and so a new password, asks everybody again.
//! - Wrong passwords are counted in memory for [`WINDOW`]: [`PER_CLIENT`] for
//!   one address, [`IN_ALL`] together. Only the form closes: visitors who are
//!   already in stay in.

use std::net::IpAddr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use askama::Template;
use axum::Form;
use axum::http::header::{CACHE_CONTROL, LOCATION, SET_COOKIE};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use crate::app::{Site, cookie, html, is_local_path};
use crate::pages::{Chrome, chrome};
use crate::vault_web::{forbidden, locked_text, same_origin};

/// For every answer that depends on a door: no shared cache may keep it.
pub const CACHE: &str = "private, no-store";
const PER_CLIENT: usize = 5;
const IN_ALL: usize = 50;
const WINDOW: Duration = Duration::from_secs(15 * 60);
const REMEMBER_SECS: u64 = 30 * 24 * 3600;

/// Medicine pages open to everybody: the safety pages that the pages on
/// dengue, flu, measles and first aid send readers to.
pub const OPEN_MEDICINES: [&str; 4] = ["paracetamol", "ibuprofen", "aspirin", "oresol"];

/// What a password stands in front of. Texts are Vietnamese, as in `ui.toml`.
pub struct Door {
    /// The environment variable with the password.
    pub env: &'static str,
    /// The cookie over https, and over plain http (local testing).
    cookies: (&'static str, &'static str),
    /// The page behind it, where the form leads by default.
    path: &'static str,
    action: &'static str,
    nav: &'static str,
    title: &'static str,
    description: &'static str,
    heading: &'static str,
    ask: &'static str,
    closed: &'static str,
}

pub static MEDICINES: Door = Door {
    env: "QHEALTH_MEDICINE_PASSWORD",
    cookies: ("__Host-qh_thuoc", "qh_thuoc"),
    path: "/thuoc",
    action: "/thuoc/mo-khoa",
    nav: "thuoc",
    title: "Tra cứu thuốc đang khoá",
    description: "Mục thuốc cần mật khẩu để xem.",
    heading: "Tra cứu thuốc",
    ask: "Mục này tạm khoá. Nhập mật khẩu để xem.",
    closed: "Mục này đang khoá.",
};

pub static VAULT: Door = Door {
    env: "QHEALTH_VAULT_PASSWORD",
    cookies: ("__Host-qh_cua", "qh_cua"),
    path: "/don-thuoc",
    action: "/don-thuoc/mat-khau",
    nav: "",
    title: "Đơn thuốc gia đình",
    description: "Khu vực riêng, cần mật khẩu và mã PIN.",
    heading: "Đơn thuốc gia đình",
    ask: "Khu vực riêng của gia đình. Nhập mật khẩu, rồi mã PIN ở bước sau.",
    closed: "Mục này đang khoá.",
};

pub struct Gate {
    pub door: &'static Door,
    password: Option<String>,
    key: String,
    secure: bool,
    /// Wrong passwords of the last [`WINDOW`], oldest first; at most [`IN_ALL`].
    wrong: Mutex<Vec<(Instant, Option<IpAddr>)>>,
}

impl Gate {
    pub fn new(
        door: &'static Door,
        password: Option<String>,
        secure: bool,
    ) -> Result<Self, String> {
        let mut raw = [0u8; 32];
        qhealth_vault::random(&mut raw).map_err(|e| e.to_string())?;
        Ok(Self {
            door,
            password: password
                .map(|p| p.trim().to_owned())
                .filter(|p| !p.is_empty()),
            key: raw.iter().map(|b| format!("{b:02x}")).collect(),
            secure,
            wrong: Mutex::default(),
        })
    }

    fn cookie_name(&self) -> &'static str {
        if self.secure {
            self.door.cookies.0
        } else {
            self.door.cookies.1
        }
    }

    pub fn configured(&self) -> bool {
        self.password.is_some()
    }

    /// Whether this visitor has given the password.
    pub fn open(&self, headers: &HeaderMap) -> bool {
        self.configured() && cookie(headers, self.cookie_name()).is_some_and(|c| same(c, &self.key))
    }

    /// Checks one password. `Err` is the wait in seconds.
    fn check(&self, given: &str, client: Option<IpAddr>) -> Result<bool, u64> {
        let Some(password) = &self.password else {
            return Ok(false);
        };
        let client = client.map(network);
        let mut wrong = self.wrong.lock().unwrap_or_else(|e| e.into_inner());
        wrong.retain(|(at, _)| at.elapsed() < WINDOW);
        // The oldest guess that must leave the window before the next one.
        let mine = wrong.iter().filter(|(_, ip)| *ip == client);
        let full = if wrong.len() >= IN_ALL {
            wrong.first()
        } else if mine.clone().count() >= PER_CLIENT {
            mine.clone().next()
        } else {
            None
        };
        if let Some((at, _)) = full {
            return Err(WINDOW.saturating_sub(at.elapsed()).as_secs().max(1));
        }
        if same(given.trim(), password) {
            return Ok(true);
        }
        wrong.push((Instant::now(), client));
        Ok(false)
    }

    /// The cookie of a visitor who gave the password, for tests.
    #[cfg(test)]
    pub fn inside(&self) -> String {
        format!("{}={}", self.cookie_name(), self.key)
    }

    fn set_cookie(&self) -> HeaderValue {
        let secure = if self.secure { "; Secure" } else { "" };
        // Lax, so that a link from a chat to a page behind the door works.
        HeaderValue::from_str(&format!(
            "{}={}; Path=/; Max-Age={REMEMBER_SECS}; HttpOnly; SameSite=Lax{secure}",
            self.cookie_name(),
            self.key
        ))
        .expect("ascii cookie")
    }
}

/// Compares without stopping at the first difference.
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |d, (x, y)| d | (x ^ y)) == 0
}

/// One IPv6 customer has a whole /64, so guesses count for the /64.
fn network(ip: IpAddr) -> IpAddr {
    match ip.to_canonical() {
        IpAddr::V6(v6) => {
            let mut seg = v6.segments();
            seg[4..].fill(0);
            IpAddr::V6(seg.into())
        }
        v4 => v4,
    }
}

#[derive(Template)]
#[template(path = "door.html")]
struct DoorPage<'a> {
    page: Chrome<'a>,
    door: &'static Door,
    configured: bool,
    message: String,
    /// Where to go after the password, with the language.
    back: String,
    /// Medicines that need no password.
    open: Vec<&'a qhealth_content::Medicine>,
}

/// The password form instead of a page. It says nothing about the page
/// behind it, not even whether it exists.
pub fn ask(s: &Site, gate: &Gate, status: StatusCode, message: &str, back: &str) -> Response {
    let door = gate.door;
    let mut page = chrome(s, door.title, door.description, door.nav, door.path);
    page.noindex = true;
    let back = if is_local_path(back) {
        back.to_owned()
    } else {
        format!("{}{}", s.lang.base(), door.path)
    };
    let open = if door.path == MEDICINES.path {
        OPEN_MEDICINES
            .iter()
            .filter_map(|slug| s.lib().medicine(slug))
            .collect()
    } else {
        Vec::new()
    };
    let body = DoorPage {
        page,
        door,
        configured: gate.configured(),
        message: s.lib().t(message).to_owned(),
        back,
        open,
    };
    noindex(html(status, body.render(), CACHE))
}

/// Keeps a page behind a door out of search engines.
pub fn noindex(mut res: Response) -> Response {
    res.headers_mut().insert(
        "x-robots-tag",
        HeaderValue::from_static("noindex, nofollow"),
    );
    res
}

#[derive(Deserialize)]
pub struct PasswordForm {
    #[serde(default)]
    mat_khau: String,
    #[serde(default)]
    ve: String,
}

/// `POST /thuoc/mo-khoa`.
pub async fn unlock_medicines(s: Site, Form(form): Form<PasswordForm>) -> Response {
    unlock(&s, &s.gate, &form)
}

/// `POST /don-thuoc/mat-khau`.
pub async fn unlock_vault(s: Site, Form(form): Form<PasswordForm>) -> Response {
    unlock(&s, &s.vault_gate, &form)
}

fn unlock(s: &Site, gate: &Gate, form: &PasswordForm) -> Response {
    if !same_origin(s) {
        return forbidden(s.lib());
    }
    match gate.check(&form.mat_khau, s.client) {
        Err(secs) => {
            let text = locked_text(s.lib(), secs);
            ask(s, gate, StatusCode::TOO_MANY_REQUESTS, &text, &form.ve)
        }
        Ok(false) => ask(
            s,
            gate,
            StatusCode::UNAUTHORIZED,
            "Sai mật khẩu. Thử lại.",
            &form.ve,
        ),
        Ok(true) => {
            let home = format!("{}{}", s.lang.base(), gate.door.path);
            let to = Some(form.ve.as_str())
                .filter(|p| is_local_path(p))
                .and_then(|p| HeaderValue::from_str(p).ok())
                .or_else(|| HeaderValue::from_str(&home).ok());
            let mut res = StatusCode::SEE_OTHER.into_response();
            let h = res.headers_mut();
            if let Some(to) = to {
                h.insert(LOCATION, to);
            }
            h.insert(SET_COOKIE, gate.set_cookie());
            h.insert(CACHE_CONTROL, HeaderValue::from_static(CACHE));
            res
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(s: &str) -> Option<IpAddr> {
        Some(s.parse().unwrap())
    }

    #[test]
    fn one_address_cannot_close_the_form_for_the_others() {
        let g = Gate::new(&VAULT, Some("dung".into()), false).unwrap();
        for _ in 0..PER_CLIENT {
            assert_eq!(g.check("sai", ip("203.0.113.1")), Ok(false));
        }
        assert!(g.check("dung", ip("203.0.113.1")).is_err());
        assert_eq!(g.check("dung", ip("203.0.113.2")), Ok(true));
        // Neighbours in one /64 are one client.
        for n in 1..=PER_CLIENT {
            assert_eq!(g.check("sai", ip(&format!("2001:db8::{n}"))), Ok(false));
        }
        assert!(g.check("dung", ip("2001:db8::ffff")).is_err());
        assert_eq!(g.check("dung", ip("2001:db8:0:1::1")), Ok(true));
    }

    #[test]
    fn many_addresses_together_close_the_form() {
        let g = Gate::new(&VAULT, Some("dung".into()), false).unwrap();
        for n in 0..IN_ALL {
            assert_eq!(g.check("sai", ip(&format!("198.51.100.{n}"))), Ok(false));
        }
        assert!(g.check("dung", ip("203.0.113.9")).is_err());
        assert_eq!(g.wrong.lock().unwrap().len(), IN_ALL);
    }
}
