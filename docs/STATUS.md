# qhealth status
Updated: 2026-12-23 by Opus 5.6
Phase: v0.1.4 runs at the owner's home since 2026-12-24. Next: 0.1.5 (theme switch with three places); 0.1.3 was never tagged.

## Owner decisions
- 2026-12-20 (answered): host `health.qhome.cloud` (changed by the owner on 2026-12-22 to `qhealth.qhome.cloud`; site id, user, paths and port stay); Cloudflare Access in front of `/don-thuoc` (operator side; owner wrote "/suc-khoe", read as the vault); keep Dr Trần Văn Phúc's channel labelled "ý kiến cá nhân"; Vietnamese only.
- 2026-12-20: Liquid Glass UI proposal approved and applied in PR #1.
- 2026-12-22: stay on Rust; do review rounds 1 (search) and 2 (phone UI, old content) before tagging v0.1.0.
- 2026-12-22: approved the content plan from the search-demand survey: dishes with calories, then diet by condition, dengue and hand-foot-mouth, HPV; later flu and measles, weight loss, everyday questions, myth checks.
- 2026-12-22: the site is public; the medicine section asks for a password for now (light lock, the owner enters it on the server); `/don-thuoc` stays behind Cloudflare Access; tag v0.1.1 and deploy through QHome-Network.
- 2026-12-23: approved round 1 of the audit of v0.1.1 (T-026) before the first installation; `/don-thuoc` asks for a password first, the same way as QStock.
- 2026-12-24: merge the theme and layout PRs (#12, #13) and queue the result for installation.

## Tasks
| ID | Task | Tier | Model used | Files | State |
|---|---|---|---|---|---|
| T-001 | RQ-01 nutrition, MOH guidance, prevention timeline | T1 | Fable 5.2 high | docs/research/RQ-01-nutrition-moh.md | done |
| T-002 | RQ-02 medicines, supplements, VN law | T1 | Fable 5.2 high | docs/research/RQ-02-medicines-law.md | done |
| T-003 | RQ-03 doctor YouTube channels | T3 | Sonnet 5.5 high (catalogue work; YouTube blocked, so titles only) | docs/research/RQ-03-doctor-channels.md | done |
| T-004 | Workspace, vault crate, content crate, server, templates, CSS/JS, tests | T2 | Opus 5.5 high | crates/, web/, config/ | done |
| T-005 | Nutrients (38) with RNI 2016 | T2 | Opus 5.5 high | content/nutrients/, content/sources/nutrients.toml | done (38; values to check against the printed RNI 2016 book) |
| T-006 | Foods (~60) from USDA FDC / Viện Dinh dưỡng | T2 | Opus 5.5 high | content/foods/, content/sources/foods.toml | done (60; USDA SR28 copy, not yet compared with FoodData Central) |
| T-007 | Life stages + MOH guides + intro | T2 | Opus 5.5 high | content/life-stages.toml, content/guides/, content/sources/stages.toml | done (10 stages, 102 actions, 9 guides) |
| T-008 | Medicines + supplements | T2 | Opus 5.5 high | content/medicines/, content/supplements/, content/sources/medicines.toml | done (25 medicines, 20 supplements) |
| T-009 | Channel allow-list and videos | T2 | Opus 5.5 | content/videos.toml, content/sources/videos.toml | done (10 titles, uploader not yet checked) |
| T-010 | Content fact-check review (fresh context) | T1 | Fable 5.2 high | docs/reviews/P0-content.md | done: PASS WITH FIXES (0 blocker, 2 major, 6 minor, 6 nit), all fixed |
| T-012 | UI audit: crawl of every page at 390/1440 light/dark, ui_lint, contrast | T2 | Opus 5.5 high | web/css/app.css | done |
| T-013 | BMI calculator `/bmi` (server + live script, QĐ 2892/QĐ-BYT scale, waist rule) | T2 | Opus 5.5 high | crates/qhealth/src/bmi.rs, web/templates/bmi.html, content/sources/tools.toml | done |
| T-014 | UI/UX proposal with Liquid Glass (q-design:web + q-design:liquid-glass, path A: CSS only) | T2 | Opus 5.5 high | design canvas (not in repo); applied in PR #1 | done 2026-12-20: owner approved mockup; glass header + mobile tab bar + age-peek home. VERIFIED fmt, clippy, 44 tests, check, 174-page crawl at 390/1440 light/dark, contrast gate 34/34. UNKNOWN: Safari/Firefox, real devices |
| T-015 | Men/women marks and filter (♀/♂) on life stages, home peek and intake tables; gentler words ("tuyến vú", "tiểu đường", owner chose 2026-12-20; source titles kept verbatim, search maps "đái tháo đường" to "tiểu đường") | T2 | Opus 5.5 high | PR #1 | done 2026-12-20. VERIFIED fmt, clippy, 46 tests, check, 174-page crawl at 390/1440 light/dark, filter test in Playwright; symbol contrast ≥ 6.8:1 |
| T-016 | QHome site contract (qhome-network contracts/site.md): pepper from `QHEALTH_VAULT_PEPPER` (EnvironmentFile /etc/qhome/health.env), paths /opt/health + /var/lib/health, hardened unit deploy/qhealth.service, deploy/README.md, release workflow (static musl, SHA256SUMS, Sigstore attestation, no secrets) | T2 | Opus 5.5 high | PR #1; then sites/health.yaml in qhome-network | VERIFIED 2026-12-20: 47 tests, musl build static (no NEEDED/INTERP), unlock with env pepper, systemd-analyze verify clean and exposure 1.5, RSS 7 MB idle / 29 MB after all pages / 92 MB peak during unlock. Release v0.1.0 waits for the merge of PR #1 |
| T-011 | Security + code review of vault and server (fresh context) | T1 | Fable 5.2 high | docs/reviews/P0-security.md | done: PASS WITH FIXES, all majors fixed |
| T-017 | Search in everyday words (one server ranking, suggestions in every search box, empty-result page); foods ranked by nutrient; phone tables; medicine page safety first; sources grouped; Circular 32/2026 noted (news source, signed text not read) | T2 | Opus 5.6 | search.rs, search_questions.rs, web/ | done (PR #2) |
| T-018 | English and Japanese: interface, all content, search (translated by Claude, not reviewed by a medical translator) | T2 | Opus 5.6 | content/i18n/, i18n.rs, words.rs, web/ | done (PR #2) |
| T-019 | 30 Vietnamese dishes with estimated energy, protein and salt, computed from ingredients (21 foods added from SR28); page `/mon-an` | T2 | Opus 5.6 | content/dishes/, content/foods/, pages.rs | done (PR #4) |
| T-020 | Condition pages at `/benh`: diabetes, hypertension, blood lipids, fatty liver, gout, dengue, hand-foot-mouth, HPV; fact-check in a fresh context | T2 | Opus 5.6 | content/guides/, content/sources/conditions.toml, docs/reviews/P1-conditions.md | done (PR #4) |
| T-021 | Flu, measles and safe weight loss at `/benh`; everyday questions and health claims (section `hoi-dap`); fact-check in a fresh context | T2 | Opus 5.6 | content/guides/, content/sources/conditions.toml, docs/reviews/P2-questions.md | done (PR #6) |
| T-022 | Version of the build in the footer of every page (from the workspace `Cargo.toml`), in three languages; version 0.1.1 | T3 | Opus 5.6 | pages.rs, base.html, ui.toml | VERIFIED: fmt, clippy, 76 tests, check, footer in a browser at 390 and 1440 px, light and dark |
| T-023 | Favicon from the new QHealth logo (gold magnifier Q, green cross, deep blue tile), with the script that draws the whole set | T3 | Opus 5.6 | tools/logo/, web/static/favicon.svg | done (PR #8); VERIFIED: clippy, tests, check, favicon served by the running site and viewed at 16 and 32 px |
| T-024 | Password in front of the medicine pages, search results and suggestions, in three languages; HSTS; vault paths for Cloudflare Access | T2 | Opus 5.6 | gate.rs, medicine_locked.html, pages.rs, deploy/README.md | done (PR #9); VERIFIED: fmt, clippy, tests, check, browser at 390 and 1440 px, light and dark |
| T-025 | Dark mode extensions and Chrome's Auto Dark Theme no longer repaint the site; dark comes only from the site's own theme | T3 | Opus 5.6 | base.html, app.css, app.js, pages.rs | in PR; VERIFIED: fmt, clippy, tests, check; `/dinh-duong` pixel-identical with and without Dark Reader 4.9.138 (all four modes) and Chromium's auto dark, in 6 theme/OS pairs. UNKNOWN: Night Eye, Samsung Internet, Firefox, Safari; an inline `!important` filter on `<html>` still wins |
| T-026 | Round 1 of the audit with Q Kit 4.0: emergency page and 115 card in search; four medicine pages open; password before the vault's PIN; prescriptions hide themselves; blood pressure goals of 2010 and 2019 side by side; `/muc` in the tab bar; version 0.1.2 | T2 | Opus 5.6 | emergency.rs, gate.rs, vault_web.rs, pages.rs, content/guides/khan-cap.md, web/, docs/reviews/P3-emergency.md | done in the PR; VERIFIED: fmt, clippy, tests, check, browser at 320, 390, 1024 and 1440 px in three languages, light and dark. Not read by a medical professional |
| T-027 | Theme follows sunrise and sunset in Ho Chi Minh City (same rule as the owner's other site); sun and moon switch instead of one button; a choice lasts until the next sunrise or sunset; version 0.1.3 | T3 | Opus 5.6 | sun.rs, app.rs, base.html, app.css, app.js | in PR; VERIFIED: fmt, clippy, tests, check; browser at 320 to 1440 px in three languages, light and dark, the change at sunset on an open page, keyboard, no JavaScript |
| T-028 | Layout by screen size: a rail (parts of the page, sources, pages of the same group) beside every article from 1200 px, two rails from 1600 px, food and dish tables in 2, 3 and 4 columns, content up to 1600 px on 1920 and 1920 px on 2560; thinner margins on phones; line height 1.7 for Vietnamese text, 1.65 for English and Japanese, 1.5 for tables, cards and buttons; version 0.1.4 | T2 | Opus 5.6 | rail.rs, pages.rs, app.css, web/templates/ | done in the PR; VERIFIED: fmt, clippy, tests, check; 227 pages at 9 widths from 320 to 2560 px (all in Vietnamese, a sample in English and Japanese) without sideways scrolling. UNKNOWN: Safari, Firefox, real devices |
| T-029 | Theme switch with three places: auto by the sun, light, dark; light and dark stay until changed; version 0.1.5 | T3 | Opus 5.6 | app.rs, base.html, app.css, app.js | in PR; VERIFIED: fmt, clippy, tests, check; browser at 320 to 1440 px in three languages, light and dark, keyboard, no JavaScript |

## Decisions and assumptions
| Date | Decision / Assumption | Why | How to undo |
|---|---|---|---|
| 2026-12-24 | The rail of the four open medicines names only those four | The other names are behind the password, and an open page is the same for everyone | The filter in `medicine`, pages.rs |
| 2026-12-24 | The list of parts is made on the server from the `<h2>` of the article, shown from three headings | Works without JavaScript, no layout shift | `with_toc` in rail.rs |
| 2026-12-23 | The vault password is its own variable, not the shared `QHOME_PASSPHRASE` | Rule 15a of the QHome contract forbids the shared passphrase for private data; "the same way as QStock" is read as the same method | Change `env` of `VAULT` in gate.rs |
| 2026-12-23 | No dose of aspirin on the emergency page: ask the 115 operator | Site rule "no dosage"; aspirin is dangerous in a bleeding stroke | Edit khan-cap.md |
| 2026-12-19 | Rust Axum + Askama SSR, plain CSS/JS, no framework | Content site; fastest on phones; same stack as qdash (03-ARCHITECTURE) | Add islands later |
| 2026-12-19 | Vault: Argon2id + server pepper + XChaCha20-Poly1305; persistent global guard; in-memory sessions | 6-digit PIN needs both online and offline protection (04-VAULT) | Raise KDF params in the file header |
| 2026-12-19 | No dosage on public medicine pages | RQ-02 § 4.2; safety | — |
| 2026-12-19 | Videos: click-to-load youtube-nocookie, no thumbnails | No third-party request before a click; CSP stays tight | Allow i.ytimg.com in img-src |
| 2026-12-19 | Food data from USDA FoodData Central (public domain) where VN table is not openly licensed | RQ-01 § 3 | Switch per food when VN data licence is clarified |
| 2026-12-19 | Vietnamese UI only in P0 | Family audience | Add Fluent like qdash |
| 2026-12-22 | English and Japanese at `/en/`, `/ja/`; replaces "Vietnamese UI only". Vietnamese stays the default and the original; every translated page says so | Owner request | Remove the two nested routers |
| 2026-12-20 | BMI on the adult scale of QĐ 2892/QĐ-BYT (WHO for Asians: 18,5 / 23 / 25 / 30), rounded to one decimal before banding; under 18 sent to WHO BMI-for-age | Owner request; Vietnamese official scale | Change `BANDS` in bmi.rs |
| 2026-12-20 | Liquid Glass only on floating layers (header, mobile tab bar), solid fallback for reduced transparency | q-design:liquid-glass rules; readability | Drop the `.lg` class |
| 2026-12-25 | Legal documents link to QLaw by number (`/tim?q=<number>`, which redirects to the document), not by QLaw's page id | The id depends on where QLaw got its copy; the number does not change. Checked against QLaw v0.1.14 with its data of 24/12/2026 | `Law::url` in law.rs |
| 2026-12-22 | Dish figures are the sum of assumed raw ingredient weights, shown rounded and labelled as estimates; the assumed grams are on the page | No openly usable Vietnamese dish table was found; beef pho lands inside the published 350–400 kcal (test) | Replace the grams, or add measured values to the model |
| 2026-12-22 | Known search noise, not fixed: "đau thần kinh tọa" (not covered) returns copper and magnesium, because three of its four words are on those pages | The 0.55 share in search.rs lets it through; raising it would lose everyday questions | Tune `MIN_SHARE` with more questions |
| 2026-12-22 | Condition pages are found by title, summary and keywords, not body text | They name symptoms and medicines and pushed paracetamol below ibuprofen for a child's fever | Index the body again in `build_index` |
| 2026-12-22 | Ibuprofen is marked `second_choice` and ranks below paracetamol | A fever in Vietnam may be dengue, where ibuprofen is dangerous | Remove the flag in ha-sot-giam-dau.toml |
| 2026-12-22 | "Đậu phụ xốt cà chua" is spelled with "xốt"; "sốt" is kept for fever | A search for fever found the tofu dish | Rename in dishes.toml |
| 2026-12-22 | In Japanese, two whole katakana words side by side do not count as one more word | "バインミー カロリー" found nothing | `word` in search.rs |
| 2026-12-24 | The theme follows the sun in Ho Chi Minh City, not the device; the switch is an exception until the next sunrise or sunset. Cookie `qh_giao_dien` replaces `qh_theme`, whose year-long choices would block it | Owner request | `theme_of` and `theme_cookie` in app.rs |
| 2026-12-24 | The theme switch has three places (auto, light, dark), and light or dark stays until changed; replaces the exception until the next sunrise or sunset | Owner request | `theme_cookie` and `choice_of` in app.rs |
