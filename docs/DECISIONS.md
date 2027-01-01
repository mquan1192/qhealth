# qhealth decisions

## Owner decisions
- 2026-12-20 (answered): host `health.qhome.cloud` (changed by the owner on 2026-12-22 to `qhealth.qhome.cloud`; site id, user, paths and port stay; back to `health.qhome.cloud` on 2026-12-27, the old name redirects); Cloudflare Access in front of `/don-thuoc` (operator side; owner wrote "/suc-khoe", read as the vault); keep Dr Trần Văn Phúc's channel labelled "ý kiến cá nhân"; Vietnamese only.
- 2026-12-20: Liquid Glass UI proposal approved and applied in PR #1.
- 2026-12-22: stay on Rust; do review rounds 1 (search) and 2 (phone UI, old content) before tagging v0.1.0.
- 2026-12-22: approved the content plan from the search-demand survey: dishes with calories, then diet by condition, dengue and hand-foot-mouth, HPV; later flu and measles, weight loss, everyday questions, myth checks.
- 2026-12-22: the site is public; the medicine section asks for a password for now (light lock, the owner enters it on the server); `/don-thuoc` stays behind Cloudflare Access; tag v0.1.1 and deploy through QHome-Network.
- 2026-12-23: approved round 1 of the audit of v0.1.1 (T-026) before the first installation; `/don-thuoc` asks for a password first, the same way as QStock.
- 2026-12-24: merge the theme and layout PRs (#12, #13) and queue the result for installation.
- 2026-12-25: the site is in Vietnamese only for now; English and Japanese are hidden and need no work.
- 2026-12-28: approved the plan for one QHome account: favourite dishes by account, a switch for each person instead of the two passwords, PIN stays (06-ACCOUNT).
- 2026-12-30: fix every item of the audit of 0.1.12 (T-045).
- 2027-01-01: one header for all QHome sites, with "Đăng nhập" shown to guests here too (said at QHome-Network, passed on: "Chốt, báo các project sửa").
- 2027-01-01: the prescriptions open right after sign-in, no PIN ("cho đơn thuốc xem dc khi đăng nhập luôn").

## Decisions and assumptions
| Date | Decision / Assumption | Why | How to undo |
|---|---|---|---|
| 2027-01-01 | "Món của tôi" moved from the header into the account panel | The panel must have it; twice is once too many, and phones need the room | `.me` in base.html |
| 2027-01-01 | One set of switches, in the header from 40rem, in the panel "Cài đặt" below | Nothing to keep in step; measured on one row from 320 to 1920 px, large text too | `.look` in app.css |
| 2027-01-01 | Pages are `private` instead of `public`, five minutes as before | The HTML follows a cookie and a proxy may ignore `Vary` | `PAGE_CACHE` in pages.rs |
| 2027-01-01 | Without the PIN the switch `app:health-don` still decides who sees the prescriptions | The owner said "after sign-in", not "everybody who signs in"; health data stays with the people he switched on | `VAULT` in gate.rs |
| 2027-01-01 | The vault stays encrypted, with a key from the pepper alone; file version 2, version 1 is refused | A stolen data directory or backup still shows nothing; no vault file existed on the server yet, so nothing had to be converted | `envelope.rs`; 04-VAULT |
| 2027-01-01 | Prescriptions are hidden after ten idle minutes, one tap brings them back | Not asked for; keeps them off an unattended screen without a second login | `idle_minutes`, `setupVault` in app.js |
| 2026-12-30 | Sign-in brings about 180 more crates in the lock file, `ring` among them, which needs a C compiler for the musl release | The shared QHome library is used instead of a sign-in of our own | Remove `vendor/qid-client`, account.rs, saved.rs |
| 2026-12-30 | Settings of the account are in the environment, not in `health.toml` | An older release refuses unknown keys, so a roll back would not start | `Settings::from_lookup` in account.rs |
| 2026-12-26 | Layout for short windows lives only in the block `(min-width: 1000px) and (max-height: 699px) and (hover: hover) and (pointer: fine)`; text is never made smaller there | Owner request: readers with weak eyes zoom to 150 %, other screens must not change | Delete the block at the end of app.css |
| 2026-12-25 | In the site search "sốt" next to food is indexed as "xốt" (sauce) | With "sườn sốt dầu hào" added, "thuoc ha sot cho tre em" no longer found paracetamol; a test keeps it | `build_index` in lib.rs and `PHRASES` in search.rs |
| 2026-12-25 | Recipes whose video leaves beef pink, or brushes used marinade on chicken, carry a warning | WHO: cook to 70 °C, keep raw and cooked food apart. The source does not name marinades; the page says that this step is our reading | `warning` in the recipe |
| 2026-12-25 | Portions, oil taken up in frying, meat on the bone and salt left in washed cabbage are our estimates where the video gives none | The page marks them ≈ and explains them | `assumed` and `notes` of the recipe |
| 2026-12-25 | Frames of the channel Diễm Nauy are in this public repository | The owner of this site reports that the channel's owner agreed, on the condition that the name and link are shown; a test checks it | Delete `web/recipes/` and `content/recipes/` |
| 2026-12-25 | The recipe page and picture warn against raw water spinach, which the video uses, and offer boiling it | The Ministry of Health's Decision 1203/QĐ-BYT names it as a source of liver fluke | `warning` in goi.toml |
| 2026-12-25 | The recipe picture has the shape of a phone screen (19.5 : 9), about 3440 x 7450 px, and 256 colours | Owner's request: fits a phone, stays sharp when zoomed, small file (0.5 MB); drawn in bands, so memory falls from 102 to 50 MB | `SHAPE`, `FULL` and `Palette` in poster.rs |
| 2026-12-25 | The recipe page is laid out for 1920 px and iPhone first, then 2560 px, without the rail of the other pages | Owner's request | recipes block in app.css |
| 2026-12-25 | The picture is drawn with resvg (pure Rust) on request, one at a time, and the last 24 are kept in memory | No picture files to keep in step with the text | Commit the PNG and drop poster.rs |
| 2026-12-24 | The rail of the four open medicines names only those four | The other names are behind the password, and an open page is the same for everyone | The filter in `medicine`, pages.rs |
| 2026-12-24 | The list of parts is made on the server from the `<h2>` of the article, shown from three headings | Works without JavaScript, no layout shift | `with_toc` in rail.rs |
| 2026-12-23 | The vault password is its own variable, not the shared `QHOME_PASSPHRASE` | Rule 15a of the QHome contract forbids the shared passphrase for private data; "the same way as QStock" is read as the same method | Change `env` of `VAULT` in gate.rs |
| 2026-12-23 | No dose of aspirin on the emergency page: ask the 115 operator | Site rule "no dosage"; aspirin is dangerous in a bleeding stroke | Edit khan-cap.md |
| 2026-12-19 | Rust Axum + Askama SSR, plain CSS/JS, no framework | Content site; fastest on phones; same stack as qdash (03-ARCHITECTURE) | Add islands later |
| 2026-12-19 | Vault: Argon2id + server pepper + XChaCha20-Poly1305; persistent global guard; in-memory sessions | 6-digit PIN needs both online and offline protection (04-VAULT) | Replaced on 2027-01-01, see above |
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
| 2026-12-25 | Hidden languages redirect with 307 and their files stay; nine tests that need them are marked `#[ignore = "hidden language"]` | Owner request ("tạm ẩn"); easy to bring back, old links and bookmarks still work | Put `Self::ALL` in `Lang::SHOWN`, remove the marks, translate what `qhealth check` lists |
| 2026-12-26 | Recipes do not count when the site search weighs how rare a word is, rank below a food of the same name, and one search shows at most eight of them, with a link to the recipe search | With 304 recipes, "thuoc ha sot cho tre em" lost paracetamol and "tôm" led to ten dishes before the food | `Page::recipe`, `MAX_RECIPES` |
| 2026-12-30 | Both numbers, 115 and 113, are named wherever the site says to call | 113, 114 and 115 are being merged; the press gives 01/08/2027 as the planned end of 115, no signed text seen | `NUMBERS` in emergency.rs, then the guides (a test finds every place) |
| 2026-12-30 | Adult figures that Viện Dinh dưỡng quotes from the 2026 recommendations replace those of 2016; the tables by age stay on the 2016 book and say so | The full 2026 tables were not found | content/nutrients/all.toml, nhu-cau-nang-luong.md |
| 2026-12-30 | "Chữ to" is a cookie, like the theme | The first paint has the right size and it works without JavaScript | `TEXT_COOKIE` in app.rs |
| 2026-12-30 | The emergency page, medicines and prescriptions have no transition between pages | Nothing may delay first aid; no picture of a prescription may stay on screen | `STILL` in app.js |
| 2026-12-30 | Recipes count bone stock as unsalted (USDA low-sodium chicken broth), because the salt and fish sauce that go in are listed on their own; `nuoc-dung-bo` stays as a food page | The beef stock of SR28 is salted, so a bowl of noodle soup counted up to 1.2 g of sodium twice | Put `nuoc-dung-bo` back in the recipes |
| 2026-12-30 | Baking powder is left out of the lists "foods rich in", except for sodium | It would lead the list for calcium, and a dish holds a few grams of it | `foods_rich_in` in lib.rs |
| 2026-12-30 | The limits for one dish are our own split of the limits for a day, and every page that shows them says so | No guideline we found gives a limit per dish | fit.rs and the table in `loc-mon-theo-benh.md`; a test keeps the two equal |
| 2026-12-30 | A dish with an ingredient that has no figures, or is counted as a milder one (salted yolk, salted butter, lạp xưởng), is "not enough data", never "within" | A wrong "within" on salt can harm | `STAND_INS`, `plain` in fit.rs |
| 2026-12-30 | Fried dishes are never offered, and for diabetes no bread, cakes or sweet soups | Oil lowers the share of carbohydrate, so fried dough passed; Decision 4031 limits bread, sweets and deep-fried food | `Condition::main` in fit.rs |
| 2026-12-30 | The list shows dishes that keep to the main limits of the illness and go at most twice over a secondary one; the card prints every figure with ✓ or ↑ | Asking for every limit left no dish for diabetes. Without the cap there would be 48, among them roast pork and soups with 9 g of salt | `Level::Near`, `NEAR` in fit.rs |
| 2026-12-30 | Gout goes by kinds of food, not milligrams of purine | Our food table has no purines. USDA has a purine database (release 3.0, 2026) that could be added | `Checks::purine` in fit.rs |
| 2026-12-30 | "Again after 3 years" for a normal glucose test, with "sooner depending on results and risk" | Decision 4031 says at least after 3 years, sooner by earlier results and risk; the old text said 1 to 3 years | life-stages.toml |
