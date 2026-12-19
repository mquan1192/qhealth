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
  qhealth-vault/     envelope crypto, vault data model, PIN guard
web/
  templates/         Askama templates
  css/app.css        one stylesheet, light + dark tokens
  js/app.js          instant search, theme toggle, click-to-load video
  static/            favicon.svg, robots.txt (fixed names)
content/             sources, nutrients, foods, life stages, medicines, supplements, videos, guides
config/example/      qhealth.toml, vault-sample.toml (fake data)
```

## Routes (Vietnamese slugs)

`/` · `/dinh-duong[/<slug>]` · `/thuc-pham[/<slug>]` · `/theo-tuoi[/<slug>]` · `/thuoc[/<slug>]` · `/thuc-pham-chuc-nang[/<slug>]` · `/bac-si` · `/bo-y-te` · `/huong-dan/<slug>` · `/nguon` · `/tim-kiem?q=` · `/api/search.json` · `/don-thuoc` (GET), `/don-thuoc/mo-khoa` and `/don-thuoc/khoa` (POST) · `/giao-dien?chon=` · `/healthz` · `/assets/<hashed>` · `/favicon.svg`, `/robots.txt`.

## Search

Folding removes Vietnamese diacritics (`sắt` = `sat`, `đậu` = `dau`) on both sides. The server searches titles, aliases and summaries (`/tim-kiem`, works without JS); the page script loads `/api/search.json` on first focus and suggests as you type. Every query word must match; title matches rank first.

## Security

- CSP: `default-src 'self'`, `script-src 'self'`, `style-src 'self'`, `img-src 'self' data:`, `frame-src https://www.youtube-nocookie.com`, `frame-ancestors 'none'`, `form-action 'self'`, `base-uri 'none'`, `object-src 'none'`. Plus `nosniff`, `Referrer-Policy`, `X-Frame-Options: DENY`, `COOP`, `Permissions-Policy`.
- Markdown raw HTML is escaped; templates escape by default; the only `|safe` is rendered guide Markdown.
- Theme cookie `qh_theme` (no tracking). Vault: see [04-VAULT](04-VAULT.md).
- Videos: no request to YouTube until the visitor clicks; then the `youtube-nocookie.com` player.

## Assets and caching

CSS/JS/images are embedded with content-hashed names (`app.<16 hex>.css`, `immutable`, one year); fixed names one day; pages `max-age=300`; search and vault pages `no-cache` / `no-store`. Responses are compressed (br, gzip) by `tower-http`.

## Crates (all MIT or Apache-2.0; `deny.toml` enforces licences)

axum, tokio, tower, tower-http (compression), askama, serde, toml, serde_json, pulldown-cmark, sha2; vault: argon2, chacha20poly1305, hkdf, getrandom (RustCrypto).

## Release and deploy

Like qdash: GitHub Actions builds a static musl binary on a tag (to add in phase P2). Deployment is the owner's home operator's job, outside this repository.
