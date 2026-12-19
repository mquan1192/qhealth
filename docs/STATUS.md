# qhealth status
Updated: 2026-12-19 by Opus 5.5 (coordinator, high effort)
Phase: P0 Foundation, in progress.

## Owner decisions needed (batched)
- (non-blocking) Host name: `health.qhome.cloud` assumed in the sample config.
- (non-blocking) Vault access: also put `/don-thuoc` behind Cloudflare Access (operator side)? Recommendation: yes; the PIN guard alone already makes guessing impractical but strangers could lock the family out.
- (non-blocking) Doctor channels: Dr. Trần Văn Phúc's channel is listed as "Ý kiến cá nhân bác sĩ" (his documented specialty is imaging; many videos are about supplement dosing). Keep, or remove?
- (non-blocking) Language: Vietnamese only for now; English later (P2) or never?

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
| T-011 | Security + code review of vault and server (fresh context) | T1 | Fable 5.2 high | docs/reviews/P0-security.md | done: PASS WITH FIXES, all majors fixed |

## Decisions and assumptions
| Date | Decision / Assumption | Why | How to undo |
|---|---|---|---|
| 2026-12-19 | Rust Axum + Askama SSR, plain CSS/JS, no framework | Content site; fastest on phones; same stack as qdash (03-ARCHITECTURE) | Add islands later |
| 2026-12-19 | Vault: Argon2id + server pepper + XChaCha20-Poly1305; persistent global guard; in-memory sessions | 6-digit PIN needs both online and offline protection (04-VAULT) | Raise KDF params in the file header |
| 2026-12-19 | No dosage on public medicine pages | RQ-02 § 4.2; safety | — |
| 2026-12-19 | Videos: click-to-load youtube-nocookie, no thumbnails | No third-party request before a click; CSP stays tight | Allow i.ytimg.com in img-src |
| 2026-12-19 | Food data from USDA FoodData Central (public domain) where VN table is not openly licensed | RQ-01 § 3 | Switch per food when VN data licence is clarified |
| 2026-12-19 | Vietnamese UI only in P0 | Family audience | Add Fluent like qdash |
