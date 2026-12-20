//! QHealth content: the model ([`model`]), the embedded files, loading with
//! validation ([`Library::load`]) and search ([`Library::search`]).
//!
//! All content is compiled into the binary from `content/`. Validation runs
//! in `cargo test` and again at start-up, so a broken reference never ships.

#![forbid(unsafe_code)]

pub mod model;
pub mod text;

use std::collections::{BTreeMap, HashMap, HashSet};

pub use model::*;

include!(concat!(env!("OUT_DIR"), "/files.rs"));

/// Every piece of content, indexed.
#[derive(Debug, Default)]
pub struct Library {
    pub sources: Vec<Source>,
    pub nutrients: Vec<Nutrient>,
    pub foods: Vec<Food>,
    pub stages: Vec<Stage>,
    pub medicines: Vec<Medicine>,
    pub supplements: Vec<Supplement>,
    pub channels: Vec<Channel>,
    pub videos: Vec<Video>,
    pub guides: Vec<Guide>,
    index: Vec<Entry>,
    source_pos: HashMap<String, usize>,
}

/// One search hit.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Entry {
    /// Section label shown in results (`Vitamin`, `Thực phẩm`).
    pub kind: &'static str,
    pub title: String,
    pub url: String,
    pub summary: String,
    #[serde(skip)]
    folded_title: String,
    /// Folded words of the title, aliases and summary.
    #[serde(rename = "k")]
    keys: String,
}

impl Library {
    /// Loads the embedded files.
    pub fn load() -> Result<Self, Vec<String>> {
        Self::from_files(FILES.iter().copied())
    }

    /// Loads from (path, text) pairs; used by [`Self::load`] and tests.
    pub fn from_files<'a>(
        files: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<Self, Vec<String>> {
        let mut lib = Self::default();
        let mut errors = Vec::new();
        for (path, text) in files {
            if path.ends_with(".toml") {
                match toml::from_str::<FileDoc>(text) {
                    Ok(doc) => {
                        lib.sources.extend(doc.source);
                        lib.nutrients.extend(doc.nutrient);
                        lib.foods.extend(doc.food);
                        lib.stages.extend(doc.stage);
                        lib.medicines.extend(doc.medicine);
                        lib.supplements.extend(doc.supplement);
                        lib.channels.extend(doc.channel);
                        lib.videos.extend(doc.video);
                    }
                    Err(e) => errors.push(format!("{path}: {e}")),
                }
            } else if path.ends_with(".md") {
                match parse_guide(text) {
                    Ok(g) => lib.guides.push(g),
                    Err(e) => errors.push(format!("{path}: {e}")),
                }
            }
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        lib.stages
            .sort_by(|a, b| a.from_years.total_cmp(&b.from_years));
        lib.guides.sort_by(|a, b| {
            (&a.meta.section, a.meta.order, &a.meta.title).cmp(&(
                &b.meta.section,
                b.meta.order,
                &b.meta.title,
            ))
        });
        lib.validate()?;
        lib.source_pos = lib
            .sources
            .iter()
            .enumerate()
            .map(|(i, s)| (s.id.clone(), i))
            .collect();
        lib.build_index();
        Ok(lib)
    }

    /// Looks up a source by id.
    pub fn source(&self, id: &str) -> Option<&Source> {
        self.source_pos.get(id).map(|&i| &self.sources[i])
    }

    /// The sources of a list of ids, in order, skipping unknown ids
    /// (validation already rejected them).
    /// Videos that a person has watched and whose uploader id is confirmed.
    /// Unchecked entries stay in the content files but are never shown.
    pub fn shown_videos(&self) -> impl Iterator<Item = &Video> {
        self.videos.iter().filter(|v| v.checked)
    }

    pub fn sources_of<'a>(&'a self, ids: &'a [String]) -> Vec<&'a Source> {
        ids.iter().filter_map(|id| self.source(id)).collect()
    }

    pub fn nutrient(&self, slug: &str) -> Option<&Nutrient> {
        self.nutrients.iter().find(|n| n.slug == slug)
    }
    pub fn food(&self, slug: &str) -> Option<&Food> {
        self.foods.iter().find(|f| f.slug == slug)
    }
    pub fn stage(&self, slug: &str) -> Option<&Stage> {
        self.stages.iter().find(|s| s.slug == slug)
    }
    pub fn medicine(&self, slug: &str) -> Option<&Medicine> {
        self.medicines.iter().find(|m| m.slug == slug)
    }
    pub fn supplement(&self, slug: &str) -> Option<&Supplement> {
        self.supplements.iter().find(|s| s.slug == slug)
    }
    pub fn channel(&self, slug: &str) -> Option<&Channel> {
        self.channels.iter().find(|c| c.slug == slug)
    }
    pub fn guide(&self, slug: &str) -> Option<&Guide> {
        self.guides.iter().find(|g| g.meta.slug == slug)
    }
    pub fn guides_in<'a>(&'a self, section: &'a str) -> impl Iterator<Item = &'a Guide> {
        self.guides
            .iter()
            .filter(move |g| g.meta.section == section)
    }

    /// Foods ranked by their amount of `nutrient`, highest first.
    pub fn foods_rich_in(&self, nutrient: &str, limit: usize) -> Vec<(&Food, f64)> {
        let mut list: Vec<_> = self
            .foods
            .iter()
            .filter_map(|f| f.per_100g.get(nutrient).map(|&v| (f, v)))
            .filter(|(_, v)| *v > 0.0)
            .collect();
        list.sort_by(|a, b| b.1.total_cmp(&a.1));
        list.truncate(limit);
        list
    }

    /// Supplements linked to a nutrient.
    pub fn supplements_for<'a>(
        &'a self,
        nutrient: &'a str,
    ) -> impl Iterator<Item = &'a Supplement> {
        self.supplements
            .iter()
            .filter(move |s| s.nutrient == nutrient)
    }

    /// Searches titles, aliases and summaries. Every query word must match;
    /// title matches rank first. Diacritics are ignored.
    pub fn search(&self, query: &str, limit: usize) -> Vec<&Entry> {
        let q = text::synonyms(&text::fold(query));
        let words: Vec<&str> = text::words(&q).collect();
        if words.is_empty() {
            return Vec::new();
        }
        let mut hits: Vec<(u8, &Entry)> = self
            .index
            .iter()
            .filter(|e| words.iter().all(|w| e.keys.contains(w)))
            .map(|e| {
                let rank = if e.folded_title.starts_with(q.trim()) {
                    0
                } else if words.iter().all(|w| e.folded_title.contains(w)) {
                    1
                } else {
                    2
                };
                (rank, e)
            })
            .collect();
        hits.sort_by(|a, b| {
            a.0.cmp(&b.0)
                .then_with(|| a.1.title.len().cmp(&b.1.title.len()))
        });
        hits.into_iter().take(limit).map(|(_, e)| e).collect()
    }

    /// The whole index, for the client-side instant search.
    pub fn index(&self) -> &[Entry] {
        &self.index
    }

    fn validate(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();
        let mut ids = HashSet::new();
        for s in &self.sources {
            if !ids.insert(s.id.as_str()) {
                errors.push(format!("source {}: duplicate id", s.id));
            }
            if !s.url.starts_with("https://") {
                errors.push(format!("source {}: url must start with https://", s.id));
            }
            if !is_day(&s.accessed) {
                errors.push(format!("source {}: accessed must be YYYY-MM-DD", s.id));
            }
        }
        let check_refs = |what: &str, refs: &[String], errors: &mut Vec<String>| {
            if refs.is_empty() {
                errors.push(format!("{what}: needs at least one ref"));
            }
            for r in refs {
                if !ids.contains(r.as_str()) {
                    errors.push(format!("{what}: unknown source {r:?}"));
                }
            }
        };

        let mut slugs: BTreeMap<&str, HashSet<String>> = BTreeMap::new();
        let mut unique = |kind: &'static str, slug: &'_ str, errors: &mut Vec<String>| {
            if !is_slug(slug) {
                errors.push(format!(
                    "{kind} {slug:?}: slug must be lower-case ascii, digits and '-'"
                ));
            }
            if !slugs.entry(kind).or_default().insert(slug.to_owned()) {
                errors.push(format!("{kind} {slug}: duplicate slug"));
            }
        };

        let units: HashMap<&str, &str> = self
            .nutrients
            .iter()
            .map(|n| (n.slug.as_str(), n.unit.as_str()))
            .collect();
        for n in &self.nutrients {
            unique("nutrient", &n.slug, &mut errors);
            check_refs(&format!("nutrient {}", n.slug), &n.refs, &mut errors);
            for i in &n.intake {
                if !i.r#ref.is_empty() && !ids.contains(i.r#ref.as_str()) {
                    errors.push(format!(
                        "nutrient {}: intake ref {:?} unknown",
                        n.slug, i.r#ref
                    ));
                }
            }
        }
        for f in &self.foods {
            unique("food", &f.slug, &mut errors);
            check_refs(&format!("food {}", f.slug), &f.refs, &mut errors);
            for (k, v) in &f.per_100g {
                if !units.contains_key(k.as_str()) {
                    errors.push(format!(
                        "food {}: per_100g key {k:?} is not a nutrient slug",
                        f.slug
                    ));
                }
                if !v.is_finite() || *v < 0.0 {
                    errors.push(format!(
                        "food {}: per_100g {k} must be a number >= 0",
                        f.slug
                    ));
                }
            }
        }
        for s in &self.stages {
            unique("stage", &s.slug, &mut errors);
            if s.actions.is_empty() {
                errors.push(format!("stage {}: no actions", s.slug));
            }
            for a in &s.actions {
                check_refs(
                    &format!("stage {} action {:?}", s.slug, a.title),
                    &a.refs,
                    &mut errors,
                );
            }
        }
        for m in &self.medicines {
            unique("medicine", &m.slug, &mut errors);
            check_refs(&format!("medicine {}", m.slug), &m.refs, &mut errors);
            if m.status == RxStatus::Mixed && m.status_note.is_empty() {
                errors.push(format!(
                    "medicine {}: status 'mixed' needs status_note",
                    m.slug
                ));
            }
        }
        for s in &self.supplements {
            unique("supplement", &s.slug, &mut errors);
            check_refs(&format!("supplement {}", s.slug), &s.refs, &mut errors);
            if !s.nutrient.is_empty() && !units.contains_key(s.nutrient.as_str()) {
                errors.push(format!(
                    "supplement {}: nutrient {:?} unknown",
                    s.slug, s.nutrient
                ));
            }
        }
        let mut channel_slugs = HashSet::new();
        for c in &self.channels {
            unique("channel", &c.slug, &mut errors);
            channel_slugs.insert(c.slug.as_str());
            check_refs(&format!("channel {}", c.slug), &c.refs, &mut errors);
            if !c.url.starts_with("https://www.youtube.com/") {
                errors.push(format!(
                    "channel {}: url must start with https://www.youtube.com/",
                    c.slug
                ));
            }
            if !c.channel_id.starts_with("UC") || c.channel_id.len() != 24 {
                errors.push(format!(
                    "channel {}: channel_id must be a 24-character UC… id",
                    c.slug
                ));
            }
        }
        let mut video_ids = HashSet::new();
        for v in &self.videos {
            if v.id.len() != 11
                || !v
                    .id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            {
                errors.push(format!(
                    "video {:?}: id must be 11 characters [A-Za-z0-9_-]",
                    v.id
                ));
            }
            if !video_ids.insert(v.id.as_str()) {
                errors.push(format!("video {}: duplicate", v.id));
            }
            if !channel_slugs.contains(v.channel.as_str()) {
                errors.push(format!(
                    "video {}: channel {:?} not on the allow-list",
                    v.id, v.channel
                ));
            }
        }
        for g in &self.guides {
            unique("guide", &g.meta.slug, &mut errors);
            check_refs(&format!("guide {}", g.meta.slug), &g.meta.refs, &mut errors);
            if !is_day(&g.meta.reviewed) {
                errors.push(format!(
                    "guide {}: reviewed must be YYYY-MM-DD",
                    g.meta.slug
                ));
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    fn build_index(&mut self) {
        let mut idx = Vec::new();
        let mut push =
            |kind: &'static str, title: &str, extra: &[&str], url: String, summary: &str| {
                let mut keys = text::fold(title);
                for e in extra {
                    keys.push(' ');
                    keys.push_str(&text::fold(e));
                }
                keys.push(' ');
                keys.push_str(&text::fold(summary));
                idx.push(Entry {
                    kind,
                    title: title.to_owned(),
                    url,
                    summary: summary.to_owned(),
                    folded_title: text::fold(title),
                    keys,
                });
            };
        for n in &self.nutrients {
            let mut extra = strs(&n.aliases);
            extra.push(&n.name_en);
            let kind = match n.group {
                NutrientGroup::Vitamin => "Vitamin",
                NutrientGroup::Mineral => "Chất khoáng",
                _ => "Dinh dưỡng",
            };
            push(
                kind,
                &n.name,
                &extra,
                format!("/dinh-duong/{}", n.slug),
                &n.summary,
            );
        }
        for f in &self.foods {
            let mut extra = strs(&f.aliases);
            extra.push(&f.name_en);
            extra.push(f.group.label());
            push(
                "Thực phẩm",
                &f.name,
                &extra,
                format!("/thuc-pham/{}", f.slug),
                &f.summary,
            );
        }
        for s in &self.stages {
            let extra: Vec<&str> = s.actions.iter().map(|a| a.title.as_str()).collect();
            push(
                "Theo độ tuổi",
                &format!("{} ({})", s.name, s.ages),
                &extra,
                format!("/theo-tuoi/{}", s.slug),
                &s.summary,
            );
        }
        for m in &self.medicines {
            let mut extra = strs(&m.aliases);
            extra.push(&m.name_en);
            extra.push(&m.group);
            push(
                "Thuốc",
                &m.name,
                &extra,
                format!("/thuoc/{}", m.slug),
                &m.summary,
            );
        }
        for s in &self.supplements {
            let mut extra = strs(&s.aliases);
            extra.push(&s.name_en);
            push(
                "Thực phẩm chức năng",
                &s.name,
                &extra,
                format!("/thuc-pham-chuc-nang/{}", s.slug),
                &s.summary,
            );
        }
        for g in &self.guides {
            push(
                "Hướng dẫn",
                &g.meta.title,
                &[],
                format!("/huong-dan/{}", g.meta.slug),
                &g.meta.summary,
            );
        }
        push(
            "Công cụ",
            "Tính chỉ số BMI",
            &[
                "bmi",
                "béo phì",
                "thừa cân",
                "thiếu cân",
                "cân nặng",
                "chiều cao",
                "vòng bụng",
                "vòng eo",
            ],
            "/bmi".to_owned(),
            "Nhập chiều cao, cân nặng để biết thiếu cân, bình thường, thừa cân hay béo phì theo ngưỡng cho người châu Á.",
        );
        for v in self.shown_videos() {
            let extra = strs(&v.tags);
            push(
                "Video bác sĩ",
                &v.title,
                &extra,
                format!("/bac-si#v-{}", v.id),
                &v.summary,
            );
        }
        self.index = idx;
    }
}

fn strs(v: &[String]) -> Vec<&str> {
    v.iter().map(String::as_str).collect()
}

/// Parses a guide: TOML front matter between `+++` lines, then Markdown.
fn parse_guide(text: &str) -> Result<Guide, String> {
    let rest = text
        .strip_prefix("+++\n")
        .ok_or("must start with a +++ front matter line")?;
    let end = rest
        .find("\n+++\n")
        .ok_or("front matter must end with a +++ line")?;
    let meta: GuideMeta = toml::from_str(&rest[..end]).map_err(|e| e.to_string())?;
    let html = text::markdown(&rest[end + 5..]);
    Ok(Guide { meta, html })
}

fn is_slug(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && !s.ends_with('-')
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn is_day(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRC: &str = r#"
[[source]]
id = "s1"
title = "T"
publisher = "P"
url = "https://example.org/"
date = "2016"
accessed = "2026-12-19"
kind = "official"
"#;

    #[test]
    fn embedded_content_is_valid() {
        let lib = Library::load().unwrap_or_else(|e| panic!("content errors:\n{}", e.join("\n")));
        assert!(!lib.sources.is_empty());
        assert!(!lib.index().is_empty());
    }

    #[test]
    fn unchecked_videos_are_not_shown_or_indexed() {
        let vids = r#"
[[channel]]
slug = "kenh"
name = "Kênh"
url = "https://www.youtube.com/channel/UCfUUVsaHvBCaSq44Xh-vx_g"
channel_id = "UCfUUVsaHvBCaSq44Xh-vx_g"
who = "x"
trust = "official"
refs = ["s1"]

[[video]]
id = "AAAAAAAAAAA"
title = "Chưa xem"
channel = "kenh"

[[video]]
id = "BBBBBBBBBBB"
title = "Đã xem"
channel = "kenh"
checked = true
"#;
        let lib = Library::from_files([("s.toml", SRC), ("v.toml", vids)])
            .unwrap_or_else(|e| panic!("{e:?}"));
        let shown: Vec<_> = lib.shown_videos().map(|v| v.id.as_str()).collect();
        assert_eq!(shown, ["BBBBBBBBBBB"]);
        assert!(lib.search("chua xem", 10).is_empty());
        assert!(!lib.search("da xem", 10).is_empty());
    }

    #[test]
    fn rejects_unknown_ref_and_bad_slug() {
        let nut = r#"
[[nutrient]]
slug = "Sat"
name = "Sắt"
group = "mineral"
unit = "mg"
summary = "x"
refs = ["nope"]
"#;
        let errs = Library::from_files([("s.toml", SRC), ("n.toml", nut)]).unwrap_err();
        assert!(
            errs.iter().any(|e| e.contains("unknown source")),
            "{errs:?}"
        );
        assert!(errs.iter().any(|e| e.contains("slug must be")), "{errs:?}");
    }

    #[test]
    fn rejects_unknown_fields_and_food_keys() {
        let food = r#"
[[food]]
slug = "gao"
name = "Gạo"
group = "grain"
per_100g = { khong-co = 1.0 }
refs = ["s1"]
"#;
        let errs = Library::from_files([("s.toml", SRC), ("f.toml", food)]).unwrap_err();
        assert!(
            errs.iter().any(|e| e.contains("not a nutrient slug")),
            "{errs:?}"
        );
        let errs = Library::from_files([("x.toml", "[[source]]\nid='a'\nwhat=1\n")]).unwrap_err();
        assert!(errs[0].contains("unknown field"), "{errs:?}");
    }

    #[test]
    fn search_ignores_diacritics_and_ranks_titles() {
        let nut = r#"
[[nutrient]]
slug = "sat"
name = "Sắt"
group = "mineral"
unit = "mg"
summary = "Tạo hồng cầu."
refs = ["s1"]

[[nutrient]]
slug = "vitamin-c"
name = "Vitamin C"
group = "vitamin"
unit = "mg"
summary = "Giúp hấp thu sắt."
refs = ["s1"]
"#;
        let lib = Library::from_files([("s.toml", SRC), ("n.toml", nut)]).unwrap();
        let hits = lib.search("SAT", 10);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].title, "Sắt");
        assert!(lib.search("   ", 10).is_empty());
        assert!(lib.search("kẽm", 10).is_empty());
    }

    #[test]
    fn guide_front_matter() {
        let g = "+++\nslug = \"a\"\ntitle = \"A\"\nsummary = \"s\"\nsection = \"bo-y-te\"\nreviewed = \"2026-12-19\"\nrefs = [\"s1\"]\n+++\n# Hi\n";
        let lib = Library::from_files([("s.toml", SRC), ("g.md", g)]).unwrap();
        assert!(lib.guide("a").unwrap().html.contains("<h1>Hi</h1>"));
        assert!(Library::from_files([("g.md", "# no front matter")]).is_err());
    }
}
