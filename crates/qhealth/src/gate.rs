//! The two parts of the site that are open only to people the owner switched
//! on (docs/brief/06-ACCOUNT.md): the medicine pages ([`MEDICINES`]) and the
//! prescription vault ([`VAULT`]).
//!
//! - The proof is the sign-in with the QHome account and one group for each
//!   part, asked at every request. Losing the group closes the part within ten
//!   minutes; a sign-in service that does not answer closes it at once.
//! - Without sign-in set up on the server both parts stay closed.
//! - For the medicines this is the only lock (the texts are in this public
//!   repository). The prescriptions are in no repository: the
//!   server decrypts them for a person who passed.

use askama::Template;
use axum::http::{HeaderValue, StatusCode};
use axum::response::Response;
use qid_client::{Refused, login_url};

use crate::app::{Site, html, is_local_path};
use crate::pages::{Chrome, chrome};

/// For every answer that depends on the person: no cache may keep it.
pub const CACHE: &str = "private, no-store";

/// Medicine pages open to everybody: the safety pages that the pages on
/// dengue, flu, measles and first aid send readers to.
pub const OPEN_MEDICINES: [&str; 4] = ["paracetamol", "ibuprofen", "aspirin", "oresol"];

/// A part of the site with its own switch. Texts are Vietnamese, as in `ui.toml`.
pub struct Door {
    /// The switch at the QHome account: group `app:<section>`.
    pub section: &'static str,
    /// The page behind it, where sign-in leads by default.
    path: &'static str,
    nav: &'static str,
    title: &'static str,
    description: &'static str,
    ask: &'static str,
}

pub static MEDICINES: Door = Door {
    section: "health-thuoc",
    path: "/thuoc",
    nav: "thuoc",
    title: "Tra cứu thuốc",
    description: "Mục thuốc cần đăng nhập để xem.",
    ask: "Mục này chỉ mở cho người được cấp quyền. Đăng nhập bằng tài khoản QHome để xem.",
};

pub static VAULT: Door = Door {
    section: "health-don",
    path: "/don-thuoc",
    nav: "",
    title: "Đơn thuốc gia đình",
    description: "Khu vực riêng, cần đăng nhập.",
    ask: "Khu vực riêng của gia đình, chỉ mở cho người được cấp quyền. Đăng nhập bằng tài khoản QHome để xem.",
};

/// Why a door is shut for this visitor.
pub enum Shut {
    /// Sign-in is not set up on this server.
    Off,
    SignedOut,
    /// Signed in, not switched on. The email shows which account it is.
    Denied(String),
    /// The sign-in service does not answer.
    Unavailable,
}

/// The account id of a visitor who may pass.
pub async fn pass(s: &Site, door: &Door) -> Result<String, Shut> {
    #[cfg(test)]
    if let Some(who) = tests::signed_in(&s.headers) {
        return who.pass(door);
    }
    let Some(a) = &s.account else {
        return Err(Shut::Off);
    };
    let shut = |why: Refused, email: String| match why {
        Refused::Denied => Shut::Denied(email),
        Refused::Unavailable => Shut::Unavailable,
        Refused::SignedOut | Refused::CrossSite => Shut::SignedOut,
    };
    let user = a.qid.user(&s.headers).await;
    let user = user.map_err(|why| shut(why, String::new()))?;
    match user.may(door.section) {
        Ok(()) => Ok(user.sub),
        Err(why) => Err(shut(why, user.email)),
    }
}

#[derive(Template)]
#[template(path = "door.html")]
struct DoorPage<'a> {
    page: Chrome<'a>,
    door: &'static Door,
    shut: Shut,
    /// Sign-in, and then the page the visitor wanted.
    login: String,
    back: String,
    /// Medicines that are open to everybody.
    open: Vec<&'a qhealth_content::Medicine>,
}

/// What stands instead of a page behind a door. It says nothing about that
/// page, not even whether it exists. `signed_out` is the status for a visitor
/// who is not signed in: pages answer 200, forms 401.
pub fn ask(
    s: &Site,
    door: &'static Door,
    shut: Shut,
    signed_out: StatusCode,
    back: &str,
) -> Response {
    let mut page = chrome(s, door.title, door.description, door.nav, door.path);
    page.noindex = true;
    let back = if is_local_path(back) {
        back.to_owned()
    } else {
        format!("{}{}", s.lang.base(), door.path)
    };
    let status = match shut {
        Shut::Off | Shut::SignedOut => signed_out,
        Shut::Denied(_) => StatusCode::FORBIDDEN,
        Shut::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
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
        shut,
        login: login_url(&back),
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

/// A stand-in for the sign-in service: in tests the header names the person
/// and the switches. This code is not in the program that users run.
#[cfg(test)]
pub mod tests {
    use super::{Door, Shut};
    use axum::http::HeaderMap;

    pub const HEADER: &str = "x-test-account";

    pub struct Person<'a> {
        name: &'a str,
        may: &'a str,
    }

    /// `an health-thuoc,health-don`; `down` for a service without an answer.
    pub fn signed_in(headers: &HeaderMap) -> Option<Person<'_>> {
        let text = headers.get(HEADER)?.to_str().ok()?;
        let (name, may) = text.split_once(' ').unwrap_or((text, ""));
        Some(Person { name, may })
    }

    impl Person<'_> {
        pub fn pass(&self, door: &Door) -> Result<String, Shut> {
            if self.name == "down" {
                return Err(Shut::Unavailable);
            }
            if self.may.split(',').any(|m| m == door.section) {
                return Ok(self.name.to_owned());
            }
            Err(Shut::Denied(format!("{}@example.com", self.name)))
        }
    }
}
