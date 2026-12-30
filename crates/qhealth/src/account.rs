//! Sign-in with the QHome account and the dishes a person keeps
//! (docs/brief/06-ACCOUNT.md).
//!
//! - Sign-in, sessions and `/auth/…`, `/api/me` come from `vendor/qid-client`.
//!   Without its settings in the environment nothing here exists.
//! - Pages stay the same for everybody, so they can be cached: `app.js` asks
//!   who is there and fills the hearts. Only `/mon-cua-toi`, the endpoints
//!   here and what is behind a door (gate.rs) depend on the person, and nobody
//!   may cache them.
//! - Only dishes can be kept. Medicines, conditions and supplements have no
//!   heart: the account must not hold health data.

use std::path::PathBuf;
use std::sync::Arc;

use askama::Template;
use axum::extract::{Path, Query};
use axum::http::StatusCode;
use axum::http::header::{CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE, LOCATION};
use axum::response::{IntoResponse, Response};
use qhealth_content::{Library, RecipeGroup, text::fold};
use qid_client::{Access, Qid, Refused, User};
use serde::{Deserialize, Serialize};

use crate::app::{Site, html};
use crate::gate::{self, CACHE, noindex};
use crate::pages::{Chrome, FactsView, chrome, missing};
use crate::recipe_list::{MAX_QUERY, card, encode};
use crate::saved::{Item, Store};
use crate::sun;

/// Id of this site at the sign-in service.
const SITE: &str = "health";
const DIR: &str = "/var/lib/health/accounts";

/// From the environment, not from `health.toml`: that file refuses unknown
/// keys, so an older release could not start with it after a roll back.
#[derive(Clone)]
pub struct Settings {
    pub qid: qid_client::Config,
    /// Where the kept dishes are.
    pub dir: PathBuf,
    /// Whether guests see "Đăng nhập" and the hearts. Off until the owner opens
    /// sign-up; who is signed in sees the hearts either way.
    pub guests: bool,
}

impl Settings {
    /// `None` without any `QID_…` setting; an error when they are incomplete.
    pub fn from_lookup(
        origin: &str,
        get: impl Fn(&str) -> Option<String>,
    ) -> Result<Option<Self>, String> {
        let get = |k: &str| get(k).filter(|v| !v.trim().is_empty());
        let keys = ["QID_CLIENT_ID", "QID_CLIENT_SECRET", "QID_REDIRECT_URL"];
        if keys.iter().all(|k| get(k).is_none()) {
            return Ok(None);
        }
        let mut qid = qid_client::Config::from_lookup(SITE, Access::OpenByDefault, get)?;
        qid.sections = [&gate::MEDICINES, &gate::VAULT]
            .map(|d| d.section.to_owned())
            .to_vec();
        // Another host here would refuse every write as coming from elsewhere.
        let want = format!("{origin}/auth/callback");
        if qid.redirect_url != want {
            return Err(format!("QID_REDIRECT_URL must be {want}"));
        }
        let guests = match get("QHEALTH_GUEST_LOGIN").as_deref() {
            None | Some("0") => false,
            Some("1") => true,
            Some(_) => return Err("QHEALTH_GUEST_LOGIN must be 0 or 1".into()),
        };
        Ok(Some(Self {
            qid,
            dir: get("QHEALTH_ACCOUNT_DIR").map_or_else(|| DIR.into(), PathBuf::from),
            guests,
        }))
    }
}

pub struct Account {
    pub qid: Qid,
    pub store: Arc<Store>,
    pub guests: bool,
}

impl Account {
    pub fn new(s: &Settings) -> Result<Self, String> {
        Ok(Self {
            qid: Qid::new(s.qid.clone())?,
            store: Arc::new(Store::open(&s.dir).map_err(|e| format!("{}: {e}", s.dir.display()))?),
            guests: s.guests,
        })
    }
}

/// The person behind a request. A write must also come from this site.
async fn person(s: &Site, writes: bool) -> Result<(&Account, User), Response> {
    let Some(a) = &s.account else {
        return Err(missing(s));
    };
    if writes && !a.qid.same_origin(&s.headers) {
        return Err(Refused::CrossSite.into_response());
    }
    let user = a.qid.user(&s.headers).await;
    user.map(|u| (a, u)).map_err(IntoResponse::into_response)
}

/// Runs a file operation of the store away from the async threads.
async fn on_disk<T: Send + 'static>(
    a: &Account,
    work: impl FnOnce(&Store) -> std::io::Result<T> + Send + 'static,
) -> Result<T, Response> {
    let store = a.store.clone();
    let done = tokio::task::spawn_blocking(move || work(&store)).await;
    match done.map_err(std::io::Error::other).and_then(|r| r) {
        Ok(v) => Ok(v),
        Err(e) => {
            // Never the person: only what went wrong.
            eprintln!("account: saved dishes: {e}");
            let h = [(CACHE_CONTROL, "no-store")];
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                h,
                "Lỗi máy chủ. Thử lại.",
            )
                .into_response())
        }
    }
}

/// `nau-an/pho-bo` and `mon-an/pho-bo`: the address of a dish is its key.
fn known(lib: &Library, key: &str) -> bool {
    match key.split_once('/') {
        Some(("nau-an", slug)) => lib.recipe(slug).is_some(),
        Some(("mon-an", slug)) => lib.dish(slug).is_some(),
        _ => false,
    }
}

fn no_store(res: impl IntoResponse) -> Response {
    ([(CACHE_CONTROL, "no-store")], res).into_response()
}

#[derive(Serialize)]
struct Keys {
    mon: Vec<String>,
}

/// `GET /api/mon-yeu-thich`: what the hearts of a page need.
pub async fn keys(s: Site) -> Result<Response, Response> {
    let (a, user) = person(&s, false).await?;
    let items = on_disk(a, move |st| st.items(&user.sub)).await?;
    let mon = items.into_iter().map(|i| i.key).collect();
    Ok(no_store(axum::Json(Keys { mon })))
}

/// `PUT /api/mon-yeu-thich/{kind}/{slug}`.
pub async fn keep(
    s: Site,
    Path((kind, slug)): Path<(String, String)>,
) -> Result<Response, Response> {
    let (a, user) = person(&s, true).await?;
    let key = format!("{kind}/{slug}");
    if !known(s.lib(), &key) {
        return Ok(no_store(StatusCode::NOT_FOUND));
    }
    on_disk(a, move |st| st.add(&user.sub, &key, sun::now())).await?;
    Ok(no_store(StatusCode::NO_CONTENT))
}

/// `DELETE /api/mon-yeu-thich/{kind}/{slug}`: also for a dish the site no
/// longer has.
pub async fn drop_one(
    s: Site,
    Path((kind, slug)): Path<(String, String)>,
) -> Result<Response, Response> {
    let (a, user) = person(&s, true).await?;
    let key = format!("{kind}/{slug}");
    on_disk(a, move |st| st.remove(&user.sub, &key)).await?;
    Ok(no_store(StatusCode::NO_CONTENT))
}

/// `POST /mon-cua-toi/xoa-het`.
pub async fn erase(s: Site) -> Result<Response, Response> {
    let (a, user) = person(&s, true).await?;
    on_disk(a, move |st| st.erase(&user.sub)).await?;
    let to = format!("{}/mon-cua-toi", s.lang.base());
    Ok(no_store((StatusCode::SEE_OTHER, [(LOCATION, to)])))
}

/// `GET /mon-cua-toi/tai-ve`: everything the site holds about this person.
pub async fn download(s: Site) -> Result<Response, Response> {
    let (a, user) = person(&s, false).await?;
    let items = on_disk(a, move |st| st.items(&user.sub)).await?;
    let text = export(s.lib(), &s.cfg.public_origin, &items);
    let head = [
        (CONTENT_TYPE, "application/json; charset=utf-8"),
        (
            CONTENT_DISPOSITION,
            "attachment; filename=\"mon-cua-toi.json\"",
        ),
    ];
    Ok(no_store((head, text)))
}

fn export(lib: &Library, origin: &str, items: &[Item]) -> String {
    let list: Vec<_> = items
        .iter()
        .map(|i| {
            serde_json::json!({
                "ten": name(lib, &i.key),
                "dia_chi": format!("{origin}/{}", i.key),
                "them_luc": i.at,
            })
        })
        .collect();
    let all = serde_json::json!({ "mon_cua_toi": list });
    serde_json::to_string_pretty(&all).unwrap_or_default()
}

fn name<'a>(lib: &'a Library, key: &str) -> Option<&'a str> {
    let (kind, slug) = key.split_once('/')?;
    if kind == "nau-an" {
        lib.recipe(slug).map(|r| r.name.as_str())
    } else {
        lib.dish(slug).map(|d| d.name.as_str())
    }
}

// ---------------------------------------------------------------- page

/// The group of the dishes under `/mon-an` in the filter; recipes have their
/// own groups.
const DISHES: (&str, &str) = ("mon-an", "Món ăn, chỉ có calo");

struct MineCard<'a> {
    key: String,
    name: &'a str,
    photo: Option<&'a str>,
    meta: String,
    group: (&'static str, &'static str),
}

struct Chip {
    label: &'static str,
    href: String,
    count: usize,
    on: bool,
}

#[derive(Template)]
#[template(path = "mine.html")]
struct MinePage<'a> {
    page: Chrome<'a>,
    email: String,
    /// Dishes kept, before the search and the filter.
    all: usize,
    q: String,
    group: &'static str,
    chips: Vec<Chip>,
    cards: Vec<MineCard<'a>>,
}

#[derive(Template)]
#[template(path = "mine_guest.html")]
struct GuestPage<'a> {
    page: Chrome<'a>,
}

#[derive(Default, Deserialize)]
pub struct MineQuery {
    #[serde(default)]
    q: String,
    #[serde(default)]
    nhom: String,
}

fn mine_chrome(s: &Site) -> Chrome<'_> {
    let mut page = chrome(
        s,
        "Món của tôi",
        "Các món bạn đã lưu, mở được trên mọi máy bạn đăng nhập.",
        "",
        "/mon-cua-toi",
    );
    page.noindex = true;
    page
}

/// `GET /mon-cua-toi`.
pub async fn mine(s: Site, Query(q): Query<MineQuery>) -> Result<Response, Response> {
    let Some(a) = &s.account else {
        return Ok(missing(&s));
    };
    let Ok(user) = a.qid.user(&s.headers).await else {
        let page = mine_chrome(&s);
        return Ok(noindex(html(
            StatusCode::OK,
            GuestPage { page }.render(),
            CACHE,
        )));
    };
    let sub = user.sub.clone();
    let items = on_disk(a, move |st| st.items(&sub)).await?;
    Ok(noindex(html(
        StatusCode::OK,
        view(&s, user.email, &items, &q).render(),
        CACHE,
    )))
}

/// The last one kept comes first. Dishes the site no longer has are left out.
fn view<'a>(s: &'a Site, email: String, items: &[Item], q: &MineQuery) -> MinePage<'a> {
    let cards: Vec<MineCard> = items.iter().rev().filter_map(|i| of(s, &i.key)).collect();
    let text: String = q.q.trim().chars().take(MAX_QUERY).collect();
    let words = fold(&text);
    let found = |c: &MineCard| {
        let name = fold(c.name);
        words.split_whitespace().all(|w| name.contains(w))
    };
    let mut groups: Vec<(&str, &str)> = RecipeGroup::ALL.map(|g| (g.key(), g.label())).to_vec();
    groups.push(DISHES);
    let group = groups.iter().find(|g| g.0 == q.nhom).map_or("", |g| g.0);
    let href = |group: &str| {
        let pairs = [("q", encode(&text)), ("nhom", group.to_owned())];
        let on = pairs.iter().filter(|(_, v)| !v.is_empty());
        let list: Vec<String> = on.map(|(k, v)| format!("{k}={v}")).collect();
        let mark = if list.is_empty() { "" } else { "?" };
        format!("{}/mon-cua-toi{mark}{}", s.lang.base(), list.join("&"))
    };
    let chips = groups
        .iter()
        .filter(|g| cards.iter().any(|c| c.group.0 == g.0))
        .map(|&(key, label)| Chip {
            label,
            href: href(if key == group { "" } else { key }),
            count: cards
                .iter()
                .filter(|c| c.group.0 == key && found(c))
                .count(),
            on: key == group,
        })
        .collect();
    let all = cards.len();
    let cards = cards
        .into_iter()
        .filter(|c| (group.is_empty() || c.group.0 == group) && found(c))
        .collect();
    MinePage {
        page: mine_chrome(s),
        email,
        all,
        q: text,
        group,
        chips,
        cards,
    }
}

fn of<'a>(s: &'a Site, key: &str) -> Option<MineCard<'a>> {
    let lib = s.lib();
    let (kind, slug) = key.split_once('/')?;
    let key = key.to_owned();
    if kind == "nau-an" {
        let c = card(s, lib.recipe(slug)?);
        return Some(MineCard {
            key,
            name: &c.r.name,
            photo: Some(c.photo),
            meta: format!("≈{} kcal · {}", c.facts.kcal, c.time),
            group: (c.r.group.key(), c.r.group.label()),
        });
    }
    let d = lib.dish(slug)?;
    Some(MineCard {
        key,
        name: &d.name,
        photo: None,
        meta: format!("{} · ≈{} kcal", d.serving, FactsView::of(s, d).kcal),
        group: DISHES,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderMap;

    const ORIGIN: &str = "https://health.example";

    fn settings(more: &[(&str, &str)]) -> Result<Option<Settings>, String> {
        Settings::from_lookup(ORIGIN, |k| {
            let v = more.iter().find(|(n, _)| *n == k)?.1;
            Some(v.to_owned())
        })
    }

    #[test]
    fn off_without_settings_and_strict_with_some() {
        assert!(settings(&[]).unwrap().is_none());
        assert!(settings(&[("QHEALTH_GUEST_LOGIN", "1")]).unwrap().is_none());
        assert!(settings(&[("QID_CLIENT_SECRET", "x")]).is_err());
        let all = |url| {
            [
                ("QID_CLIENT_ID", "health"),
                ("QID_CLIENT_SECRET", "x"),
                ("QID_REDIRECT_URL", url),
            ]
        };
        assert!(settings(&all("https://other.example/auth/callback")).is_err());
        let ok = all("https://health.example/auth/callback");
        let s = settings(&ok).unwrap().unwrap();
        assert!(!s.guests && s.dir == std::path::Path::new(DIR));
        let bad = [&ok[..], &[("QHEALTH_GUEST_LOGIN", "yes")]].concat();
        assert!(settings(&bad).is_err());
    }

    fn site(name: &str) -> (Site, PathBuf) {
        let dir =
            std::env::temp_dir().join(format!("qhealth-account-{name}-{}", std::process::id()));
        let mut cfg = crate::config::Config::local();
        cfg.public_origin = ORIGIN.into();
        cfg.secure_cookies = true;
        cfg.account = settings(&[
            ("QID_CLIENT_ID", "health"),
            ("QID_CLIENT_SECRET", "x"),
            ("QID_REDIRECT_URL", "https://health.example/auth/callback"),
            ("QHEALTH_ACCOUNT_DIR", dir.to_str().unwrap()),
        ])
        .unwrap();
        let s = Site::for_test(crate::state(cfg).unwrap(), HeaderMap::new());
        (s, dir)
    }

    #[test]
    fn the_list_is_newest_first_and_can_be_narrowed() {
        let (s, dir) = site("list");
        let item = |key: &str, at| Item {
            key: key.into(),
            at,
        };
        let dish = format!("mon-an/{}", s.lib().dishes[0].slug);
        let items = [
            item("nau-an/bo-luc-lac", 1),
            item("nau-an/mon-da-go", 2),
            item(&dish, 3),
            item("nau-an/sup-nam-chay", 4),
            item("thuoc/paracetamol", 5),
        ];
        let show = |q: &str, nhom: &str| {
            let q = MineQuery {
                q: q.into(),
                nhom: nhom.into(),
            };
            view(&s, "an@example.com".into(), &items, &q)
        };
        let keys =
            |p: &MinePage| -> Vec<String> { p.cards.iter().map(|c| c.key.clone()).collect() };
        let all = show("", "");
        assert_eq!(all.all, 3, "a dish taken off the site is skipped");
        assert_eq!(
            keys(&all),
            ["nau-an/sup-nam-chay", &dish, "nau-an/bo-luc-lac"]
        );
        assert_eq!(keys(&show("luc lac BÒ", "")), ["nau-an/bo-luc-lac"]);
        assert_eq!(keys(&show("", "canh")), ["nau-an/sup-nam-chay"]);
        assert_eq!(keys(&show("", "mon-an")), [dish.as_str()]);
        assert_eq!(keys(&show("", "<script>")).len(), 3);
        let html = show("<b>", "xao").render().unwrap();
        assert!(!html.contains("<b>\"") && html.contains("an@example.com"));
        let text = export(s.lib(), ORIGIN, &items[..1]);
        assert!(text.contains("https://health.example/nau-an/bo-luc-lac"));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn only_dishes_can_be_kept() {
        let lib = Library::load().unwrap();
        assert!(known(&lib, "nau-an/bo-luc-lac"));
        assert!(known(&lib, &format!("mon-an/{}", lib.dishes[0].slug)));
        for key in [
            "thuoc/paracetamol",
            "benh/gut",
            "nau-an/khong-co",
            "nau-an/../x",
            "",
        ] {
            assert!(!known(&lib, key), "{key}");
        }
    }
}
