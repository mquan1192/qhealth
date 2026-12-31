//! QHealth content: the model ([`model`]), the embedded files, loading with
//! validation ([`Library::load`]) and search ([`Library::search`]).
//!
//! All content is compiled into the binary from `content/`. Validation runs
//! in `cargo test` and again at start-up, so a broken reference never ships.

#![forbid(unsafe_code)]

pub mod cook;
pub mod emergency;
pub mod fit;
pub mod i18n;
pub mod law;
pub mod model;
mod search;
pub mod text;
mod words;

use std::collections::{BTreeMap, HashMap, HashSet};

pub use i18n::{Lang, is_vietnamese};
pub use model::*;

include!(concat!(env!("OUT_DIR"), "/files.rs"));

/// Every piece of content, indexed.
#[derive(Debug, Default)]
pub struct Library {
    pub lang: Lang,
    /// Interface texts by their Vietnamese; empty in the Vietnamese library.
    words: HashMap<String, String>,
    pub sources: Vec<Source>,
    pub nutrients: Vec<Nutrient>,
    pub foods: Vec<Food>,
    pub dishes: Vec<Dish>,
    pub recipes: Vec<Recipe>,
    pub stages: Vec<Stage>,
    pub medicines: Vec<Medicine>,
    pub supplements: Vec<Supplement>,
    pub channels: Vec<Channel>,
    pub videos: Vec<Video>,
    pub guides: Vec<Guide>,
    pub laws: law::Laws,
    entries: Vec<Entry>,
    index: search::Index,
    recipe_index: search::Index,
    recipe_traits: Vec<cook::Traits>,
    source_pos: HashMap<String, usize>,
}

/// Nutrition of one portion of a dish.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DishFacts {
    pub kcal: f64,
    /// Grams, as are the ones below.
    pub protein: f64,
    pub fat: f64,
    pub carb: f64,
    pub fibre: f64,
    /// Sodium of every ingredient, as table salt.
    pub salt: f64,
}

/// Grams of salt (NaCl) that hold one gram of sodium.
pub const SALT_PER_SODIUM: f64 = 2.54;

/// One search hit.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Entry {
    /// Section label shown in results (`Vitamin`, `Thực phẩm`).
    pub kind: String,
    pub title: String,
    pub url: String,
    pub summary: String,
}

impl Library {
    /// Recipes in one search of the whole site.
    pub const MAX_RECIPES: usize = 8;

    /// Loads the embedded files, in Vietnamese.
    pub fn load() -> Result<Self, Vec<String>> {
        Self::from_files(FILES.iter().copied())
    }

    /// The library in every shown language, in the order of [`Lang::SHOWN`].
    /// Translations of a hidden language are not read.
    pub fn load_all() -> Result<Vec<Self>, Vec<String>> {
        let mut libs = vec![Self::load()?];
        if Lang::SHOWN.len() > 1 {
            let cat = i18n::Catalog::from_files(FILES)?;
            for &lang in &Lang::SHOWN[1..] {
                libs.push(libs[0].localized(lang, &cat)?);
            }
        }
        Ok(libs)
    }

    /// Loads from (path, text) pairs; used by [`Self::load`] and tests.
    pub fn from_files<'a>(
        files: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<Self, Vec<String>> {
        let mut lib = Self::default();
        let mut errors = Vec::new();
        let mut laws = Vec::new();
        for (path, text) in files {
            // Translations are read by `i18n::Catalog`.
            if path.starts_with("i18n/") {
                continue;
            }
            if path.ends_with(".toml") {
                match toml::from_str::<FileDoc>(text) {
                    Ok(doc) => {
                        lib.sources.extend(doc.source);
                        lib.nutrients.extend(doc.nutrient);
                        lib.foods.extend(doc.food);
                        lib.dishes.extend(doc.dish);
                        lib.recipes.extend(doc.recipe);
                        lib.stages.extend(doc.stage);
                        lib.medicines.extend(doc.medicine);
                        lib.supplements.extend(doc.supplement);
                        lib.channels.extend(doc.channel);
                        lib.videos.extend(doc.video);
                        laws.extend(doc.law);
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
        lib.laws = law::Laws::new(laws);
        for g in &mut lib.guides {
            g.html = text::markdown(&g.body, &lib.laws);
        }
        for i in lib.nutrients.iter_mut().flat_map(|n| &mut n.intake) {
            i.sex = Intake::sex_of(&i.who);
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
    pub fn dish(&self, slug: &str) -> Option<&Dish> {
        self.dishes.iter().find(|d| d.slug == slug)
    }

    pub fn recipe(&self, slug: &str) -> Option<&Recipe> {
        self.recipes.iter().find(|r| r.slug == slug)
    }

    /// Nutrition of one portion: the sum over the ingredients of grams times
    /// the food's figures per 100 g.
    pub fn dish_facts(&self, d: &Dish) -> DishFacts {
        self.facts(d.ingredients.iter().map(|i| (i.food.as_str(), i.g)), 1.0)
    }

    /// Nutrition of one portion of a recipe.
    pub fn recipe_facts(&self, r: &Recipe) -> DishFacts {
        let eaten = r.items().filter_map(|i| Some((i.food.as_str(), i.g?)));
        self.facts(eaten, f64::from(r.servings))
    }

    fn facts<'a>(
        &self,
        eaten: impl Iterator<Item = (&'a str, f64)> + Clone,
        portions: f64,
    ) -> DishFacts {
        let total = |nutrient: &str| {
            let sum: f64 = eaten
                .clone()
                .map(|(food, g)| self.amount(food, g, nutrient))
                .sum();
            sum / portions
        };
        DishFacts {
            kcal: total("nang-luong"),
            protein: total("protein"),
            fat: total("lipid"),
            carb: total("glucid"),
            fibre: total("chat-xo"),
            salt: total("natri") * SALT_PER_SODIUM / 1000.0,
        }
    }

    /// How much of a nutrient one ingredient brings, in the nutrient's unit.
    pub fn ingredient_amount(&self, i: &Ingredient, nutrient: &str) -> f64 {
        self.amount(&i.food, i.g, nutrient)
    }

    /// How much of a nutrient some grams of a food bring.
    pub fn amount(&self, food: &str, g: f64, nutrient: &str) -> f64 {
        self.food(food)
            .and_then(|f| f.per_100g.get(nutrient))
            .map_or(0.0, |per| per * g / 100.0)
    }

    /// Recipes made with a food, in the order of the list.
    pub fn recipes_with<'a>(&'a self, food: &'a str) -> impl Iterator<Item = &'a Recipe> {
        self.recipes
            .iter()
            .filter(move |r| r.items().any(|i| i.food == food))
    }

    /// Dishes made with a food, in the order of the list.
    pub fn dishes_with<'a>(&'a self, food: &'a str) -> impl Iterator<Item = &'a Dish> {
        self.dishes
            .iter()
            .filter(move |d| d.ingredients.iter().any(|i| i.food == food))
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

    /// Foods ranked by their amount of `nutrient`, highest first. Baking
    /// powder is no source of calcium: a dish holds a few grams of it. For
    /// sodium those few grams count.
    pub fn foods_rich_in(&self, nutrient: &str, limit: usize) -> Vec<(&Food, f64)> {
        let mut list: Vec<_> = self
            .foods
            .iter()
            .filter_map(|f| f.per_100g.get(nutrient).map(|&v| (f, v)))
            .filter(|(f, v)| *v > 0.0 && (nutrient == "natri" || f.slug != "bot-noi"))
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

    /// Pages that answer a question in everyday words, best first (see
    /// [`search`]). Diacritics are optional.
    pub fn search(&self, query: &str, limit: usize) -> Vec<&Entry> {
        self.hits(query, limit, false)
    }

    /// Like [`Self::search`] while the visitor is still typing the last word.
    pub fn suggest(&self, query: &str, limit: usize) -> Vec<&Entry> {
        self.hits(query, limit, true)
    }

    fn hits(&self, query: &str, limit: usize, typing: bool) -> Vec<&Entry> {
        // Hundreds of recipes would push a food or an illness off the list.
        // The recipe list has its own search for all of them.
        let mut recipes = if typing { 4 } else { Self::MAX_RECIPES };
        self.index
            .search(query, usize::MAX, typing)
            .into_iter()
            .filter(|&i| {
                let recipe = self.index.is_recipe(i);
                let keep = !recipe || recipes > 0;
                recipes -= usize::from(recipe && keep);
                keep
            })
            .take(limit)
            .map(|i| &self.entries[i])
            .collect()
    }

    /// Nutrients worth ranking foods by: vitamins, minerals and the main
    /// parts of a meal that enough foods have a figure for.
    pub fn ranked_nutrients(&self) -> impl Iterator<Item = &Nutrient> {
        self.nutrients.iter().filter(|n| {
            let known = self
                .foods
                .iter()
                .filter(|f| f.per_100g.get(&n.slug).is_some_and(|v| *v > 0.0))
                .count();
            known >= 10
        })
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

        let mut numbers = HashSet::new();
        for l in self.laws.list() {
            if !numbers.insert(l.number.as_str()) {
                errors.push(format!("law {}: duplicate number", l.number));
            }
            if !is_day(&l.checked) {
                errors.push(format!("law {}: checked must be YYYY-MM-DD", l.number));
            }
        }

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
        let foods: HashSet<&str> = self.foods.iter().map(|f| f.slug.as_str()).collect();
        for d in &self.dishes {
            unique("dish", &d.slug, &mut errors);
            check_refs(&format!("dish {}", d.slug), &d.refs, &mut errors);
            if d.ingredients.is_empty() {
                errors.push(format!("dish {}: no ingredients", d.slug));
            }
            for i in &d.ingredients {
                if !foods.contains(i.food.as_str()) {
                    errors.push(format!("dish {}: unknown food {:?}", d.slug, i.food));
                }
                if !i.g.is_finite() || i.g <= 0.0 {
                    errors.push(format!("dish {}: {} needs grams > 0", d.slug, i.food));
                }
            }
        }
        for r in &self.recipes {
            unique("recipe", &r.slug, &mut errors);
            let what = format!("recipe {}", r.slug);
            check_refs(&what, &r.refs, &mut errors);
            let mut fail = |ok: bool, why: String| {
                if !ok {
                    errors.push(format!("{what}: {why}"));
                }
            };
            let v = &r.video;
            fail(r.servings > 0, "servings must be > 0".into());
            fail(!r.steps.is_empty(), "no steps".into());
            fail(r.work > 0, "work must be > 0 minutes".into());
            fail(
                !r.tools.is_empty() && !r.tips.is_empty(),
                "needs tools and tips".into(),
            );
            fail(
                is_video_id(&v.id),
                format!("video {:?} is not a YouTube id", v.id),
            );
            // The owner of the videos agreed on this condition.
            fail(
                !v.channel.is_empty() && !v.handle.is_empty(),
                "needs the channel's name".into(),
            );
            fail(
                v.channel_url.starts_with("https://www.youtube.com/"),
                "channel_url must start with https://www.youtube.com/".into(),
            );
            fail(
                v.channel_id.starts_with("UC") && v.channel_id.len() == 24,
                "channel_id must be a 24-character UC… id".into(),
            );
            fail(is_day(&v.viewed), "viewed must be YYYY-MM-DD".into());
            for i in r.items() {
                let known = i.food.is_empty() || foods.contains(i.food.as_str());
                fail(known, format!("unknown food {:?}", i.food));
                let g = i.g.map_or(i.food.is_empty(), |g| g.is_finite() && g > 0.0);
                fail(g, format!("{} needs grams > 0", i.name));
                // "1" and "{0} 2/3 cúp" would make "2 2/3 cúp" of a double batch.
                let split = i
                    .unit
                    .strip_prefix("{0} ")
                    .is_some_and(|u| u.starts_with(|c: char| c.is_ascii_digit()));
                fail(!split, format!("{}: the whole number goes in qty", i.name));
            }
            for l in &r.lighter {
                let used: f64 = r
                    .items()
                    .filter(|i| i.food == l.food)
                    .filter_map(|i| i.g)
                    .sum();
                fail(
                    l.g > 0.0 && l.g <= used,
                    format!("{:?} takes out more than there is", l.text),
                );
            }
            for s in &r.steps {
                fail(s.start < s.end, format!("step {:?}: start >= end", s.title));
                fail(!s.body.is_empty(), format!("step {:?}: no body", s.title));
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
            if !is_video_id(&v.id) {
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
            if day_number(&g.meta.reviewed).is_none() {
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

    /// Guides whose review is due on `today` ([`day_number`]): slug and days late.
    pub fn reviews_due(&self, today: i64) -> Vec<(&str, i64)> {
        self.guides
            .iter()
            .filter_map(|g| {
                let due = day_number(&g.meta.reviewed)? + review_days(&g.meta.section);
                (today > due).then_some((g.meta.slug.as_str(), today - due))
            })
            .collect()
    }

    fn build_index(&mut self) {
        let mut entries = Vec::new();
        let mut pages = Vec::new();
        let base = self.lang.base();
        let mut push = |kind: &str, url: String, summary: &str, mut page: search::Page| {
            entries.push(Entry {
                kind: self.t(kind).to_owned(),
                title: page.title.clone(),
                url: format!("{base}{url}"),
                summary: summary.to_owned(),
            });
            // In the kitchen "sốt" is a sauce: spelt "xốt" here, it does not
            // answer a question about a fever.
            if matches!(kind, "Thực phẩm" | "Món ăn" | "Nấu ăn") {
                for text in [
                    &mut page.title,
                    &mut page.names,
                    &mut page.summary,
                    &mut page.body,
                ] {
                    *text = text.replace("sốt", "xốt").replace("Sốt", "Xốt");
                }
            }
            pages.push(page);
        };
        for n in &self.nutrients {
            let kind = match n.group {
                NutrientGroup::Vitamin => "Vitamin",
                NutrientGroup::Mineral => "Chất khoáng",
                _ => "Dinh dưỡng",
            };
            let mut p = page(
                &n.name,
                [&n.aliases[..], std::slice::from_ref(&n.name_en)].concat(),
                &n.summary,
            );
            p.body = join(&[&n.roles, &n.food_sources, &n.deficiency, &n.excess, &n.tips]);
            push(kind, format!("/dinh-duong/{}", n.slug), &n.summary, p);
        }
        for f in &self.foods {
            let mut names = f.aliases.clone();
            names.extend([f.name_en.clone(), self.t(f.group.label()).to_owned()]);
            let mut p = page(&f.name, names, &f.summary);
            p.body = format!(
                "{} {}",
                f.notes.join(" "),
                self.t("calo kcal năng lượng thành phần dinh dưỡng")
            );
            push("Thực phẩm", format!("/thuc-pham/{}", f.slug), &f.summary, p);
        }
        for d in &self.dishes {
            let mut names = d.aliases.clone();
            names.push(d.name_en.clone());
            let mut p = page(&d.name, names, &d.summary);
            // Not the ingredients: "trứng" must lead to the egg first.
            p.body = self
                .t("calo kcal năng lượng món ăn khẩu phần bao nhiêu")
                .to_owned();
            push("Món ăn", format!("/mon-an/{}", d.slug), &d.summary, p);
        }
        for r in &self.recipes {
            let p = self.recipe_page(r);
            push("Nấu ăn", format!("/nau-an/{}", r.slug), &r.summary, p);
        }
        let ranked: Vec<(String, &Nutrient)> = self
            .ranked_nutrients()
            .map(|n| (self.f("Thực phẩm nhiều {0}", &[&lower_first(&n.name)]), n))
            .collect();
        for (title, n) in &ranked {
            let mut p = page(title, n.aliases.clone(), "");
            // "thực phẩm giàu sắt", "rau nào nhiều sắt", "quả nhiều kali".
            p.body = self.t("giàu rau quả thịt cá món ăn").to_owned();
            push(
                "Xếp hạng",
                format!("/thuc-pham?chat={}", n.slug),
                self.t("Xếp hạng thực phẩm theo lượng trong 100 g phần ăn được."),
                p,
            );
        }
        let titles: Vec<String> = self
            .stages
            .iter()
            .map(|s| format!("{} ({})", s.name, s.ages))
            .collect();
        for (i, s) in self.stages.iter().enumerate() {
            let mut p = page(&titles[i], Vec::new(), &s.summary);
            for a in &s.actions {
                p.summary = format!("{} {}", p.summary, a.title);
                p.body = format!(
                    "{} {} {} {}",
                    p.body,
                    self.t(a.kind.label()),
                    a.detail,
                    a.when
                );
            }
            let to = self.stages.get(i + 1).map_or(200.0, |n| n.from_years);
            p.ages = (s.from_years >= 0.0).then_some((s.from_years, to));
            push(
                "Theo độ tuổi",
                format!("/theo-tuoi/{}", s.slug),
                &s.summary,
                p,
            );
        }
        for m in &self.medicines {
            let mut names = m.aliases.clone();
            names.extend([m.name_en.clone(), m.group.clone()]);
            let mut p = page(&m.name, names, &m.summary);
            // Only what it is for: a warning that names a group of people or
            // an illness must not make the medicine look like the answer.
            p.body = m.uses.join(" ");
            p.called = [&m.name, &m.name_en, &m.aliases.join(", ")]
                .map(String::as_str)
                .join(", ");
            p.not_for_children = m.not_for_children;
            if m.second_choice {
                p.prior = 0.75;
            }
            push("Thuốc", format!("/thuoc/{}", m.slug), &m.summary, p);
        }
        for s in &self.supplements {
            let mut p = page(
                &s.name,
                [&s.aliases[..], std::slice::from_ref(&s.name_en)].concat(),
                &s.summary,
            );
            // Food and needs come before pills.
            p.prior = 0.9;
            p.body = join(&[&s.may_help, &s.not_shown, &s.cautions]);
            push(
                "Thực phẩm chức năng",
                format!("/thuc-pham-chuc-nang/{}", s.slug),
                &s.summary,
                p,
            );
        }
        for g in &self.guides {
            let mut p = page(
                &g.meta.title,
                vec![g.meta.keywords.clone()],
                &g.meta.summary,
            );
            // The introduction names every section; it answers no question.
            // A condition or question page names symptoms and medicines that
            // other pages are about: it is found by its title, summary and keywords.
            if !matches!(
                g.meta.section.as_str(),
                "gioi-thieu" | "benh" | "hoi-dap" | "khan-cap"
            ) {
                p.body.clone_from(&g.body);
            }
            push(
                match g.meta.section.as_str() {
                    "benh" => "Bệnh thường gặp",
                    "hoi-dap" => "Hỏi đáp",
                    "khan-cap" => "Khẩn cấp",
                    _ => "Hướng dẫn",
                },
                format!("/huong-dan/{}", g.meta.slug),
                &g.meta.summary,
                p,
            );
        }
        const BMI: &str = "Nhập chiều cao, cân nặng để biết thiếu cân, bình thường, thừa cân hay béo phì theo ngưỡng cho người châu Á.";
        let words = "bmi, béo phì, thừa cân, thiếu cân, cân nặng, cân nặng chuẩn, chiều cao, vòng bụng, vòng eo";
        push(
            "Công cụ",
            "/bmi".to_owned(),
            self.t(BMI),
            page(
                self.t("Tính chỉ số BMI"),
                vec![self.t(words).to_owned()],
                self.t(BMI),
            ),
        );
        for v in self.shown_videos() {
            push(
                "Video bác sĩ",
                format!("/bac-si#v-{}", v.id),
                &v.summary,
                page(&v.title, v.tags.clone(), &v.summary),
            );
        }
        let index = search::Index::build(&pages, self.lang);
        self.index = index;
        self.entries = entries;
        self.build_cook();
    }

    fn recipe_page(&self, r: &Recipe) -> search::Page {
        let mut names = r.aliases.clone();
        names.push(r.name_en.clone());
        let mut p = page(&r.name, names, &r.summary);
        p.recipe = true;
        // "tôm" leads to the food first, then to what to cook with it.
        p.prior = 0.75;
        // "cách làm gỏi", "nấu món thịt bò".
        p.body = format!(
            "{} {} {} {}",
            self.t("cách làm cách nấu công thức nấu ăn món ăn nguyên liệu"),
            self.t(r.group.label()),
            r.tags.join(" "),
            r.video.channel
        );
        p
    }
}

fn page(title: &str, names: Vec<String>, summary: &str) -> search::Page {
    search::Page {
        title: title.to_owned(),
        // A comma between names keeps them readable; pairs across names are
        // harmless.
        names: names.join(", "),
        called: String::new(),
        summary: summary.to_owned(),
        body: String::new(),
        ages: None,
        not_for_children: false,
        prior: 1.0,
        recipe: false,
    }
}

fn join(lists: &[&Vec<String>]) -> String {
    lists
        .iter()
        .flat_map(|l| l.iter())
        .cloned()
        .collect::<Vec<_>>()
        .join(" ")
}

/// "Sắt" → "sắt", but "DHA" and "Vitamin C" keep their capitals.
pub fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    match (c.next(), c.clone().next()) {
        (Some(a), Some(b)) if !b.is_uppercase() && !b.is_ascii_digit() => {
            a.to_lowercase().chain(c).collect()
        }
        _ => s.to_owned(),
    }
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
    let body = &rest[end + 5..];
    Ok(Guide {
        meta,
        // Made once the documents on QLaw are known.
        html: String::new(),
        body: body.to_owned(),
    })
}

fn is_slug(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && !s.ends_with('-')
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn is_video_id(s: &str) -> bool {
    s.len() == 11
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Days since 1970-01-01 of an ISO date ("2026-12-30").
pub fn day_number(iso: &str) -> Option<i64> {
    if !is_day(iso) {
        return None;
    }
    let n = |a: usize, b: usize| iso[a..b].parse::<i64>().ok();
    let (y, m, d) = (n(0, 4)?, n(5, 7)?, n(8, 10)?);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    // Howard Hinnant's days_from_civil: the year starts in March.
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

/// How many days a guide may go without a review. Official rules change fast,
/// the rest once a year.
fn review_days(section: &str) -> i64 {
    match section {
        "bo-y-te" | "khan-cap" => 180,
        _ => 365,
    }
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
        assert!(!lib.entries.is_empty());
    }

    #[test]
    fn a_review_falls_due() {
        assert_eq!(day_number("1970-01-01"), Some(0));
        assert_eq!(day_number("2000-03-01"), Some(11_017));
        assert_eq!(day_number("2026-13-01"), None);
        let from = day_number("2026-12-30").unwrap();
        assert_eq!(from - day_number("2025-12-30").unwrap(), 365);
        let lib = Library::load().unwrap();
        assert!(lib.reviews_due(from).is_empty());
        assert_eq!(lib.reviews_due(from + 3650).len(), lib.guides.len());
    }

    #[test]
    fn no_text_gives_one_emergency_number_alone() {
        let lib = Library::load().unwrap();
        for g in &lib.guides {
            let b = g.body.replace("**", "");
            for (i, _) in b.match_indices("ọi 115") {
                let rest = &b[i..];
                assert!(
                    rest.starts_with("ọi 115 hoặc 113") || rest.starts_with("ọi 115 (hay 113)"),
                    "{}: {}",
                    g.meta.slug,
                    rest.chars().take(40).collect::<String>()
                );
            }
        }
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
    fn dish_facts_add_up() {
        let food = r#"
[[food]]
slug = "bun"
name = "Bún"
group = "grain"
per_100g = { nang-luong = 100.0, natri = 100.0 }
refs = ["s1"]

[[nutrient]]
slug = "nang-luong"
name = "Năng lượng"
group = "energy"
unit = "kcal"
summary = "x"
refs = ["s1"]

[[nutrient]]
slug = "natri"
name = "Natri"
group = "mineral"
unit = "mg"
summary = "x"
refs = ["s1"]

[[dish]]
slug = "bun-tron"
name = "Bún trộn"
group = "noodle"
serving = "1 tô"
summary = "x"
ingredients = [{ food = "bun", g = 150.0 }, { food = "bun", g = 50.0 }]
refs = ["s1"]
"#;
        let lib = Library::from_files([("s.toml", SRC), ("f.toml", food)]).unwrap();
        let f = lib.dish_facts(lib.dish("bun-tron").unwrap());
        assert!((f.kcal - 200.0).abs() < 1e-9);
        assert!((f.salt - 0.508).abs() < 1e-9);
        let bad = food.replace("food = \"bun\", g = 50.0", "food = \"pho\", g = 0.0");
        let errs = Library::from_files([("s.toml", SRC), ("f.toml", &bad)]).unwrap_err();
        assert!(errs.iter().any(|e| e.contains("unknown food")), "{errs:?}");
        assert!(errs.iter().any(|e| e.contains("grams > 0")), "{errs:?}");
    }

    /// The one dish with a published figure: 350–400 kcal and almost 4 g of
    /// salt for 140 g of noodles and 100 g of beef (National Institute of
    /// Nutrition, source tp-vov-pho).
    #[test]
    fn beef_pho_is_near_the_published_figure() {
        let lib = Library::load().unwrap();
        let f = lib.dish_facts(lib.dish("pho-bo").unwrap());
        assert!((350.0..=400.0).contains(&f.kcal), "{f:?}");
        assert!((3.5..=4.0).contains(&f.salt), "{f:?}");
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
