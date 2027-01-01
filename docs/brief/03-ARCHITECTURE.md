# 03. Architecture

## Shape

- **One Rust binary** `qhealth` (Axum 0.8 + Tokio, HTTP/1.1), the same stack as qdash so knowledge and later shared crates carry over.
- **Server-rendered HTML** with Askama templates (`web/templates/`). The first response holds the whole page.
- **Front end: plain CSS and one ES module, no framework, no bundler.** Reason: the site is content (reading, tables, search), not an app; SSR gives the fastest first paint on phones, best SEO, the smallest attack surface and nothing to keep up to date in a JS toolchain. Alternatives considered: Leptos/Dioxus (Rust → WASM; heavier first load, hydration cost, no gain for static content), Astro/Next (adds a Node toolchain beside Rust). PROPOSED to revisit only if an interactive tool (e.g. a meal planner) needs it; then an island in plain JS or a small WASM module.
- **Content compiled into the binary** from `content/` (TOML + Markdown) by `crates/qhealth-content/build.rs`; validated in `cargo test`, `qhealth check` and at start-up.

```text
crates/
  qhealth/           binary: config, router, pages, vault pages, CLI
  qhealth-content/   content model, embedded files, validation, search, Markdown
  (vendor/qid-client  sign-in with the QHome account, copied; see 06-ACCOUNT)
  qhealth-vault/     envelope crypto, vault data model
web/
  templates/         Askama templates
  css/app.css        one stylesheet, light + dark tokens
  js/app.js          instant search, theme switch, click-to-load video
  js/menu.js, js/qhome-ui.js  header menus and the shared choice, copied unchanged from qhome-network `contracts/header/`
  static/            icons, robots.txt (fixed names; pages link them with ?v=<hash>)
content/             sources, nutrients, foods, life stages, medicines, supplements, videos, guides
config/example/      qhealth.toml, vault-sample.toml (fake data)
```

## Routes (Vietnamese slugs)

Only Vietnamese is shown (`Lang::SHOWN`, since 2026-12-25): `/en/…` and `/ja/…` redirect (307) to the Vietnamese page, and translations are not read. With those languages shown, every page is also at `/en/…` and `/ja/…` with the same slug. The address alone decides the language: no cookie, no redirect by browser language. At start-up `Library::load_all` builds one library with its own search index per language; a missing or stale translation stops the build in tests and in `qhealth check`.

`/` · `/dinh-duong[/<slug>]` · `/thuc-pham[/<slug>]` (`?chat=<nutrient>` ranks) · `/theo-tuoi[/<slug>]` · `/muc` (every section, for the tab bar of phones) · `/thuoc[/<slug>]` (by permission, except four pages) · `/thuc-pham-chuc-nang[/<slug>]` · `/bac-si` · `/bo-y-te` · `/huong-dan/<slug>` · `/nguon` · `/tim-kiem?q=` · `/api/goi-y?q=` · `/don-thuoc` (GET), `/don-thuoc/mo-khoa` and `/don-thuoc/khoa` (POST) · `/mon-cua-toi`, `/mon-cua-toi/tai-ve`, `/mon-cua-toi/xoa-het` (POST) and, with sign-in set up, `/auth/…`, `/api/me`, `/api/mon-yeu-thich[/<kind>/<slug>]` · `/giao-dien?chon=` · `/healthz` · `/assets/<hashed>` · `/favicon.svg`, `/robots.txt`.

## Search

One ranking, on the server (`crates/qhealth-content/src/search.rs`): whole words and word pairs, weighted by field (title, other names, summary, body) and rarity; filler words skipped, everyday phrases mapped ("cao huyết áp" → "tăng huyết áp"), an age in the question picks the life stage. Diacritics count when typed and are optional otherwise. A page must carry over half of the question's weight, so an uncovered topic gives no result. Medicines marked `not_for_children` are not offered for a question about a child; medicine warnings are not indexed. `/tim-kiem` works without JS; the page script asks `/api/goi-y?q=` while typing. Questions with their expected pages: `crates/qhealth-content/tests/search_questions.rs`; add to it when a search disappoints. Emergencies do not wait for the ranking: `emergency.rs` knows the words for stroke, choking, burns and eight more in three languages, and puts "call 115" and the right part of `/huong-dan/khan-cap` above the results and suggestions. Semantic (AI) search was weighed on 2026-12-22 and left out: about 180 short pages, and word search meets the target. Look again if real questions fall under 80 % in the first three results.

## Security

- CSP: `default-src 'self'`, `script-src 'self'`, `style-src 'self'`, `img-src 'self' data:`, `frame-src 'self' https://id.qhome.cloud https://www.youtube-nocookie.com` (the first two for the hidden frame of the sign-in, 06-ACCOUNT), `frame-ancestors 'none'`, `form-action 'self'`, `base-uri 'none'`, `object-src 'none'`. Plus `nosniff`, `Referrer-Policy`, `X-Frame-Options: DENY`, `COOP`, `Permissions-Policy`.
- Markdown raw HTML is escaped; templates escape by default; the only `|safe` is rendered guide Markdown.
- Theme by sunrise and sunset in Ho Chi Minh City (`sun.rs`, no location asked); the switch has three places, auto, light and dark; the choice and the large text are in the cookie `qhome_ui`, shared by all QHome sites (two characters, `Domain=qhome.cloud`, no tracking), written by `qhome-ui.js` and, without JavaScript, by `/giao-dien` and `/co-chu`. The HTML follows it, so pages are `private, max-age=300` with `Vary: Cookie`. Nothing writes the two cookies of 0.1.16 and older; they count until the first press. Vault: see [04-VAULT](04-VAULT.md).
- Medicine pages (`gate.rs`): only for signed-in people with the switch `app:health-thuoc` ([06-ACCOUNT](06-ACCOUNT.md)); a light lock, because the texts are in this public repository. Search and suggestions hide medicines and say that there are some. Paracetamol, ibuprofen, aspirin and oresol are open (`OPEN_MEDICINES`): the pages on dengue, flu, measles and first aid send readers there.
- Vault (`gate.rs`, then `vault_web.rs`): the same kind of door with the switch `app:health-don`; behind it the prescriptions, decrypted for each view; see 04-VAULT.
- HSTS when `public_origin` is `https://`.
- Videos: no request to YouTube until the visitor clicks; then the `youtube-nocookie.com` player.

## Assets and caching

CSS/JS/images are embedded with content-hashed names (`app.<16 hex>.css`, `immutable`, one year); fixed names one day; pages `max-age=300`; search, medicine, vault and account pages `private, no-store`. Responses are compressed (br, gzip) by `tower-http`.

## Crates (all MIT or Apache-2.0; `deny.toml` enforces licences)

axum, tokio, tower, tower-http (compression), askama, serde, toml, serde_json, pulldown-cmark, sha2; vault: chacha20poly1305, hkdf, getrandom (RustCrypto); sign-in: openidconnect, reqwest with rustls and ring (through qid-client).

## Release and deploy

Like qdash: GitHub Actions builds a static musl binary on a tag (to add in phase P2). Deployment is the owner's home operator's job, outside this repository.
