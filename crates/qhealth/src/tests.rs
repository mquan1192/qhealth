//! Router tests: every page renders, headers are set, the vault flow works
//! and refuses what it must.

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use tower::ServiceExt;

use crate::config::{Config, VaultConfig};
use qhealth_content::Lang;
use qhealth_vault::{KdfParams, Pepper, seal};

const SAMPLE: &str = include_str!("../../../config/example/vault-sample.toml");
const PIN: &str = "246810";
/// A signed-in person with both switches, for [`as_person`].
const BOTH: &str = "an health-thuoc,health-don";

struct Fixture {
    app: Router,
    dir: std::path::PathBuf,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn fixture(name: &str, with_vault: bool) -> Fixture {
    let dir = std::env::temp_dir().join(format!("qhealth-test-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut cfg = Config::local();
    if with_vault {
        let pepper = Pepper::generate().unwrap();
        std::fs::write(dir.join("pepper"), pepper.to_file_text()).unwrap();
        let env = seal(SAMPLE.as_bytes(), PIN, &pepper, KdfParams::TEST).unwrap();
        std::fs::write(dir.join("vault.qhv"), env.to_file_text()).unwrap();
        cfg.vault = Some(VaultConfig {
            file: dir.join("vault.qhv"),
            pepper_file: Some(dir.join("pepper")),
            guard_file: dir.join("guard.json"),
            idle_minutes: 10,
            max_minutes: 30,
        });
    }
    let state = crate::state(cfg).unwrap();
    Fixture {
        app: crate::app::router(state),
        dir,
    }
}

async fn get(app: &Router, uri: &str) -> (StatusCode, axum::http::HeaderMap, String) {
    send(app, Request::get(uri).body(Body::empty()).unwrap()).await
}

fn as_person(mut req: Request<Body>, who: &str) -> Request<Body> {
    req.headers_mut()
        .insert(crate::gate::tests::HEADER, who.parse().unwrap());
    req
}

/// Like [`get`], for a person with both switches.
async fn get_inside(f: &Fixture, uri: &str) -> (StatusCode, axum::http::HeaderMap, String) {
    send_in(f, Request::get(uri).body(Body::empty()).unwrap()).await
}

/// Like [`send`], for a person with both switches.
async fn send_in(f: &Fixture, req: Request<Body>) -> (StatusCode, axum::http::HeaderMap, String) {
    send(&f.app, as_person(req, BOTH)).await
}

async fn send(app: &Router, req: Request<Body>) -> (StatusCode, axum::http::HeaderMap, String) {
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let headers = res.headers().clone();
    let bytes = axum::body::to_bytes(res.into_body(), 4 << 20)
        .await
        .unwrap();
    (
        status,
        headers,
        String::from_utf8_lossy(&bytes).into_owned(),
    )
}

fn post_pin(pin: &str, cookie: Option<&str>) -> Request<Body> {
    let mut b = Request::post("/don-thuoc/mo-khoa")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .header("sec-fetch-site", "same-origin");
    if let Some(c) = cookie {
        b = b.header(header::COOKIE, c);
    }
    b.body(Body::from(format!("pin={pin}"))).unwrap()
}

#[tokio::test]
async fn the_sitemap_lists_open_pages_that_answer() {
    let f = fixture("sitemap", false);
    let (_, headers, body) = get(&f.app, "/sitemap.xml").await;
    assert!(headers["content-type"].to_str().unwrap().contains("xml"));
    let origin = Config::local().public_origin;
    let paths: Vec<&str> = body
        .split("<loc>")
        .skip(1)
        .map(|s| s.split('<').next().unwrap())
        .map(|s| s.strip_prefix(origin.as_str()).unwrap())
        .collect();
    assert!(paths.len() > 700, "{}", paths.len());
    let mut titles = std::collections::HashMap::new();
    for p in &paths {
        let (status, _, html) = get(&f.app, p).await;
        assert_eq!(status, StatusCode::OK, "{p}");
        assert!(!html.contains("noindex"), "{p}");
        let title = html.split("<title>").nth(1).unwrap();
        let title = title.split("</title>").next().unwrap().to_owned();
        if let Some(other) = titles.insert(title.clone(), p) {
            panic!("{p} and {other} share the title {title:?}");
        }
    }
    let medicines = paths.iter().filter(|p| p.starts_with("/thuoc/")).count();
    assert_eq!(medicines, crate::gate::OPEN_MEDICINES.len());
    assert!(!paths.iter().any(|p| p.starts_with("/don-thuoc")));
}

#[tokio::test]
async fn large_text_is_a_switch_that_stays() {
    let f = fixture("large", false);
    let (_, _, small) = get(&f.app, "/bmi").await;
    assert!(!small.contains("data-chu-to"), "off at first");
    let req = Request::get("/bmi")
        .header("cookie", "qh_co_chu=to")
        .body(Body::empty())
        .unwrap();
    let (_, _, big) = send(&f.app, req).await;
    assert!(big.contains("data-chu-to=\"1\""));
}

/// Every address of the Vietnamese site.
fn all_pages() -> Vec<String> {
    let state = crate::state(Config::local()).unwrap();
    let lib = &state.libs[0];
    let mut uris: Vec<String> = [
        "/",
        "/dinh-duong",
        "/thuc-pham",
        "/mon-an",
        "/nau-an",
        "/benh",
        "/theo-tuoi",
        "/thuoc",
        "/thuc-pham-chuc-nang",
        "/bac-si",
        "/bo-y-te",
        "/nguon",
        "/bmi",
        "/muc",
        "/tim-kiem",
        "/tim-kiem?q=vitamin",
        "/don-thuoc",
        "/healthz",
        "/robots.txt",
        "/sitemap.xml",
        "/site.webmanifest",
        "/favicon.svg",
        "/favicon.ico",
        "/apple-touch-icon.png",
        "/api/goi-y?q=s%E1%BA%AFt",
        "/thuc-pham?chat=sat",
        "/tim-kiem?q=viem+xoang",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    uris.extend(
        lib.nutrients
            .iter()
            .map(|n| format!("/dinh-duong/{}", n.slug)),
    );
    uris.extend(lib.foods.iter().map(|x| format!("/thuc-pham/{}", x.slug)));
    uris.extend(lib.dishes.iter().map(|x| format!("/mon-an/{}", x.slug)));
    uris.extend(lib.recipes.iter().map(|x| format!("/nau-an/{}", x.slug)));
    uris.extend(lib.stages.iter().map(|x| format!("/theo-tuoi/{}", x.slug)));
    uris.extend(lib.medicines.iter().map(|x| format!("/thuoc/{}", x.slug)));
    uris.extend(
        lib.supplements
            .iter()
            .map(|x| format!("/thuc-pham-chuc-nang/{}", x.slug)),
    );
    uris.extend(
        lib.guides
            .iter()
            .map(|x| format!("/huong-dan/{}", x.meta.slug)),
    );
    uris
}

#[tokio::test]
async fn every_listed_page_renders() {
    let f = fixture("pages", false);
    for uri in &all_pages() {
        let (status, headers, body) = get_inside(&f, uri).await;
        assert_eq!(status, StatusCode::OK, "{uri}");
        assert!(
            headers.get("content-security-policy").is_some(),
            "{uri}: CSP"
        );
        assert_eq!(headers.get("x-content-type-options").unwrap(), "nosniff");
        if headers
            .get(header::CONTENT_TYPE)
            .unwrap()
            .to_str()
            .unwrap()
            .starts_with("text/html")
        {
            assert!(body.contains("<html lang=\"vi\""), "{uri}");
            assert!(
                body.contains("không phải lời khuyên y khoa"),
                "{uri}: disclaimer"
            );
            assert!(!body.contains("<script>"), "{uri}: inline script");
        }
    }
}

/// The owner of the videos allows them on this condition: the name and the
/// link of the channel, for everyone to see.
#[tokio::test]
async fn recipe_filters() {
    let f = fixture("recipe-filters", false);
    let page = async |q: &str| {
        let (status, _, body) = get(&f.app, &format!("/nau-an{q}")).await;
        assert_eq!(status, StatusCode::OK, "{q}");
        body
    };
    let (_, _, body) = get(&f.app, "/nau-an?benh=tieu-duong").await;
    assert!(body.contains("fit-note") && body.contains("QHealth tự chia"));
    assert!(!body.contains("/nau-an/dau-chao-quay"));
    let (_, _, body) = get(&f.app, "/nau-an/bo-luc-lac").await;
    assert_eq!(body.matches(r#"<details class="fit">"#).count(), 4);
    let soup = "/nau-an/sup-nam-chay";
    let beef = "/nau-an/bo-luc-lac";
    let all = page("").await;
    // The groups come in order, one page of cards at a time.
    assert!(all.contains(soup) && all.contains("trang=2"));
    assert!(page("?nhom=xao").await.contains(beef));
    let some = page("?nhom=canh").await;
    assert!(some.contains(soup) && !some.contains(beef));
    let some = page("?q=thit+bo").await;
    assert!(some.contains(beef) && !some.contains(soup));
    // A wish in the text turns its filter on and leaves the box.
    let some = page("?q=mon+chay").await;
    assert!(some.contains(soup) && !some.contains(beef));
    assert!(some.contains(r#"name="chay" value="1""#) && some.contains(r#"value="" "#));
    // Nothing fits both: the page says what to drop.
    let none = page("?nhom=canh&chinh=bo").await;
    assert!(!none.contains(soup) && none.contains("Bỏ “"));
    // Nonsense in the address is ignored, and text is escaped.
    let odd = page("?nhom=x&chinh=,&trang=999&q=%3Cscript%3E").await;
    assert!(!odd.contains("<script>&") && !odd.contains("“<script>"));
}

#[tokio::test]
async fn recipes_credit_the_channel() {
    let f = fixture("recipes", false);
    let state = crate::state(Config::local()).unwrap();
    for (n, r) in state.libs[0].recipes.iter().enumerate() {
        let (status, _, body) = get(&f.app, &format!("/nau-an/{}", r.slug)).await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains(&r.video.channel));
        assert!(body.contains(&format!("href=\"{}\"", r.video.channel_url)));
        assert!(body.contains(&format!("watch?v={}", r.video.id)));
        assert!(r.steps.iter().all(|s| !s.time.is_empty()), "{}", r.slug);
        let count = |what: &str| body.matches(what).count();
        assert_eq!(count(r#"class="step-how""#), r.steps.len(), "{}", r.slug);
        let done = r.steps.iter().filter(|s| !s.done.is_empty()).count();
        assert_eq!(count(r#"class="step-done""#), done, "{}", r.slug);
        assert!(body.contains(r#"id="rt-h""#));
        // Every picture is drawn small in `poster`; full size is slow.
        if n >= 3 {
            continue;
        }
        let uri = format!("/nau-an/{}/cong-thuc.png", r.slug);
        let (status, headers, body) = get(&f.app, &uri).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers.get(header::CONTENT_TYPE).unwrap(), "image/png");
        assert!(body.contains("PNG") && body.len() > 100_000);
    }
}

/// The owner wants the recipes easy to find: menu, phone bar and home page.
#[tokio::test]
async fn recipes_are_in_the_menu() {
    let f = fixture("recipe-menu", false);
    let (_, _, home) = get(&f.app, "/").await;
    assert!(home.matches(r#"href="/nau-an""#).count() >= 3);
    assert_eq!(home.matches(r#"href="/nau-an/"#).count(), 4);
    let (_, _, list) = get(&f.app, "/nau-an").await;
    let current = r#"href="/nau-an" aria-current="page""#;
    assert_eq!(list.matches(current).count(), 2);
}

#[tokio::test]
async fn unknown_pages_are_404() {
    let f = fixture("404", false);
    for uri in [
        "/khong-co",
        "/dinh-duong/khong-co",
        "/thuc-pham/x",
        "/nau-an/x",
        "/nau-an/x/cong-thuc.png",
        "/thuoc/x",
        "/assets/app.css",
        "/huong-dan/x",
    ] {
        let (status, headers, body) = get_inside(&f, uri).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(headers.get(header::CACHE_CONTROL).unwrap(), "no-store");
        assert!(
            body.contains("Không tìm thấy") || body == "not found",
            "{uri}"
        );
    }
}

#[tokio::test]
async fn hashed_assets_are_immutable() {
    let f = fixture("assets", false);
    let (_, _, home) = get(&f.app, "/").await;
    let css = home
        .split("href=\"/assets/")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    assert!(css.starts_with("app.") && css.ends_with(".css"), "{css}");
    let (status, headers, _) = get(&f.app, &format!("/assets/{css}")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers.get(header::CACHE_CONTROL).unwrap(),
        crate::assets::IMMUTABLE
    );
}

#[tokio::test]
async fn theme_cookie_and_redirect() {
    let f = fixture("theme", false);
    let (status, headers, _) = get(&f.app, "/giao-dien?chon=dark&ve=/thuoc").await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(headers.get(header::LOCATION).unwrap(), "/thuoc");
    assert!(
        headers
            .get(header::SET_COOKIE)
            .unwrap()
            .to_str()
            .unwrap()
            .starts_with("qh_giao_dien=dark; ")
    );
    let (_, headers, _) = get(&f.app, "/giao-dien?chon=dark&ve=//evil.example").await;
    assert_eq!(headers.get(header::LOCATION).unwrap(), "/");
    let req = Request::get("/")
        .header(header::COOKIE, "qh_giao_dien=dark")
        .body(Body::empty())
        .unwrap();
    let (_, _, body) = send(&f.app, req).await;
    assert!(body.contains("data-theme=\"dark\""));
    assert!(body.contains("value=\"dark\" aria-pressed=\"true\""));
    // Without a choice: the sun's theme, never the device's.
    let (_, _, body) = get(&f.app, "/").await;
    assert!(
        body.contains("value=\"auto\" aria-pressed=\"true\"")
            && !body.contains("data-theme=\"auto\"")
            && body.contains("data-sun=\"")
    );
}

/// Dark mode extensions and Chrome's Auto Dark Theme leave the page alone:
/// the site has its own dark theme.
#[tokio::test]
async fn forced_dark_mode_is_locked_out() {
    let f = fixture("darklock", false);
    for (cookie, scheme) in [
        ("qh_giao_dien=light", "only light"),
        ("qh_giao_dien=dark", "only dark"),
    ] {
        let req = Request::get("/")
            .header(header::COOKIE, cookie)
            .body(Body::empty())
            .unwrap();
        let (_, _, body) = send(&f.app, req).await;
        assert!(body.contains("<meta name=\"darkreader-lock\">"));
        let meta = format!("<meta name=\"color-scheme\" content=\"{scheme}\">");
        assert!(body.contains(&meta), "{cookie}: {meta}");
    }
}

#[tokio::test]
async fn vault_not_configured() {
    let f = fixture("novault", false);
    let (status, _, body) = get_inside(&f, "/don-thuoc").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("chưa được bật"));
    let (status, _, _) = send_in(&f, post_pin(PIN, None)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn vault_unlock_view_lock() {
    let f = fixture("vault", true);
    let (status, headers, body) = get_inside(&f, "/don-thuoc").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get(header::CACHE_CONTROL).unwrap(), "no-store");
    assert_eq!(headers.get("x-robots-tag").unwrap(), "noindex, nofollow");
    assert!(body.contains("name=\"pin\""));
    assert!(!body.contains("Thành viên A"));

    let (status, headers, _) = send_in(&f, post_pin(PIN, None)).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    let set = headers
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned();
    assert!(
        set.contains("HttpOnly") && set.contains("SameSite=Strict"),
        "{set}"
    );
    let cookie = set.split(';').next().unwrap().to_owned();

    let req = Request::get("/don-thuoc")
        .header(header::COOKIE, &cookie)
        .body(Body::empty())
        .unwrap();
    let (status, headers, body) = send_in(&f, req).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get(header::CACHE_CONTROL).unwrap(), "no-store");
    assert!(body.contains("Thành viên A") && body.contains("Thuốc mẫu X 5 mg"));

    let req = Request::post("/don-thuoc/khoa")
        .header("sec-fetch-site", "same-origin")
        .header(header::COOKIE, &cookie)
        .body(Body::empty())
        .unwrap();
    let (status, _, _) = send_in(&f, req).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    let req = Request::get("/don-thuoc")
        .header(header::COOKIE, &cookie)
        .body(Body::empty())
        .unwrap();
    let (_, _, body) = send_in(&f, req).await;
    assert!(!body.contains("Thành viên A"), "session must end on lock");

    // A made-up session id shows nothing.
    let req = Request::get("/don-thuoc")
        .header(header::COOKIE, "qh_vault=00ff")
        .body(Body::empty())
        .unwrap();
    let (_, _, body) = send_in(&f, req).await;
    assert!(!body.contains("Thành viên A"));
}

#[tokio::test]
async fn vault_wrong_pins_lock_out_and_persist() {
    let f = fixture("vaultlock", true);
    for left in [2, 1, 0] {
        let (status, _, body) = send_in(&f, post_pin("000000", None)).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert!(body.contains(&format!("Còn {left} lần thử")), "{body}");
    }
    let (status, _, body) = send_in(&f, post_pin("000000", None)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(body.contains("Tạm khóa"));
    // Even the right PIN is refused while locked.
    let (status, headers, body) = send_in(&f, post_pin(PIN, None)).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert!(headers.get(header::SET_COOKIE).is_none());
    assert!(!body.contains("name=\"pin\""), "no form while locked");
    let saved = std::fs::read_to_string(f.dir.join("guard.json")).unwrap();
    assert!(saved.contains("\"failures\":4"), "{saved}");
}

#[tokio::test]
async fn vault_rejects_cross_site_and_bad_format() {
    let f = fixture("vaultcsrf", true);
    let req = Request::post("/don-thuoc/mo-khoa")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .header("sec-fetch-site", "cross-site")
        .body(Body::from(format!("pin={PIN}")))
        .unwrap();
    let (status, _, _) = send_in(&f, req).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let req = Request::post("/don-thuoc/mo-khoa")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .header(header::ORIGIN, "https://evil.example")
        .body(Body::from(format!("pin={PIN}")))
        .unwrap();
    let (status, _, _) = send_in(&f, req).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _, _) = send_in(&f, post_pin("12ab56", None)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    // A malformed PIN is not counted as a guess.
    assert!(!f.dir.join("guard.json").exists());
}

#[tokio::test]
async fn theme_redirect_rejects_tricks() {
    let f = fixture("redirect", false);
    for ve in [
        "/%09/evil.example/x",
        "/%5Cevil.example",
        "//evil.example",
        "https://evil.example",
        "/a%20b",
        "/%0A/evil",
    ] {
        let (_, headers, _) = get(&f.app, &format!("/giao-dien?chon=dark&ve={ve}")).await;
        assert_eq!(headers.get(header::LOCATION).unwrap(), "/", "{ve}");
    }
    let (_, headers, _) = get(&f.app, "/giao-dien?chon=light&ve=/tim-kiem%3Fq%3Dsat").await;
    assert_eq!(headers.get(header::LOCATION).unwrap(), "/tim-kiem?q=sat");
}

#[tokio::test]
async fn vault_origin_fallback() {
    let f = fixture("origin", true);
    let post = |origin: Option<&str>| {
        let mut b = Request::post("/don-thuoc/mo-khoa")
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded");
        if let Some(o) = origin {
            b = b.header(header::ORIGIN, o);
        }
        b.body(Body::from(format!("pin={PIN}"))).unwrap()
    };
    let (status, _, _) = send_in(&f, post(Some("http://127.0.0.1:8095"))).await;
    assert_eq!(status, StatusCode::SEE_OTHER, "matching Origin is accepted");
    let (status, _, _) = send_in(&f, post(None)).await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "no Origin and no Sec-Fetch-Site is refused"
    );
}

#[tokio::test]
async fn vault_guard_reset_and_reload_without_restart() {
    let f = fixture("reload", true);
    for _ in 0..4 {
        send_in(&f, post_pin("000000", None)).await;
    }
    let (status, _, _) = send_in(&f, post_pin(PIN, None)).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    // The operator resets the guard file while the server runs.
    qhealth_vault::Guard::fresh_at(f.dir.join("guard.json"))
        .reset()
        .unwrap();
    let (status, _, _) = send_in(&f, post_pin(PIN, None)).await;
    assert_eq!(
        status,
        StatusCode::SEE_OTHER,
        "reset takes effect without restart"
    );
    // A corrupt guard file closes the vault but not the site.
    std::fs::write(f.dir.join("guard.json"), "garbage").unwrap();
    let (status, _, _) = send_in(&f, post_pin(PIN, None)).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    let (status, _, _) = get(&f.app, "/").await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn vault_bad_content_is_not_logged_and_not_shown() {
    let f = fixture("badcontent", true);
    let pepper = Pepper::parse(&std::fs::read_to_string(f.dir.join("pepper")).unwrap()).unwrap();
    let secret = "[[members]]\nid='x'\nname='BÍ MẬT'\n[[prescriptions]]\nmember='nobody'\ntitle='TÊN ĐƠN BÍ MẬT'\ndate='2026-01-01'\n[[prescriptions.items]]\ndrug='d'\n";
    let env = seal(secret.as_bytes(), PIN, &pepper, KdfParams::TEST).unwrap();
    std::fs::write(f.dir.join("vault.qhv"), env.to_file_text()).unwrap();
    let (status, _, body) = send_in(&f, post_pin(PIN, None)).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert!(!body.contains("BÍ MẬT"));
    let guard = std::fs::read_to_string(f.dir.join("guard.json")).unwrap();
    assert!(
        guard.contains("\"failures\":0"),
        "right PIN is not a failure: {guard}"
    );
}

#[test]
fn https_origin_needs_secure_cookies() {
    assert!(Config::parse("public_origin = \"https://a\"\nsecure_cookies = false").is_err());
    assert!(
        Config::parse("public_origin = \"http://127.0.0.1:1\"\nsecure_cookies = false").is_ok()
    );
}

#[tokio::test]
async fn bmi_computes_on_the_server() {
    let f = fixture("bmi", false);
    let (st, h, body) = get(&f.app, "/bmi?cao=165&nang=68").await;
    assert_eq!(st, StatusCode::OK);
    assert!(body.contains("Béo phì độ I"), "68 kg at 165 cm is BMI 25.0");
    assert!(body.contains(">25<"), "value shown the Vietnamese way");
    assert_eq!(h.get(header::CACHE_CONTROL).unwrap(), "private, no-store");

    let (_, _, body) = get(&f.app, "/bmi?cao=170&nang=60").await;
    assert!(body.contains("20,8") && body.contains("Bình thường"));

    // Waist: 92 cm for a man is over the 90 cm line; for a woman 78 cm is not over 80.
    let (_, _, body) = get(&f.app, "/bmi?cao=170&nang=60&gioi=nam&vong=92").await;
    assert!(body.contains("data-bmi-waist>"), "waist warning shown");
    let (_, _, body) = get(&f.app, "/bmi?cao=170&nang=60&gioi=nu&vong=78").await;
    assert!(body.contains("data-bmi-waist hidden"));

    // Mistakes are explained, not computed.
    let (st, _, body) = get(&f.app, "/bmi?cao=1,65&nang=68").await;
    assert_eq!(st, StatusCode::OK);
    assert!(body.contains("Chiều cao cần trong khoảng"));
    let (_, _, body) = get(&f.app, "/bmi?cao=abc&nang=%3Cscript%3E").await;
    assert!(body.contains("bằng số") && !body.contains("<script>"));

    // The blank form is cacheable and lists its sources.
    let (_, h, body) = get(&f.app, "/bmi").await;
    assert_eq!(h.get(header::CACHE_CONTROL).unwrap(), "public, max-age=300");
    assert!(body.contains("2892/QĐ-BYT"));
}

#[tokio::test]
async fn sex_specific_items_carry_a_symbol_and_a_filter() {
    let f = fixture("sex", false);
    let (st, _, body) = get(&f.app, "/theo-tuoi/50-64-tuoi").await;
    assert_eq!(st, StatusCode::OK);
    assert!(
        body.contains("data-sex-filter hidden"),
        "filter waits for JavaScript"
    );
    assert!(body.contains(r#"data-sex="nam""#) && body.contains('♂'));
    assert!(body.contains(r#"data-sex="nu""#) && body.contains('♀'));
    assert!(body.contains("Dành cho nữ:"), "screen readers hear the sex");

    // A stage with nothing sex-specific offers no filter.
    let (_, _, body) = get(&f.app, "/theo-tuoi/0-1-tuoi").await;
    assert!(!body.contains("data-sex-filter"));

    // Intake rows: "Nam 20–29 tuổi" is for men, "Phụ nữ có thai" for women,
    // "Nam, nữ …" for everyone.
    let (_, _, body) = get(&f.app, "/dinh-duong/nang-luong").await;
    assert!(
        body.contains(r#"<tr role="row" data-sex="nam">"#)
            && body.contains(r#"<tr role="row" data-sex="nu">"#)
    );

    // Plain words: screening pages say "tuyến vú".
    let (_, _, body) = get(&f.app, "/theo-tuoi/40-49-tuoi").await;
    assert!(body.contains("Khám tuyến vú"));
}

#[test]
fn formal_disease_name_finds_the_everyday_one() {
    let lib = qhealth_content::Library::load().unwrap();
    let formal = lib.search("đái tháo đường", 50).len();
    assert!(formal > 0);
    assert_eq!(formal, lib.search("tiểu đường", 50).len());
}

#[test]
fn offered_topics_have_results() {
    for lib in qhealth_content::Library::load_all().expect("content") {
        for t in crate::pages::TOPICS {
            let t = lib.t(t);
            assert!(!lib.search(t, 5).is_empty(), "{t}");
        }
    }
}

#[tokio::test]
async fn search_suggests_and_explains_an_empty_result() {
    let f = fixture("search", false);
    let (st, h, body) = get_inside(&f, "/api/goi-y?q=cao+huy%E1%BA%BF").await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(h["cache-control"], "no-store");
    assert!(body.contains("/thuoc/amlodipin"), "{body}");
    let (_, _, body) = get(&f.app, "/api/goi-y").await;
    assert_eq!(body, "[]");
    let (_, _, body) = get(&f.app, "/tim-kiem?q=vi%C3%AAm+xoang").await;
    assert!(body.contains("Chưa có trang nào về") && body.contains("Chủ đề hay tìm"));
}

#[tokio::test]
async fn foods_rank_by_a_nutrient() {
    let f = fixture("rank", false);
    let (_, _, body) = get(&f.app, "/thuc-pham?chat=sat").await;
    assert!(body.contains("<h1>Thực phẩm nhiều sắt</h1>"));
    let at = |s: &str| body.find(s).unwrap_or_else(|| panic!("{s} missing"));
    assert!(at("/thuc-pham/gan-lon\"") < at("/thuc-pham/rau-muong\""));
    // An unknown nutrient falls back to the full list.
    let (st, _, body) = get(&f.app, "/thuc-pham?chat=khong-co").await;
    assert_eq!(st, StatusCode::OK);
    assert!(body.contains("Ngũ cốc"));
}

#[tokio::test]
async fn legal_documents_lead_to_qlaw() {
    let f = fixture("qlaw", false);
    let at = |number: &str| format!("href=\"https://qlaw.qhome.cloud/tim?q={number}\"");

    // In the text of a guide and in its sources; the copy we read stays.
    let (_, _, body) = get(&f.app, "/huong-dan/tiem-chung-mo-rong").await;
    assert!(body.contains(&at("13/2026/TT-BYT")));
    assert!(
        body.contains(&at("%C4%90i%E1%BB%81u%203%2013/2026/TT-BYT")),
        "article"
    );
    assert!(body.contains("Bản đã đọc:") && body.contains("https://thuvienphapluat.vn/"));
    // QLaw does not hold this one: plain text.
    assert!(body.contains("<td>Thông tư 10/2024/TT-BYT</td>"));

    // In an action of a life stage and as its source.
    let (_, _, body) = get(&f.app, "/theo-tuoi/65-tuoi-tro-len").await;
    assert!(body.matches(&at("35/2011/TT-BYT")).count() >= 2);
    assert!(body.contains(&at("114/2025/QH15")));

    // News about a document keeps its own address and names the document too.
    let (_, _, body) = get(&f.app, "/nguon").await;
    assert!(body.contains("https://luatvietnam.vn/tin-van-ban-moi/"));
    assert!(body.contains("Văn bản trên QLaw") && body.contains(&at("36/2024/QH15")));

    // The label of a medicine and the list.
    for uri in ["/thuoc/paracetamol", "/thuoc"] {
        let (_, _, body) = get_inside(&f, uri).await;
        assert!(body.contains(&at("07/2017/TT-BYT")), "{uri}");
    }
}

#[tokio::test]
async fn medicine_page_puts_safety_first() {
    let f = fixture("safety", false);
    let (_, _, body) = get_inside(&f, "/thuoc/paracetamol").await;
    let at = |s: &str| body.find(s).unwrap_or_else(|| panic!("{s} missing"));
    assert!(at("Không dùng hoặc hỏi bác sĩ trước") < at("Dùng khi"));
    assert!(at("Lưu ý an toàn") < at("Thông tư 07/2017"));
}

/// The texts a visitor can read on a page outside elements marked
/// `lang="vi"`: text nodes and the attributes that are shown or read aloud.
fn readable(html: &str) -> Vec<String> {
    const VOID: [&str; 12] = [
        "meta", "link", "input", "br", "hr", "img", "path", "circle", "rect", "polygon",
        "!doctype", "col",
    ];
    let mut out = Vec::new();
    // Open elements and whether they are Vietnamese.
    let mut stack: Vec<(String, bool)> = Vec::new();
    let mut rest = html;
    while let Some(i) = rest.find('<') {
        let vi = stack.last().is_some_and(|e| e.1);
        if !vi && !rest[..i].trim().is_empty() {
            out.push(rest[..i].trim().to_owned());
        }
        let end = i + rest[i..].find('>').unwrap();
        let tag = &rest[i + 1..end];
        rest = &rest[end + 1..];
        if let Some(name) = tag.strip_prefix('/') {
            while let Some((open, _)) = stack.pop() {
                if open == name {
                    break;
                }
            }
            continue;
        }
        let name = tag.split([' ', '/']).next().unwrap().to_lowercase();
        let vi = if tag.contains(" lang=\"") {
            tag.contains(" lang=\"vi\"")
        } else {
            vi
        };
        if !vi {
            for part in tag.split("=\"").skip(1) {
                out.push(part.split('"').next().unwrap().to_owned());
            }
        }
        if !VOID.contains(&name.as_str()) && !tag.ends_with('/') {
            stack.push((name, vi));
        }
    }
    out
}

/// Vietnamese a translated page may hold: numbers of documents, people,
/// newspapers, provinces and two seasonings, named beside their translation.
const NAMES: [&str; 28] = [
    "/QĐ-",
    "Nguyễn Thị Ngọc Hương",
    "Trần Văn Phúc",
    "Thư Viện Pháp Luật",
    "Báo Đại biểu Nhân dân",
    "Báo Nông nghiệp và Môi trường",
    "Báo Tiền Phong",
    "Báo Lào Cai",
    "Dân trí",
    "Bắc Kạn",
    "Lạng Sơn",
    "Quảng Nam",
    "Quảng Ngãi",
    "Đắk Nông",
    "Đắk Lắk",
    "Sóc Trăng",
    "Trà Vinh",
    "Vĩnh Long",
    "Tuyên Quang",
    "Lào Cai",
    "Cao Bằng",
    "Sơn La",
    "Điện Biên",
    "Phú Thọ",
    "Nghệ An",
    "Lai Châu",
    "Diễm Nauy",
    "DiễmNauy",
];

#[tokio::test]
#[ignore = "hidden language"]
async fn translated_pages_hold_no_vietnamese() {
    let f = fixture("i18n", false);
    let mut left = std::collections::BTreeMap::<String, String>::new();
    for base in ["/en", "/ja"] {
        for uri in all_pages() {
            if matches!(
                uri.as_str(),
                "/healthz" | "/robots.txt" | "/sitemap.xml" | "/site.webmanifest" | "/favicon.svg"
            ) {
                continue;
            }
            let uri = format!("{base}{uri}");
            let (status, _, body) = get_inside(&f, &uri).await;
            assert_eq!(status, StatusCode::OK, "{uri}");
            if uri.contains("/api/") {
                assert!(
                    !body.contains("\"/dinh-duong"),
                    "{uri}: links keep the language"
                );
                continue;
            }
            let code = &base[1..];
            assert!(body.contains(&format!("<html lang=\"{code}\"")), "{uri}");
            assert!(body.contains("tr-note"), "{uri}: says it is a translation");
            for link in body.split("href=\"/").skip(1) {
                let ok = ["en/", "ja/", "assets/", "favicon", "giao-dien"]
                    .iter()
                    .any(|p| link.starts_with(p));
                let to = link.split('"').next().unwrap();
                // The switch and the note lead to the Vietnamese page.
                assert!(ok || link.contains("lang=\"vi\""), "{uri}: /{to}");
            }
            for text in readable(&body) {
                let mut rest = text.replace("bột canh", "").replace("hạt nêm", "");
                for name in NAMES {
                    rest = rest.replace(name, "");
                }
                if qhealth_content::is_vietnamese(&rest) {
                    left.insert(text, uri.clone());
                }
            }
        }
    }
    let list: Vec<String> = left.iter().map(|(w, at)| format!("{at}: {w}")).collect();
    assert!(list.is_empty(), "{} texts\n{}", list.len(), list.join("\n"));
}

/// Every text the templates ask for is in `ui.toml`, and every one there is
/// still used in a template or in the code.
#[test]
#[ignore = "hidden language"]
fn interface_texts_match_the_code() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let read = |p: &std::path::Path| std::fs::read_to_string(p).unwrap();
    let mut templates = String::new();
    for dir in ["web/templates", "web/templates/partials"] {
        for e in std::fs::read_dir(root.join(dir)).unwrap() {
            let p = e.unwrap().path();
            if p.is_file() {
                templates.push_str(&read(&p));
            }
        }
    }
    let ui: toml::Table = read(&root.join("content/i18n/ui.toml")).parse().unwrap();
    let known: Vec<&str> = ui["t"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["vi"].as_str().unwrap())
        .collect();
    for call in ["page.t(\"", "page.f(\"", "page.f2(\"", "page.h(\""] {
        for part in templates.split(call).skip(1) {
            let text = part.split('"').next().unwrap();
            assert!(known.contains(&text), "not in ui.toml: {text}");
        }
    }
    let mut code = templates;
    for f in [
        "qhealth/src/pages.rs",
        "qhealth/src/bmi.rs",
        "qhealth/src/recipes.rs",
        "qhealth/src/poster.rs",
        "qhealth/src/vault_web.rs",
        "qhealth/src/gate.rs",
        "qhealth-content/src/model.rs",
        "qhealth-content/src/lib.rs",
        "qhealth-content/src/emergency.rs",
    ] {
        code.push_str(&read(&root.join("crates").join(f)));
    }
    for text in known {
        assert!(
            code.contains(&format!("\"{text}\"")),
            "unused in ui.toml: {text}"
        );
    }
}

#[tokio::test]
#[ignore = "hidden language"]
async fn languages_have_their_own_addresses() {
    let f = fixture("langs", false);
    let (status, headers, _) = get(&f.app, "/en").await;
    assert_eq!(status, StatusCode::PERMANENT_REDIRECT);
    assert_eq!(headers.get(header::LOCATION).unwrap(), "/en/");
    let (_, _, body) = get_inside(&f, "/ja/thuoc/paracetamol").await;
    for want in [
        "hreflang=\"en\" href=\"http://127.0.0.1:8095/en/thuoc/paracetamol\"",
        "rel=\"canonical\" href=\"http://127.0.0.1:8095/ja/thuoc/paracetamol\"",
        "name=\"ve\" value=\"/ja/thuoc/paracetamol\"",
    ] {
        assert!(body.contains(want), "{want}");
    }
    let (_, _, body) = get(&f.app, "/en/dinh-duong/nang-luong").await;
    assert!(body.contains("2,200 kcal") && !body.contains("2.200"));
    assert!(body.contains("data-sex=\"nu\""), "rows keep their sex");
    let (_, _, body) = get(&f.app, "/en/theo-tuoi/50-64-tuoi").await;
    assert!(body.contains("On this page") && body.contains("<li data-sex=\"nu\"><a href=\"#p"));
    let (status, _, body) = get(&f.app, "/en/khong-co").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body.contains("This page was not found"));
}

#[tokio::test]
#[ignore = "hidden language"]
async fn vault_speaks_the_language_of_the_page() {
    let f = fixture("vaultlang", true);
    let post = |pin: &str| {
        Request::post("/ja/don-thuoc/mo-khoa")
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .header("sec-fetch-site", "same-origin")
            .body(Body::from(format!("pin={pin}")))
            .unwrap()
    };
    let (status, _, body) = send_in(&f, post("000000")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(body.contains("PINが違います。あと2回"), "{body}");
    let (status, headers, _) = send_in(&f, post(PIN)).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(headers.get(header::LOCATION).unwrap(), "/ja/don-thuoc");
}

#[tokio::test]
async fn the_footer_shows_the_version_of_the_build() {
    let f = fixture("version", false);
    for (uri, label) in [
        ("/", "Phiên bản"),
        ("/don-thuoc", "Phiên bản"),
        ("/khong-co-trang-nay", "Phiên bản"),
        ("/en/", "Version"),
        ("/ja/", "バージョン"),
    ] {
        if !Lang::SHOWN.contains(&Lang::of_path(uri)) {
            continue;
        }
        let (_, _, body) = get(&f.app, uri).await;
        let want = format!("{label} {}</span>", env!("CARGO_PKG_VERSION"));
        assert!(body.contains(&want), "{uri} lacks {want}");
    }
}

/// Hidden languages: their addresses lead to the Vietnamese page, never to
/// another site, and no page offers them.
#[tokio::test]
async fn hidden_languages_lead_to_vietnamese() {
    let f = fixture("hidden", false);
    for lang in Lang::ALL.into_iter().filter(|l| !Lang::SHOWN.contains(l)) {
        let base = lang.base();
        for (rest, to) in [
            ("", "/"),
            ("/", "/"),
            ("/thuoc/paracetamol", "/thuoc/paracetamol"),
            ("/tim-kiem?q=s%E1%BA%AFt", "/tim-kiem?q=s%E1%BA%AFt"),
            ("?q=1", "/"),
            ("//evil.example/a", "/"),
        ] {
            let uri = format!("{base}{rest}");
            let (status, h, _) = get(&f.app, &uri).await;
            assert_eq!(status, StatusCode::TEMPORARY_REDIRECT, "{uri}");
            assert_eq!(h[header::LOCATION], to, "{uri}");
        }
        let mut req = post_pin(PIN, None);
        *req.uri_mut() = format!("{base}/don-thuoc/mo-khoa").parse().unwrap();
        let (status, h, _) = send(&f.app, req).await;
        assert_eq!(status, StatusCode::TEMPORARY_REDIRECT);
        assert_eq!(h[header::LOCATION], "/don-thuoc/mo-khoa");
        assert!(h.get(header::SET_COOKIE).is_none());
        for uri in all_pages() {
            let (_, _, body) = get_inside(&f, &uri).await;
            assert!(!body.contains(&format!("\"{base}/")), "{uri}");
            assert!(!body.contains(&format!("8095{base}/")), "{uri}");
        }
    }
}

fn locked(lib: &qhealth_content::Library) -> impl Iterator<Item = &qhealth_content::Medicine> {
    lib.medicines
        .iter()
        .filter(|m| !crate::gate::OPEN_MEDICINES.contains(&m.slug.as_str()))
}

/// The pages that guides send readers to are open to everybody.
#[tokio::test]
async fn four_medicines_are_open() {
    let f = fixture("open", false);
    for base in Lang::SHOWN.iter().map(|l| l.base()) {
        for slug in crate::gate::OPEN_MEDICINES {
            let uri = format!("{base}/thuoc/{slug}");
            let (status, h, body) = get(&f.app, &uri).await;
            assert_eq!(status, StatusCode::OK, "{uri}");
            assert!(!body.contains("class=\"vault-card\""), "{uri}");
            assert!(h.get("x-robots-tag").is_none(), "{uri}");
        }
    }
    let (_, _, body) = get(&f.app, "/tim-kiem?q=paracetamol").await;
    assert!(body.contains("/thuoc/paracetamol\""));
    let (_, _, body) = get(&f.app, "/thuoc").await;
    assert!(body.contains("/thuoc/oresol\"") && body.contains("class=\"vault-card\""));
}

/// No way to another medicine without its switch: pages, search, suggestions,
/// in every language. The switch of the vault is not enough.
#[tokio::test]
async fn medicines_need_the_switch() {
    let f = fixture("gate", false);
    let state = crate::state(Config::local()).unwrap();
    for lib in &state.libs {
        let base = lib.lang.base();
        let mut uris = vec![format!("{base}/thuoc"), format!("{base}/thuoc/khong-co")];
        uris.extend(locked(lib).map(|m| format!("{base}/thuoc/{}", m.slug)));
        for uri in uris {
            for (who, want) in [
                (None, StatusCode::OK),
                (Some("binh health-don"), StatusCode::FORBIDDEN),
                (Some("down"), StatusCode::SERVICE_UNAVAILABLE),
            ] {
                let req = Request::get(&uri).body(Body::empty()).unwrap();
                let req = match who {
                    Some(who) => as_person(req, who),
                    None => req,
                };
                let (status, h, body) = send(&f.app, req).await;
                assert_eq!(status, want, "{uri}");
                assert_eq!(h[header::CACHE_CONTROL], crate::gate::CACHE, "{uri}");
                assert_eq!(h["x-robots-tag"], "noindex, nofollow", "{uri}");
                for m in locked(lib) {
                    assert!(!body.contains(&m.summary), "{uri} shows {}", m.slug);
                }
            }
        }
        for m in locked(lib) {
            for ask in [&m.name_en, &m.slug] {
                let q = ask.replace([' ', '-'], "+");
                for uri in [
                    format!("{base}/tim-kiem?q={q}"),
                    format!("{base}/api/goi-y?q={q}"),
                ] {
                    let Ok(uri) = uri.parse::<axum::http::Uri>() else {
                        continue;
                    };
                    for who in ["", "binh health-don", "down"] {
                        let mut req = Request::get(&uri).body(Body::empty()).unwrap();
                        if !who.is_empty() {
                            req = as_person(req, who);
                        }
                        let (_, _, body) = send(&f.app, req).await;
                        for m in locked(lib) {
                            let link = format!("/thuoc/{}\"", m.slug);
                            assert!(!body.contains(&link), "{uri} leads to {}", m.slug);
                        }
                        assert!(!body.contains(&m.summary), "{uri}");
                    }
                }
            }
        }
    }
    let (_, h, body) = get(&f.app, "/tim-kiem?q=omeprazol").await;
    assert!(body.contains("Có kết quả trong mục thuốc"));
    assert!(body.contains("/thuoc?ve=/tim-kiem%3Fq%3Domeprazol"));
    assert_eq!(h[header::CACHE_CONTROL], crate::gate::CACHE);
    let (_, _, body) = get(&f.app, "/api/goi-y?q=omeprazol").await;
    assert!(body.contains("mở mục thuốc để xem"), "{body}");
    let (_, _, body) = get_inside(&f, "/tim-kiem?q=omeprazol").await;
    assert!(body.contains("/thuoc/omeprazol\""));
    let (_, _, body) = get_inside(&f, "/thuoc").await;
    assert!(body.contains("/thuoc/omeprazol\""));
}

/// Once inside, a visitor gets back to the search, never to another site.
#[tokio::test]
async fn the_medicines_lead_back() {
    let f = fixture("back", false);
    let (status, h, _) = get_inside(&f, "/thuoc?ve=/tim-kiem%3Fq%3Dvitamin%2520c").await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(h[header::LOCATION], "/tim-kiem?q=vitamin%20c");
    for back in ["https://evil.example", "//evil.example", "/%5Cevil.example"] {
        let (status, h, _) = get_inside(&f, &format!("/thuoc?ve={back}")).await;
        assert_eq!(status, StatusCode::OK, "{back}");
        assert!(h.get(header::LOCATION).is_none());
    }
}

/// Without sign-in on the server both parts are closed; with it, a guest is
/// asked to sign in even when guests see no other button for it.
#[tokio::test]
async fn a_closed_door_says_what_to_do() {
    let f = fixture("noqid", true);
    for uri in ["/thuoc/omeprazol", "/don-thuoc"] {
        let (_, _, body) = get(&f.app, uri).await;
        assert!(body.contains("Mục này đang khóa.") && !body.contains("/auth/login"));
    }
    let (app, dir) = with_account("door", "0");
    for (uri, next) in [
        ("/thuoc", "%2Fthuoc"),
        ("/thuoc/omeprazol", "%2Fthuoc%2Fomeprazol"),
        ("/thuoc?ve=/tim-kiem%3Fq%3Da", "%2Ftim-kiem%3Fq%3Da"),
        ("/thuoc?ve=//evil.example", "%2Fthuoc"),
        ("/don-thuoc", "%2Fdon-thuoc"),
    ] {
        let (status, _, body) = get(&app, uri).await;
        assert_eq!(status, StatusCode::OK, "{uri}");
        assert!(
            body.contains(&format!("class=\"btn\" href=\"/auth/login?next={next}\"")),
            "{uri}"
        );
    }
    let req = Request::get("/don-thuoc").body(Body::empty()).unwrap();
    let (_, _, body) = send(&app, as_person(req, "binh health-thuoc")).await;
    assert!(body.contains("binh@example.com") && body.contains("/auth/logout"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn https_sites_ask_for_https_only() {
    let mut cfg = Config::local();
    let app = crate::app::router(crate::state(cfg.clone()).unwrap());
    let (_, h, _) = get(&app, "/").await;
    assert!(h.get("strict-transport-security").is_none());
    cfg.public_origin = "https://health.qhome.cloud".into();
    cfg.secure_cookies = true;
    let app = crate::app::router(crate::state(cfg).unwrap());
    let (_, h, _) = get(&app, "/thuoc").await;
    assert_eq!(h["strict-transport-security"], "max-age=31536000");
}

/// The vault asks who is there first; the PIN form and the PIN itself are out
/// of reach until then, in every language.
#[tokio::test]
async fn the_vault_has_a_door_before_the_pin() {
    let f = fixture("door", true);
    for base in Lang::SHOWN.iter().map(|l| l.base()) {
        let (status, h, body) = get(&f.app, &format!("{base}/don-thuoc")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(h[header::CACHE_CONTROL], crate::gate::CACHE);
        assert_eq!(h["x-robots-tag"], "noindex, nofollow");
        assert!(!body.contains("name=\"pin\""));
    }
    // Not even the right PIN, and no guess is counted for the family.
    for pin in [PIN, "000000"] {
        for (who, want) in [
            ("", StatusCode::UNAUTHORIZED),
            ("binh health-thuoc", StatusCode::FORBIDDEN),
            ("down", StatusCode::SERVICE_UNAVAILABLE),
        ] {
            let mut req = post_pin(pin, None);
            if !who.is_empty() {
                req = as_person(req, who);
            }
            let (status, h, body) = send(&f.app, req).await;
            assert_eq!(status, want);
            assert!(h.get(header::SET_COOKIE).is_none() && !body.contains("Thành viên A"));
        }
    }
    assert!(!f.dir.join("guard.json").exists());
    let (_, _, body) = get_inside(&f, "/don-thuoc").await;
    assert!(body.contains("name=\"pin\""));
}

/// The cookie of an open vault is worth nothing without the switch, and
/// nothing for another account.
#[tokio::test]
async fn an_open_vault_belongs_to_one_account() {
    let f = fixture("owner", true);
    let (_, h, _) = send_in(&f, post_pin(PIN, None)).await;
    let set = h[header::SET_COOKIE].to_str().unwrap().to_owned();
    let cookie = set.split(';').next().unwrap();
    let show = |who: &str| {
        let req = Request::get("/don-thuoc")
            .header(header::COOKIE, cookie)
            .body(Body::empty())
            .unwrap();
        as_person(req, who)
    };
    for who in ["an", "an health-thuoc", "down", "binh health-don"] {
        let (_, _, body) = send(&f.app, show(who)).await;
        assert!(!body.contains("Thành viên A"), "{who}");
    }
    let (_, _, body) = send(&f.app, show("an health-don")).await;
    assert!(body.contains("Thành viên A"));
}

/// The open vault tells the script when to hide it; without script it reloads.
#[tokio::test]
async fn the_open_vault_knows_when_it_ends() {
    let f = fixture("idle", true);
    let (_, h, _) = send_in(&f, post_pin(PIN, None)).await;
    let set = h[header::SET_COOKIE].to_str().unwrap().to_owned();
    let req = Request::get("/don-thuoc")
        .header(header::COOKIE, set.split(';').next().unwrap())
        .body(Body::empty())
        .unwrap();
    let (_, _, body) = send_in(&f, req).await;
    assert!(body.contains("data-idle=\"600\" data-max=\"1"), "{body}");
    assert!(body.contains("<noscript><meta http-equiv=\"refresh\" content=\"605\"></noscript>"));
}

#[tokio::test]
async fn emergencies_come_first() {
    let f = fixture("urgent", false);
    for (uri, anchor) in [
        (
            "/tim-kiem?q=d%E1%BA%A5u+hi%E1%BB%87u+%C4%91%E1%BB%99t+qu%E1%BB%B5",
            "dot-quy",
        ),
        ("/en/tim-kiem?q=choking+baby", "hoc"),
        ("/en/tim-kiem?q=heart+attack", "dau-nguc"),
        ("/ja/tim-kiem?q=%E3%82%84%E3%81%91%E3%81%A9", "bong"),
    ] {
        if !Lang::SHOWN.contains(&Lang::of_path(uri)) {
            continue;
        }
        let (_, _, body) = get(&f.app, uri).await;
        let call = body.find("href=\"tel:115\"").expect("a way to call");
        assert!(call < body.find("class=\"results\"").unwrap_or(usize::MAX));
        assert!(
            body.contains(&format!("/huong-dan/khan-cap#{anchor}\"")),
            "{uri}"
        );
    }
    let (_, _, body) = get(&f.app, "/api/goi-y?q=so+cuu+bong").await;
    assert!(body.starts_with("[{\"kind\":\"Khẩn cấp\""), "{body}");
    let (_, _, body) = get(&f.app, "/tim-kiem?q=vitamin").await;
    assert!(!body.contains("tel:115"));
    // Every topic has its part on the page, in every language.
    for base in Lang::SHOWN.iter().map(|l| l.base()) {
        let (_, _, body) = get(&f.app, &format!("{base}/huong-dan/khan-cap")).await;
        for t in &qhealth_content::emergency::TOPICS {
            assert!(
                body.contains(&format!("<h2 id=\"{}\">", t.anchor)),
                "{base} {}",
                t.anchor
            );
        }
    }
}

#[tokio::test]
async fn pages_have_a_rail_with_their_parts_and_neighbours() {
    let f = fixture("rail", false);
    let (_, _, body) = get(&f.app, "/dinh-duong/sat").await;
    assert!(body.contains("class=\"toc\"") && !body.contains("<!--toc-->"));
    assert!(body.contains("href=\"/dinh-duong/sat\" aria-current=\"page\""));
    assert!(body.contains("href=\"/dinh-duong/canxi\""));
    // Every link of the list of parts leads somewhere on the page.
    let toc = body.split("class=\"toc\"").nth(1).unwrap();
    for link in toc
        .split("</nav>")
        .next()
        .unwrap()
        .split("href=\"#")
        .skip(1)
    {
        let id = link.split('"').next().unwrap();
        assert_eq!(body.matches(&format!(" id=\"{id}\"")).count(), 1, "{id}");
    }
    let (_, _, body) = get(&f.app, "/theo-tuoi/50-64-tuoi").await;
    assert!(body.contains("Trong trang này") && body.contains("<li data-sex=\"nu\"><a href=\"#p"));
}

/// The rail of an open medicine must not name the ones behind the door.
#[tokio::test]
async fn the_rail_keeps_locked_medicines_out() {
    let f = fixture("rail-lock", false);
    let lib = qhealth_content::Library::load().unwrap();
    for (_, _, body) in [
        get(&f.app, "/thuoc/ibuprofen").await,
        get_inside(&f, "/thuoc/ibuprofen").await,
    ] {
        assert!(body.contains("href=\"/thuoc/paracetamol\""));
        for m in locked(&lib) {
            assert!(
                !body.contains(&format!("/thuoc/{}\"", m.slug)),
                "{}",
                m.slug
            );
        }
    }
}

/// The site with sign-in set up, and a sign-in service that never answers.
/// Signing in for real is tried with a stand-in outside this repository
/// (docs/brief/06-ACCOUNT.md).
fn with_account(name: &str, guests: &str) -> (Router, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("qhealth-with-{name}-{}", std::process::id()));
    let mut cfg = Config::local();
    cfg.public_origin = "https://health.example".into();
    cfg.secure_cookies = true;
    cfg.account = crate::account::Settings::from_lookup(&cfg.public_origin, |k| {
        Some(match k {
            "QID_ISSUER" => "http://localhost:1/".into(),
            "QID_CLIENT_ID" | "QID_CLIENT_SECRET" => "x".into(),
            "QID_REDIRECT_URL" => "https://health.example/auth/callback".into(),
            "QHEALTH_ACCOUNT_DIR" => dir.to_str()?.to_owned(),
            "QHEALTH_GUEST_LOGIN" => guests.to_owned(),
            _ => return None,
        })
    })
    .unwrap();
    (crate::app::router(crate::state(cfg).unwrap()), dir)
}

#[tokio::test]
async fn without_sign_in_the_site_has_no_trace_of_it() {
    let f = fixture("noaccount", false);
    for uri in ["/", "/nau-an", "/nau-an/bo-luc-lac", "/mon-an", "/muc"] {
        let (_, _, body) = get(&f.app, uri).await;
        for trace in ["data-heart=", "/auth/", "mon-cua-toi", "data-guests"] {
            assert!(!body.contains(trace), "{uri}: {trace}");
        }
    }
    for uri in [
        "/mon-cua-toi",
        "/api/mon-yeu-thich",
        "/api/me",
        "/auth/login",
    ] {
        assert_eq!(get(&f.app, uri).await.0, StatusCode::NOT_FOUND, "{uri}");
    }
}

#[tokio::test]
async fn guests_read_everything_and_keep_nothing() {
    let (app, dir) = with_account("guests", "0");
    let heart = r#"data-heart="nau-an/bo-luc-lac""#;
    let (status, h, body) = get(&app, "/nau-an/bo-luc-lac").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains(heart) && !body.contains("data-guests"));
    // A shared cache may keep the page, so a cookie must not change it.
    assert_eq!(h[header::CACHE_CONTROL], crate::pages::PAGE_CACHE);
    let req = Request::get("/nau-an/bo-luc-lac")
        .header(header::COOKIE, "__Host-qid_session=x; qid_sso=1")
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(&app, req).await.2, body);
    // Health topics have no heart.
    for uri in [
        "/thuoc/paracetamol",
        "/benh",
        "/thuc-pham-chuc-nang",
        "/huong-dan/khan-cap",
    ] {
        let (status, _, body) = get(&app, uri).await;
        assert_eq!(status, StatusCode::OK, "{uri}");
        assert!(!body.contains("data-heart="), "{uri}");
    }
    let (status, h, body) = get(&app, "/mon-cua-toi").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("/auth/login?next=/mon-cua-toi"));
    assert_eq!(h[header::CACHE_CONTROL], crate::gate::CACHE);
    let key = "/api/mon-yeu-thich/nau-an/bo-luc-lac";
    for (method, uri, origin, want) in [
        ("GET", "/api/mon-yeu-thich", "", StatusCode::UNAUTHORIZED),
        ("GET", "/mon-cua-toi/tai-ve", "", StatusCode::UNAUTHORIZED),
        (
            "PUT",
            key,
            "https://health.example",
            StatusCode::UNAUTHORIZED,
        ),
        ("PUT", key, "https://law.example", StatusCode::FORBIDDEN),
        ("DELETE", key, "", StatusCode::FORBIDDEN),
        (
            "POST",
            "/mon-cua-toi/xoa-het",
            "null",
            StatusCode::FORBIDDEN,
        ),
    ] {
        let mut req = Request::builder().method(method).uri(uri);
        if !origin.is_empty() {
            req = req.header(header::ORIGIN, origin);
        }
        let (status, h, _) = send(&app, req.body(Body::empty()).unwrap()).await;
        assert_eq!(status, want, "{method} {uri} {origin}");
        assert_eq!(h[header::CACHE_CONTROL], "no-store", "{uri}");
    }
    let (_, _, body) = get(&with_account("guests-on", "1").0, "/nau-an").await;
    assert!(body.contains(" data-guests>"));
    assert_eq!(std::fs::read_dir(dir.join("saved")).unwrap().count(), 0);
    for d in ["guests", "guests-on"] {
        let d = std::env::temp_dir().join(format!("qhealth-with-{d}-{}", std::process::id()));
        std::fs::remove_dir_all(d).unwrap();
    }
}

/// Safari before 16.4 cannot read lookbehind in a regular expression and drops
/// the whole script with it.
#[test]
fn the_script_has_no_lookbehind() {
    let script = include_str!("../../../web/js/app.js");
    assert!(!script.contains("(?<!") && !script.contains("(?<="));
}
