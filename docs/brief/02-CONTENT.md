# 02. Content: model and authoring rules

All content lives in `content/` as TOML (structured items) or Markdown with TOML front matter (`content/guides/*.md`). It is compiled into the binary; `cargo test` and `qhealth check` validate every file. The Rust model is `crates/qhealth-content/src/model.rs`: field names there are the contract, unknown fields are errors.

## Files

| Path | Holds | Page |
|---|---|---|
| `content/sources/*.toml` | `[[source]]`: every cited document | `/nguon` |
| `content/qlaw.toml` | `[[law]]`: legal documents that QLaw holds | links to QLaw on every page |
| `content/nutrients/*.toml` | `[[nutrient]]` | `/dinh-duong/<slug>` |
| `content/foods/*.toml` | `[[food]]` with `per_100g` keyed by nutrient slug | `/thuc-pham/<slug>` |
| `content/dishes/*.toml` | `[[dish]]`: an assumed portion as grams of foods; energy, protein and salt are computed, never typed in | `/mon-an/<slug>` |
| `content/recipes/*.toml` | `[[recipe]]`: how to cook a dish, from a video whose owner agreed. The channel's name and link are required and shown on the page and on the picture. `brief`, `time`, `heat` and `done` (how to see that a step is done) go on the picture; `body`, `uses` (ingredients of the step), `tip` and the recipe's `tools` and `tips` on the page. `work` and `wait` are minutes, our estimate; grams the video does not give are `assumed = true`; an ingredient whose figures are borrowed from an animal food is `meatless = true`. The filters of the list are computed (`cook.rs`), never tagged. Rice and meat: check that the food's figures are for the state that is weighed (raw or cooked). `<slug>-nho.webp` is the finished dish at 480 x 270 for the list. Photos in `web/recipes/`, drawings in `web/art/` | `/nau-an/<slug>`, picture at `/nau-an/<slug>/cong-thuc.png` |
| `content/life-stages.toml` | `[[stage]]` with `[[stage.actions]]` | `/theo-tuoi/<slug>` |
| `content/medicines/*.toml` | `[[medicine]]` | `/thuoc/<slug>` |
| `content/supplements/*.toml` | `[[supplement]]` | `/thuc-pham-chuc-nang/<slug>` |
| `content/videos.toml` | `[[channel]]` (allow-list) and `[[video]]` | `/bac-si` |
| `content/guides/*.md` | `+++` TOML front matter (`slug`, `title`, `summary`, `section`, `order`, `reviewed`, `refs`) then Markdown | `/huong-dan/<slug>`; section `bo-y-te` is listed on `/bo-y-te`, sections `benh` (one condition per page) and `hoi-dap` (everyday questions, health claims) on `/benh`; optional `keywords` for search |

Slugs: lower-case ASCII without diacritics, digits and `-` (`vitamin-b12`, `rau-muong`, `tu-50-den-64-tuoi`).

## Rules (non-negotiable)

1. **Every item cites at least one source** by id; every source has an `https://` URL that the author actually opened, the publisher, the publication year or date as the source gives it, and `accessed` (`YYYY-MM-DD`). Never invent a source, a URL, a number, a circular number or a date. If a value cannot be found in a source you read, leave it out.
2. **Source priority**: Bộ Y tế (moh.gov.vn, legal documents), Viện Dinh dưỡng Quốc gia (viendinhduong.vn), other Vietnamese health authorities (Cục Quản lý Dược, Trung tâm Truyền thông GDSK TW, Viện Vệ sinh Dịch tễ TW / Tiêm chủng mở rộng); then WHO; then reputable public references (NIH ODS, MedlinePlus health topics, USDA FoodData Central, USPSTF, Cochrane). Vietnamese guidance wins when it exists; say when a value comes from WHO or the US because Vietnam has none.
3. **Numbers exactly as the source gives them**, with the unit and the population group. Vietnamese number format in text (`2.200 kcal`, `1,5 g`). TOML numbers in `per_100g` are plain floats in the nutrient's unit.
   Dishes are the one place with figures of our own: the grams of a portion are an assumption, and every dish page says so. Where a published figure exists, quote it in `notes` next to ours.
4. **Own words.** Summarise; quote at most one short sentence. Never copy a monograph (Dược thư, MedlinePlus drug pages), a book table wholesale, or a video transcript. Legal documents (luật, nghị định, thông tư) may be quoted (Luật SHTT Art. 15).
5. **Medicines: no dosage on public pages.** Give the group, prescription status, common uses, who must not use it, key warnings and interactions, each from a source. Dosing belongs to the prescriber, the package insert and the private vault.
   Condition pages follow the same rule: name the medicine to use or avoid, link its page, give no dose. Danger signs come first, in a block quote.
6. **Supplements** always carry the legal warning (shown by the template) and an evidence level: `strong` (clear benefit for a defined group, e.g. folic acid before and in early pregnancy), `moderate`, `limited`, `against`. Name the group that may benefit; do not promise effects.
7. **Videos**: only channels on the allow-list (`[[channel]]` with a verified `channel_id`); a doctor whose credentials are not confirmed by an independent source is `trust = "opinion"`. Summaries in our own words, or none.
8. **Translations** (hidden since 2026-12-25, not needed for new texts): Vietnamese is the original. `content/i18n/` maps each exact Vietnamese text to English and Japanese, `names.toml` holds names and search words, `ui.toml` the interface. Numbers must match the Vietnamese (tested). Titles and publishers of sources stay as printed.
9. **Tone**: Vietnamese, plain, kind, concrete; short sentences; "bạn" for the reader. No fear-mongering, no miracle words ("thần dược", "chữa khỏi"). Medical terms get a plain gloss once.
10. **Mark uncertainty** in the text ("theo khuyến nghị của WHO", "bằng chứng còn hạn chế"); never turn an inference into a fact.
11. **Legal documents lead to QLaw** (`https://qlaw.qhome.cloud`). Name a document by its number (`Thông tư 13/2026/TT-BYT`); when `content/qlaw.toml` lists it, guides, life stages, medicine labels and source lists link it by themselves, to the article when the text says `Điều 3 Thông tư …`. In source lists the page we actually read stays next to it: the copy on QLaw may lack an annex. List a document only after `https://qlaw.qhome.cloud/tim?q=<number>` opened it. Do not list one that QLaw lacks (most `QĐ-BYT` on 25/12/2026): it stays plain text with its own source.
12. **One spelling for one thing**: [07-WORDS](07-WORDS.md), checked by a test.
13. **Reviews fall due**: `qhealth check` names guides whose `reviewed` date is too old. Re-read the sources, then change the date.

## Review

Each content batch is checked by a reviewer in a fresh context (T1): it opens a sample of the cited pages and compares numbers, names and dates, and lists mismatches in `docs/reviews/`. A batch with a mismatched number does not merge until fixed.
