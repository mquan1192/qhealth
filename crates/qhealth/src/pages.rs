//! Public pages. Every page is server-rendered; JavaScript only adds instant
//! search, the theme switch and click-to-load videos.

use askama::Template;
use axum::extract::{Path, Query};
use axum::http::StatusCode;
use axum::http::header::{CACHE_CONTROL, LOCATION};
use axum::response::{IntoResponse, Response};
use qhealth_content::law::Law;
use qhealth_content::*;
use serde::Deserialize;

use crate::app::{Site, html, is_local_path};
use crate::gate;
use crate::rail::{Near, with_toc};
use crate::sun::Sun;
use qhealth_content::emergency::{self, Topic};

/// Private: the HTML follows the visitor's choice of theme and text size, and
/// a proxy may not look at `Vary`.
pub const PAGE_CACHE: &str = "private, max-age=300";

/// What the layout needs on every page. Texts in the code and the templates
/// are Vietnamese; `t`, `f`, `f2` and `h` give them in the page's language.
pub struct Chrome<'a> {
    lib: &'a Library,
    pub lang: Lang,
    pub title: String,
    pub description: String,
    /// Which top navigation item is current (`dinh-duong`, `thuoc`…).
    pub nav: &'static str,
    /// The place of the switch (`auto`, `light`, `dark`) and the theme in use.
    pub choice: &'static str,
    pub theme: &'static str,
    /// Sunrise and sunset today, for `app.js`.
    pub sun: Sun,
    pub origin: &'a str,
    pub canonical: String,
    /// The path without the language: `/thuoc`, never `/en/thuoc`.
    pub path: String,
    /// Large text, chosen with the button in the header.
    pub large: bool,
    pub css: &'a str,
    pub js: &'a str,
    /// Shared by all QHome sites, copied unchanged from qhome-network.
    pub js_look: &'a str,
    pub js_menu: &'a str,
    pub icon: &'a str,
    pub icon_ios: &'a str,
    pub manifest: &'a str,
    /// The picture a messenger shows beside a shared link.
    pub og_image: &'a str,
    pub noindex: bool,
    /// Sign-in is set up: the page loads its script and has the hearts.
    pub account: bool,
    /// Guests see "Đăng nhập" and the hearts too.
    pub guests: bool,
    /// Keeps the place of the account button while nobody knows yet.
    pub likely_in: bool,
    pub q: String,
    /// Pages of the same group, for the rail.
    pub near: Vec<Near>,
}

/// One entry of the language switch.
pub struct LangLink {
    pub code: &'static str,
    pub name: &'static str,
    pub short: &'static str,
    pub href: String,
    pub current: bool,
}

impl Chrome<'_> {
    /// The top navigation, for the layout.
    pub fn nav_items(&self) -> &'static [NavItem] {
        &NAV
    }

    /// `<meta name="color-scheme">` for the theme in use. "only" keeps Chrome's
    /// Auto Dark Theme off the page. `app.js` writes the same values.
    pub fn color_scheme(&self) -> &'static str {
        if self.theme == "dark" {
            "only dark"
        } else {
            "only light"
        }
    }

    /// `<meta name="theme-color">`: the page's own background (`--bg` in
    /// `app.css`), so that the bar of a phone's browser is part of the page.
    /// `app.js` writes the same values.
    pub fn theme_color(&self) -> &'static str {
        if self.theme == "dark" {
            "#0f1513"
        } else {
            "#f6f4ee"
        }
    }

    /// The emergency numbers, one button for each.
    pub fn sos_numbers(&self) -> &'static [&'static str] {
        &emergency::NUMBERS
    }

    /// A date of the content the way it is read here: `30/12/2026`.
    pub fn day(&self, iso: impl AsRef<str>) -> String {
        day(iso.as_ref())
    }

    /// The version of this build (workspace `Cargo.toml`), for the footer.
    pub fn version(&self) -> &'static str {
        env!("CARGO_PKG_VERSION")
    }

    /// This page in every shown language, nothing when there is only one.
    /// A missing page leads to the home pages.
    pub fn langs(&self) -> Vec<LangLink> {
        let path = if self.path == "/404" { "/" } else { &self.path };
        if Lang::SHOWN.len() < 2 {
            return Vec::new();
        }
        Lang::SHOWN
            .iter()
            .map(|&l| LangLink {
                code: l.code(),
                name: l.name(),
                short: match l {
                    Lang::Vi => "VI",
                    Lang::En => "EN",
                    Lang::Ja => "日本",
                },
                href: format!("{}{path}", l.base()),
                current: l == self.lang,
            })
            .collect()
    }

    /// The path of this page with its language.
    pub fn here(&self) -> String {
        format!("{}{}", self.lang.base(), self.path)
    }

    pub fn vi_path(&self) -> &str {
        if self.path == "/404" { "/" } else { &self.path }
    }

    pub fn translated(&self) -> bool {
        self.lang != Lang::Vi
    }

    pub fn t<'t>(&'t self, vi: &'t str) -> &'t str {
        self.lib.t(vi)
    }

    pub fn f(&self, vi: &str, a: impl std::fmt::Display) -> String {
        self.lib.f(vi, &[&a.to_string()])
    }

    pub fn f2(&self, vi: &str, a: impl std::fmt::Display, b: impl std::fmt::Display) -> String {
        self.lib.f(vi, &[&a.to_string(), &b.to_string()])
    }

    /// A text with markup from the templates and `ui.toml`, never from a
    /// visitor. Links in it are written for the Vietnamese site; `{sos}` stands
    /// for the emergency numbers.
    pub fn h(&self, vi: &str) -> String {
        self.t(vi)
            .replace("href='/", &format!("href='{}/", self.lang.base()))
            .replace("{sos}", &emergency::numbers())
    }

    /// A text of ours as HTML, with links to QLaw where it names a legal
    /// document.
    pub fn law(&self, text: &str) -> String {
        self.lib.laws.html(text)
    }

    /// The document on QLaw that a source is a copy of.
    pub fn on_qlaw(&self, s: &Source) -> Option<&Law> {
        self.lib.laws.is_source(s)
    }

    /// The document on QLaw that a news article is about.
    pub fn about_law(&self, s: &Source) -> Option<&Law> {
        self.lib.laws.of_source(s)
    }

    /// A name inside a sentence.
    pub fn low(&self, name: &str) -> String {
        lower_first(name)
    }

    /// The language of the second name of an item: English on the
    /// Vietnamese pages, Vietnamese on the others.
    pub fn other(&self) -> &'static str {
        if self.translated() { "vi" } else { "en" }
    }

    /// ` lang="vi"` for Vietnamese text on a translated page, so that screen
    /// readers and browsers treat it right.
    pub fn mark(&self, s: impl AsRef<str>) -> &'static str {
        if is_vietnamese(s.as_ref()) {
            self.vi_attr()
        } else {
            ""
        }
    }

    pub fn vi_attr(&self) -> &'static str {
        if self.translated() {
            " lang=\"vi\""
        } else {
            ""
        }
    }

    /// The key of a dish for its heart (account.rs).
    pub fn dish(&self, kind: &str, slug: &str) -> String {
        format!("{kind}/{slug}")
    }

    pub fn num(&self, v: &f64) -> String {
        self.lang.num(*v)
    }

    /// The decimal separator.
    pub fn point(&self) -> &'static str {
        if self.translated() { "." } else { "," }
    }
}

/// `2026-12-30` as `30/12/2026`, `2026-12` as `12/2026`; anything else, such as
/// a year or `2020–2025`, stays.
pub fn day(iso: &str) -> String {
    let number = |s: &str, len: usize| s.len() == len && s.bytes().all(|b| b.is_ascii_digit());
    match iso.split('-').collect::<Vec<_>>()[..] {
        [y, m, d] if number(y, 4) && number(m, 2) && number(d, 2) => format!("{d}/{m}/{y}"),
        [y, m] if number(y, 4) && number(m, 2) => format!("{m}/{y}"),
        _ => iso.to_owned(),
    }
}

pub struct NavItem {
    pub key: &'static str,
    pub href: &'static str,
    pub label: &'static str,
}

/// The top navigation, in order.
pub const NAV: [NavItem; 9] = [
    NavItem {
        key: "dinh-duong",
        href: "/dinh-duong",
        label: "Dinh dưỡng",
    },
    NavItem {
        key: "thuc-pham",
        href: "/thuc-pham",
        label: "Thực phẩm",
    },
    NavItem {
        key: "nau-an",
        href: "/nau-an",
        label: "Công thức nấu ăn",
    },
    NavItem {
        key: "theo-tuoi",
        href: "/theo-tuoi",
        label: "Theo độ tuổi",
    },
    NavItem {
        key: "benh",
        href: "/benh",
        label: "Bệnh",
    },
    NavItem {
        key: "thuoc",
        href: "/thuoc",
        label: "Thuốc",
    },
    NavItem {
        key: "tpcn",
        href: "/thuc-pham-chuc-nang",
        label: "Thực phẩm chức năng",
    },
    NavItem {
        key: "bo-y-te",
        href: "/bo-y-te",
        label: "Bộ Y tế",
    },
    NavItem {
        key: "bac-si",
        href: "/bac-si",
        label: "Kênh bác sĩ",
    },
];

/// The layout for one page. `title` and `description` are texts of the
/// interface in Vietnamese, or already in the page's language.
pub fn chrome<'a>(
    s: &'a Site,
    title: impl AsRef<str>,
    description: impl AsRef<str>,
    nav: &'static str,
    path: impl Into<String>,
) -> Chrome<'a> {
    let path = path.into();
    let lib = s.lib();
    let (choice, theme, sun) = s.theme();
    Chrome {
        lib,
        lang: s.lang,
        title: lib.t(title.as_ref()).to_owned(),
        description: lib.t(description.as_ref()).to_owned(),
        nav,
        choice,
        theme,
        sun,
        origin: &s.cfg.public_origin,
        canonical: format!("{}{}{path}", s.cfg.public_origin, s.lang.base()),
        path,
        large: s.large_text(),
        css: s.assets.url("css/app.css"),
        js: s.assets.url("js/app.js"),
        js_look: s.assets.url("js/qhome-ui.js"),
        js_menu: s.assets.url("js/menu.js"),
        icon: s.assets.url("static/favicon.svg"),
        icon_ios: s.assets.url("static/apple-touch-icon.png"),
        manifest: s.assets.url("static/site.webmanifest"),
        og_image: s.assets.url("static/chia-se.png"),
        noindex: false,
        account: s.account.is_some(),
        guests: s.account.as_ref().is_some_and(|a| a.guests),
        likely_in: s.likely_signed_in(),
        q: String::new(),
        near: Vec::new(),
    }
}

impl Chrome<'_> {
    /// Sets the pages of the same group: (slug, label) under `dir`.
    pub fn set_near<'x>(&mut self, dir: &str, items: impl Iterator<Item = (&'x str, &'x str)>) {
        self.near = items
            .map(|(slug, label)| {
                let href = format!("{dir}/{slug}");
                Near {
                    current: href == self.path,
                    label: label.to_owned(),
                    href,
                }
            })
            .collect();
        // Alone in its group: nothing to offer.
        if self.near.iter().all(|n| n.current) {
            self.near.clear();
        }
    }
}

/// Renders a page that has a rail.
pub fn with_rail(s: &Site, page: impl Template) -> Result<String, askama::Error> {
    page.render()
        .map(|body| with_toc(body, s.lib().t("Trong trang này")))
}

// ---------------------------------------------------------------- home

#[derive(Template)]
#[template(path = "home.html")]
struct HomePage<'a> {
    page: Chrome<'a>,
    lib: &'a Library,
    stages: &'a [Stage],
    recipes: Vec<crate::recipe_list::RecipeCard<'a>>,
}

/// Recipes shown on the home page.
const HOME_RECIPES: usize = 4;

pub async fn home(s: Site) -> Response {
    let page = chrome(
        &s,
        "QHealth: sổ tay sức khỏe gia đình",
        "Dinh dưỡng, thực phẩm, thuốc, thực phẩm chức năng và việc cần làm theo từng độ tuổi, có nguồn Bộ Y tế.",
        "",
        "/",
    );
    html(
        StatusCode::OK,
        HomePage {
            page,
            lib: s.lib(),
            stages: &s.lib().stages,
            recipes: crate::recipe_list::sample(&s, HOME_RECIPES),
        }
        .render(),
        PAGE_CACHE,
    )
}

#[derive(Template)]
#[template(path = "sections.html")]
struct SectionsPage<'a> {
    page: Chrome<'a>,
    lib: &'a Library,
    stages: &'a [Stage],
}

/// Every section on one page, for the tab bar of phones.
pub async fn sections(s: Site) -> Response {
    let page = chrome(
        &s,
        "Tất cả các mục",
        "Các mục của QHealth: khẩn cấp, dinh dưỡng, thực phẩm, món ăn, bệnh, thuốc, độ tuổi và công cụ.",
        "",
        "/muc",
    );
    let lib = s.lib();
    let stages = &lib.stages;
    html(
        StatusCode::OK,
        SectionsPage { page, lib, stages }.render(),
        PAGE_CACHE,
    )
}

// ---------------------------------------------------------------- nutrients

pub struct NutrientGroupView<'a> {
    pub label: &'static str,
    pub key: &'static str,
    pub items: Vec<&'a Nutrient>,
}

#[derive(Template)]
#[template(path = "nutrients.html")]
struct NutrientsPage<'a> {
    page: Chrome<'a>,
    groups: Vec<NutrientGroupView<'a>>,
}

pub async fn nutrients(s: Site) -> Response {
    let groups = NutrientGroup::ALL
        .iter()
        .map(|&g| NutrientGroupView {
            label: g.label(),
            key: g.key(),
            items: s.lib().nutrients.iter().filter(|n| n.group == g).collect(),
        })
        .filter(|g| !g.items.is_empty())
        .collect();
    let page = chrome(
        &s,
        "Các chất dinh dưỡng",
        "Năng lượng, đạm, béo, bột đường, chất xơ, vitamin và chất khoáng: vai trò, nhu cầu khuyến nghị, nguồn thực phẩm.",
        "dinh-duong",
        "/dinh-duong",
    );
    html(
        StatusCode::OK,
        NutrientsPage { page, groups }.render(),
        PAGE_CACHE,
    )
}

#[derive(Template)]
#[template(path = "nutrient.html")]
struct NutrientPage<'a> {
    page: Chrome<'a>,
    n: &'a Nutrient,
    group: &'static str,
    rich: Vec<(&'a Food, String)>,
    supplements: Vec<&'a Supplement>,
    refs: Vec<&'a Source>,
    lib: &'a Library,
}

impl NutrientPage<'_> {
    fn intake_ref(&self, i: &Intake) -> String {
        let id = if i.r#ref.is_empty() {
            self.n.refs.first().map(String::as_str).unwrap_or("")
        } else {
            i.r#ref.as_str()
        };
        self.lib
            .source(id)
            .map(|s| s.publisher.clone())
            .unwrap_or_default()
    }
}

pub async fn nutrient(s: Site, Path(slug): Path<String>) -> Response {
    let Some(n) = s.lib().nutrient(&slug) else {
        return missing(&s);
    };
    let rich = s
        .lib()
        .foods_rich_in(&n.slug, 8)
        .into_iter()
        .map(|(f, v)| (f, format!("{} {}", s.lang.num(v), n.unit)))
        .collect();
    let mut page = chrome(
        &s,
        s.lib().f("{0}: vai trò và nhu cầu mỗi ngày", &[&n.name]),
        n.summary.clone(),
        "dinh-duong",
        format!("/dinh-duong/{}", n.slug),
    );
    page.set_near(
        "/dinh-duong",
        s.lib()
            .nutrients
            .iter()
            .filter(|o| o.group == n.group)
            .map(|o| (o.slug.as_str(), o.name.as_str())),
    );
    let p = NutrientPage {
        page,
        n,
        group: n.group.label(),
        rich,
        supplements: s.lib().supplements_for(&n.slug).collect(),
        refs: s.lib().sources_of(&n.refs),
        lib: s.lib(),
    };
    html(StatusCode::OK, with_rail(&s, p), PAGE_CACHE)
}

// ---------------------------------------------------------------- foods

#[derive(Deserialize)]
pub struct FoodsQuery {
    /// Slug of the nutrient to rank by.
    #[serde(default)]
    chat: String,
}

/// Foods in order of one nutrient.
pub struct RankView<'a> {
    pub n: &'a Nutrient,
    pub rows: Vec<RankRow<'a>>,
}

pub struct RankRow<'a> {
    pub food: &'a Food,
    pub group: &'static str,
    pub amount: String,
}

pub struct FoodGroupView<'a> {
    pub label: &'static str,
    pub items: Vec<FoodRow<'a>>,
}

pub struct FoodRow<'a> {
    pub food: &'a Food,
    pub energy: String,
    pub protein: String,
}

#[derive(Template)]
#[template(path = "foods.html")]
struct FoodsPage<'a> {
    page: Chrome<'a>,
    groups: Vec<FoodGroupView<'a>>,
    choices: Vec<&'a Nutrient>,
    rank: Option<RankView<'a>>,
}

impl FoodsPage<'_> {
    fn picked(&self, n: &Nutrient) -> bool {
        self.rank.as_ref().is_some_and(|r| r.n.slug == n.slug)
    }
}

fn per(lang: Lang, f: &Food, key: &str) -> String {
    f.per_100g
        .get(key)
        .map(|v| lang.num(*v))
        .unwrap_or_else(|| "–".into())
}

pub async fn foods(s: Site, Query(q): Query<FoodsQuery>) -> Response {
    let choices: Vec<&Nutrient> = s.lib().ranked_nutrients().collect();
    let rank = choices
        .iter()
        .find(|n| n.slug == q.chat)
        .map(|&n| RankView {
            n,
            rows: s
                .lib()
                .foods_rich_in(&n.slug, usize::MAX)
                .into_iter()
                .map(|(food, v)| RankRow {
                    food,
                    group: food.group.label(),
                    amount: s.lang.num(v),
                })
                .collect(),
        });
    let groups = FoodGroup::ALL
        .iter()
        .map(|&g| FoodGroupView {
            label: g.label(),
            items: s
                .lib()
                .foods
                .iter()
                .filter(|f| f.group == g)
                .map(|f| FoodRow {
                    food: f,
                    energy: per(s.lang, f, "nang-luong"),
                    protein: per(s.lang, f, "protein"),
                })
                .collect(),
        })
        .filter(|g| !g.items.is_empty())
        .collect();
    let (title, path) = match &rank {
        Some(r) => (
            s.lib().f("Thực phẩm nhiều {0}", &[&lower_first(&r.n.name)]),
            format!("/thuc-pham?chat={}", r.n.slug),
        ),
        None => (
            "Thực phẩm và thành phần dinh dưỡng".to_owned(),
            "/thuc-pham".to_owned(),
        ),
    };
    let page = chrome(
        &s,
        title,
        "Thành phần dinh dưỡng trong 100 g phần ăn được của thực phẩm quen thuộc ở Việt Nam.",
        "thuc-pham",
        path,
    );
    html(
        StatusCode::OK,
        FoodsPage {
            page,
            groups,
            choices,
            rank,
        }
        .render(),
        PAGE_CACHE,
    )
}

pub struct CompositionRow<'a> {
    pub nutrient: &'a Nutrient,
    pub value: String,
}

#[derive(Template)]
#[template(path = "food.html")]
struct FoodPage<'a> {
    page: Chrome<'a>,
    f: &'a Food,
    dishes: Vec<&'a Dish>,
    recipes: Vec<&'a Recipe>,
    group: &'static str,
    rows: Vec<CompositionRow<'a>>,
    refs: Vec<&'a Source>,
}

pub async fn food(s: Site, Path(slug): Path<String>) -> Response {
    let Some(f) = s.lib().food(&slug) else {
        return missing(&s);
    };
    // Rows in the order of the nutrient list, not alphabetical.
    let rows = s
        .lib()
        .nutrients
        .iter()
        .filter_map(|n| {
            f.per_100g.get(&n.slug).map(|v| CompositionRow {
                nutrient: n,
                value: s.lang.num(*v),
            })
        })
        .collect();
    let summary = if f.summary.is_empty() {
        s.lib()
            .f("Thành phần dinh dưỡng của {0} trong 100 g.", &[&f.name])
    } else {
        f.summary.clone()
    };
    let mut page = chrome(
        &s,
        f.name.clone(),
        summary,
        "thuc-pham",
        format!("/thuc-pham/{}", f.slug),
    );
    page.set_near(
        "/thuc-pham",
        s.lib()
            .foods
            .iter()
            .filter(|o| o.group == f.group)
            .map(|o| (o.slug.as_str(), o.name.as_str())),
    );
    html(
        StatusCode::OK,
        with_rail(
            &s,
            FoodPage {
                page,
                f,
                dishes: s.lib().dishes_with(&f.slug).collect(),
                recipes: s.lib().recipes_with(&f.slug).collect(),
                group: f.group.label(),
                rows,
                refs: s.lib().sources_of(&f.refs),
            },
        ),
        PAGE_CACHE,
    )
}

// ---------------------------------------------------------------- dishes

/// The facts of a dish as printed: an estimate, so no false precision.
pub struct FactsView {
    pub kcal: String,
    pub protein: String,
    pub fat: String,
    pub carb: String,
    pub fibre: String,
    pub salt: String,
}

impl FactsView {
    pub fn of(s: &Site, d: &Dish) -> Self {
        let f = s.lib().dish_facts(d);
        let n = |v: f64| s.lang.num(v);
        Self {
            kcal: n((f.kcal / 10.0).round() * 10.0),
            protein: n(f.protein.round()),
            fat: n(f.fat.round()),
            carb: n(f.carb.round()),
            fibre: n(f.fibre.round()),
            salt: n((f.salt * 10.0).round() / 10.0),
        }
    }
}

pub struct DishRow<'a> {
    pub dish: &'a Dish,
    pub facts: FactsView,
}

pub struct DishGroupView<'a> {
    pub label: &'static str,
    pub items: Vec<DishRow<'a>>,
}

#[derive(Template)]
#[template(path = "dishes.html")]
struct DishesPage<'a> {
    page: Chrome<'a>,
    groups: Vec<DishGroupView<'a>>,
}

pub async fn dishes(s: Site) -> Response {
    let groups = DishGroup::ALL
        .iter()
        .map(|&g| DishGroupView {
            label: g.label(),
            items: s
                .lib()
                .dishes
                .iter()
                .filter(|d| d.group == g)
                .map(|dish| DishRow {
                    dish,
                    facts: FactsView::of(&s, dish),
                })
                .collect(),
        })
        .filter(|g| !g.items.is_empty())
        .collect();
    let page = chrome(
        &s,
        "Món ăn Việt bao nhiêu calo?",
        "Calo, đạm và muối ước tính của một phần phở, bún, cơm, bánh mì và món ăn gia đình quen thuộc.",
        "thuc-pham",
        "/mon-an",
    );
    html(
        StatusCode::OK,
        DishesPage { page, groups }.render(),
        PAGE_CACHE,
    )
}

pub struct IngredientRow<'a> {
    pub food: &'a Food,
    pub label: &'a str,
    pub grams: String,
    pub kcal: String,
}

#[derive(Template)]
#[template(path = "dish.html")]
struct DishPage<'a> {
    page: Chrome<'a>,
    d: &'a Dish,
    group: &'static str,
    facts: FactsView,
    top_energy: &'a str,
    /// Empty when the portion has next to no salt.
    top_salt: Option<&'a str>,
    rows: Vec<IngredientRow<'a>>,
    refs: Vec<&'a Source>,
}

pub async fn dish(s: Site, Path(slug): Path<String>) -> Response {
    let lib = s.lib();
    let Some(d) = lib.dish(&slug) else {
        return missing(&s);
    };
    let top = |nutrient: &str| {
        d.ingredients
            .iter()
            .max_by(|a, b| {
                lib.ingredient_amount(a, nutrient)
                    .total_cmp(&lib.ingredient_amount(b, nutrient))
            })
            .and_then(|i| lib.food(&i.food))
            .map_or("", |f| f.name.as_str())
    };
    let rows = d
        .ingredients
        .iter()
        .filter_map(|i| {
            Some(IngredientRow {
                food: lib.food(&i.food)?,
                label: &i.label,
                grams: s.lang.num(i.g),
                kcal: s.lang.num(lib.ingredient_amount(i, "nang-luong").round()),
            })
        })
        .collect();
    let facts = FactsView::of(&s, d);
    let title = lib.f("{0}: bao nhiêu calo?", &[&d.name]);
    let about = lib.f(
        "{0}, {1}: khoảng {2} kcal, {3} g đạm, {4} g muối. Ước tính từ nguyên liệu.",
        &[
            &d.name,
            &d.serving,
            &facts.kcal,
            &facts.protein,
            &facts.salt,
        ],
    );
    let mut page = chrome(&s, title, about, "thuc-pham", format!("/mon-an/{}", d.slug));
    page.set_near(
        "/mon-an",
        s.lib()
            .dishes
            .iter()
            .filter(|o| o.group == d.group)
            .map(|o| (o.slug.as_str(), o.name.as_str())),
    );
    html(
        StatusCode::OK,
        with_rail(
            &s,
            DishPage {
                page,
                d,
                group: d.group.label(),
                top_energy: top("nang-luong"),
                top_salt: (lib.dish_facts(d).salt >= 0.5).then(|| top("natri")),
                facts,
                rows,
                refs: lib.sources_of(&d.refs),
            },
        ),
        PAGE_CACHE,
    )
}

// ---------------------------------------------------------------- life stages

#[derive(Template)]
#[template(path = "stages.html")]
struct StagesPage<'a> {
    page: Chrome<'a>,
    stages: &'a [Stage],
}

pub async fn stages(s: Site) -> Response {
    let page = chrome(
        &s,
        "Theo độ tuổi: cần làm gì để phòng bệnh",
        "Tiêm chủng, khám định kỳ, tầm soát, dinh dưỡng và vận động cho từng giai đoạn của đời người.",
        "theo-tuoi",
        "/theo-tuoi",
    );
    html(
        StatusCode::OK,
        StagesPage {
            page,
            stages: &s.lib().stages,
        }
        .render(),
        PAGE_CACHE,
    )
}

#[derive(Template)]
#[template(path = "stage.html")]
struct StagePage<'a> {
    page: Chrome<'a>,
    st: &'a Stage,
    prev: Option<&'a Stage>,
    next: Option<&'a Stage>,
    /// Empty: each action names its own sources.
    refs: Vec<&'a Source>,
    lib: &'a Library,
}

impl<'a> StagePage<'a> {
    fn action_sources(&self, a: &'a Action) -> Vec<&'a Source> {
        self.lib.sources_of(&a.refs)
    }
}

pub async fn stage(s: Site, Path(slug): Path<String>) -> Response {
    let list = &s.lib().stages;
    let Some(pos) = list.iter().position(|st| st.slug == slug) else {
        return missing(&s);
    };
    let st = &list[pos];
    let mut page = chrome(
        &s,
        format!("{} ({})", st.name, st.ages),
        st.summary.clone(),
        "theo-tuoi",
        format!("/theo-tuoi/{}", st.slug),
    );
    page.set_near(
        "/theo-tuoi",
        list.iter().map(|o| (o.slug.as_str(), o.ages.as_str())),
    );
    let p = StagePage {
        page,
        st,
        prev: pos.checked_sub(1).and_then(|i| list.get(i)),
        next: list.get(pos + 1),
        refs: Vec::new(),
        lib: s.lib(),
    };
    html(StatusCode::OK, with_rail(&s, p), PAGE_CACHE)
}

// ---------------------------------------------------------------- medicines

#[derive(Template)]
#[template(path = "medicines.html")]
struct MedicinesPage<'a> {
    page: Chrome<'a>,
    groups: Vec<(String, Vec<&'a Medicine>)>,
}

#[derive(Deserialize)]
pub struct MedicinesQuery {
    /// Where to go once inside, e.g. back to a search.
    #[serde(default)]
    ve: String,
}

pub async fn medicines(s: Site, Query(q): Query<MedicinesQuery>) -> Response {
    if let Err(shut) = gate::pass(&s, &gate::MEDICINES).await {
        return gate::ask(&s, &gate::MEDICINES, shut, StatusCode::OK, &q.ve);
    }
    if is_local_path(&q.ve) {
        let to = [(LOCATION, q.ve.as_str()), (CACHE_CONTROL, gate::CACHE)];
        return (StatusCode::SEE_OTHER, to).into_response();
    }
    let mut groups: Vec<(String, Vec<&Medicine>)> = Vec::new();
    for m in &s.lib().medicines {
        match groups.iter_mut().find(|(g, _)| *g == m.group) {
            Some((_, list)) => list.push(m),
            None => groups.push((m.group.clone(), vec![m])),
        }
    }
    let page = chrome(
        &s,
        "Thuốc thường gặp trong gia đình",
        "Công dụng, lưu ý và nhóm thuốc kê đơn hay không kê đơn. Không thay cho chỉ định của bác sĩ.",
        "thuoc",
        "/thuoc",
    );
    gate::noindex(html(
        StatusCode::OK,
        MedicinesPage { page, groups }.render(),
        gate::CACHE,
    ))
}

#[derive(Template)]
#[template(path = "medicine.html")]
struct MedicinePage<'a> {
    page: Chrome<'a>,
    m: &'a Medicine,
    refs: Vec<&'a Source>,
}

pub async fn medicine(s: Site, Path(slug): Path<String>) -> Response {
    let free = gate::OPEN_MEDICINES.contains(&slug.as_str());
    if !free && let Err(shut) = gate::pass(&s, &gate::MEDICINES).await {
        let back = format!("{}/thuoc/{slug}", s.lang.base());
        return gate::ask(&s, &gate::MEDICINES, shut, StatusCode::OK, &back);
    }
    let Some(m) = s.lib().medicine(&slug) else {
        return missing(&s);
    };
    let mut page = chrome(
        &s,
        m.name.clone(),
        m.summary.clone(),
        "thuoc",
        format!("/thuoc/{}", m.slug),
    );
    // An open page is the same for everyone, so it names only open medicines.
    page.set_near(
        "/thuoc",
        s.lib()
            .medicines
            .iter()
            .filter(|o| {
                if free {
                    gate::OPEN_MEDICINES.contains(&o.slug.as_str())
                } else {
                    o.group == m.group
                }
            })
            .map(|o| (o.slug.as_str(), o.name.as_str())),
    );
    let refs = s.lib().sources_of(&m.refs);
    let body = with_rail(&s, MedicinePage { page, m, refs });
    if free {
        return html(StatusCode::OK, body, PAGE_CACHE);
    }
    gate::noindex(html(StatusCode::OK, body, gate::CACHE))
}

// ---------------------------------------------------------------- supplements

#[derive(Template)]
#[template(path = "supplements.html")]
struct SupplementsPage<'a> {
    page: Chrome<'a>,
    items: Vec<&'a Supplement>,
}

pub async fn supplements(s: Site) -> Response {
    let mut items: Vec<&Supplement> = s.lib().supplements.iter().collect();
    items.sort_by(|a, b| {
        a.evidence
            .cmp(&b.evidence)
            .then_with(|| a.name.cmp(&b.name))
    });
    let page = chrome(
        &s,
        "Thực phẩm chức năng: cái nào có bằng chứng?",
        "Vitamin, khoáng chất và thực phẩm bảo vệ sức khỏe phổ biến, xếp theo mức bằng chứng khoa học.",
        "tpcn",
        "/thuc-pham-chuc-nang",
    );
    html(
        StatusCode::OK,
        SupplementsPage { page, items }.render(),
        PAGE_CACHE,
    )
}

#[derive(Template)]
#[template(path = "supplement.html")]
struct SupplementPage<'a> {
    page: Chrome<'a>,
    sp: &'a Supplement,
    nutrient: Option<&'a Nutrient>,
    refs: Vec<&'a Source>,
}

pub async fn supplement(s: Site, Path(slug): Path<String>) -> Response {
    let Some(sp) = s.lib().supplement(&slug) else {
        return missing(&s);
    };
    let mut page = chrome(
        &s,
        s.lib().f("{0}: thực phẩm chức năng", &[&sp.name]),
        sp.summary.clone(),
        "tpcn",
        format!("/thuc-pham-chuc-nang/{}", sp.slug),
    );
    page.set_near(
        "/thuc-pham-chuc-nang",
        s.lib()
            .supplements
            .iter()
            .map(|o| (o.slug.as_str(), o.name.as_str())),
    );
    html(
        StatusCode::OK,
        with_rail(
            &s,
            SupplementPage {
                page,
                sp,
                nutrient: s.lib().nutrient(&sp.nutrient),
                refs: s.lib().sources_of(&sp.refs),
            },
        ),
        PAGE_CACHE,
    )
}

// ---------------------------------------------------------------- videos

pub struct ChannelView<'a> {
    pub c: &'a Channel,
    pub videos: Vec<&'a Video>,
}

#[derive(Template)]
#[template(path = "videos.html")]
struct VideosPage<'a> {
    page: Chrome<'a>,
    channels: Vec<ChannelView<'a>>,
    any_videos: bool,
}

pub async fn videos(s: Site) -> Response {
    let mut channels: Vec<ChannelView> = s
        .lib()
        .channels
        .iter()
        .map(|c| ChannelView {
            c,
            videos: s
                .lib()
                .shown_videos()
                .filter(|v| v.channel == c.slug)
                .collect(),
        })
        .collect();
    channels.sort_by(|a, b| {
        a.c.trust
            .cmp(&b.c.trust)
            .then_with(|| b.videos.len().cmp(&a.videos.len()))
    });
    let page = chrome(
        &s,
        "Kênh sức khỏe được chọn",
        "Kênh YouTube của cơ quan y tế, bệnh viện và bác sĩ có danh tính rõ ràng, kèm mức độ tin cậy.",
        "bac-si",
        "/bac-si",
    );
    html(
        StatusCode::OK,
        VideosPage {
            page,
            any_videos: channels.iter().any(|cv| !cv.videos.is_empty()),
            channels,
        }
        .render(),
        PAGE_CACHE,
    )
}

// ---------------------------------------------------------------- guides

#[derive(Template)]
#[template(path = "moh.html")]
struct MohPage<'a> {
    page: Chrome<'a>,
    guides: Vec<&'a Guide>,
}

pub async fn moh(s: Site) -> Response {
    let page = chrome(
        &s,
        "Khuyến cáo của Bộ Y tế",
        "Tháp dinh dưỡng, lời khuyên dinh dưỡng hợp lý, giới hạn muối và đường, tiêm chủng và khám sức khỏe theo hướng dẫn chính thức.",
        "bo-y-te",
        "/bo-y-te",
    );
    html(
        StatusCode::OK,
        MohPage {
            page,
            guides: s.lib().guides_in("bo-y-te").collect(),
        }
        .render(),
        PAGE_CACHE,
    )
}

#[derive(Template)]
#[template(path = "conditions.html")]
struct ConditionsPage<'a> {
    page: Chrome<'a>,
    guides: Vec<&'a Guide>,
    questions: Vec<&'a Guide>,
}

pub async fn conditions(s: Site) -> Response {
    let page = chrome(
        &s,
        "Bệnh thường gặp: ăn gì, làm gì, khi nào đi khám",
        "Ăn uống khi bị tiểu đường, tăng huyết áp, mỡ máu, gan nhiễm mỡ, gút; giảm cân an toàn; dấu hiệu nguy hiểm của sốt xuất huyết, tay chân miệng, cúm và sởi; phòng ngừa HPV.",
        "benh",
        "/benh",
    );
    html(
        StatusCode::OK,
        ConditionsPage {
            page,
            guides: s.lib().guides_in("benh").collect(),
            questions: s.lib().guides_in("hoi-dap").collect(),
        }
        .render(),
        PAGE_CACHE,
    )
}

#[derive(Template)]
#[template(path = "guide.html")]
struct GuidePage<'a> {
    page: Chrome<'a>,
    g: &'a Guide,
    /// The parts of the emergency page, to jump to.
    topics: &'static [Topic],
    refs: Vec<&'a Source>,
}

pub async fn guide(s: Site, Path(slug): Path<String>) -> Response {
    let Some(g) = s.lib().guide(&slug) else {
        return missing(&s);
    };
    let nav = match g.meta.section.as_str() {
        "bo-y-te" => "bo-y-te",
        "benh" | "hoi-dap" => "benh",
        "khan-cap" => "khan-cap",
        _ => "",
    };
    let mut page = chrome(
        &s,
        g.meta.title.clone(),
        g.meta.summary.clone(),
        nav,
        format!("/huong-dan/{}", g.meta.slug),
    );
    page.set_near(
        "/huong-dan",
        s.lib()
            .guides
            .iter()
            .filter(|o| o.meta.section == g.meta.section)
            .map(|o| (o.meta.slug.as_str(), o.meta.title.as_str())),
    );
    html(
        StatusCode::OK,
        with_rail(
            &s,
            GuidePage {
                page,
                g,
                topics: if nav == "khan-cap" {
                    &emergency::TOPICS
                } else {
                    &[]
                },
                refs: s.lib().sources_of(&g.meta.refs),
            },
        ),
        PAGE_CACHE,
    )
}

// ---------------------------------------------------------------- sources

#[derive(Template)]
#[template(path = "sources.html")]
struct SourcesPage<'a> {
    page: Chrome<'a>,
    groups: Vec<(&'static str, Vec<&'a Source>)>,
}

/// Source ids start with the section that cites them.
const SOURCE_GROUPS: [(&str, &str); 8] = [
    ("kc-", "Khẩn cấp và sơ cứu"),
    ("dd-", "Dinh dưỡng"),
    ("tp-", "Thực phẩm"),
    ("yt-", "Độ tuổi, tiêm chủng và hướng dẫn của Bộ Y tế"),
    ("bn-", "Bệnh thường gặp"),
    ("th-", "Thuốc và thực phẩm chức năng"),
    ("vd-", "Kênh bác sĩ"),
    ("cc-", "Công cụ"),
];

pub async fn sources(s: Site) -> Response {
    let mut sources: Vec<&Source> = s.lib().sources.iter().collect();
    sources.sort_by(|a, b| {
        a.publisher
            .cmp(&b.publisher)
            .then_with(|| a.title.cmp(&b.title))
    });
    let mut groups: Vec<(&str, Vec<&Source>)> = Vec::new();
    for (prefix, label) in SOURCE_GROUPS {
        let (here, rest) = sources.into_iter().partition(|s| s.id.starts_with(prefix));
        sources = rest;
        groups.push((label, here));
    }
    groups.push(("Khác", sources));
    groups.retain(|(_, list)| !list.is_empty());
    let page = chrome(
        &s,
        "Nguồn tham khảo",
        "Mọi thông tin trên QHealth đều ghi nguồn. Đây là danh sách đầy đủ.",
        "",
        "/nguon",
    );
    html(
        StatusCode::OK,
        SourcesPage { page, groups }.render(),
        PAGE_CACHE,
    )
}

// ---------------------------------------------------------------- BMI

#[derive(Deserialize)]
pub struct BmiQuery {
    #[serde(default)]
    cao: String,
    #[serde(default)]
    nang: String,
    #[serde(default)]
    vong: String,
    #[serde(default)]
    gioi: String,
}

/// The computed result, when the form was sent with valid numbers.
struct BmiResult {
    value: String,
    band: &'static crate::bmi::Band,
    pos: String,
    /// `Some(true)` when the waist is at or above the limit for the sex given.
    waist_over: Option<bool>,
    waist_limit: String,
}

#[derive(Template)]
#[template(path = "bmi.html")]
struct BmiPage<'a> {
    page: Chrome<'a>,
    cao: String,
    nang: String,
    vong: String,
    gioi: String,
    result: Option<BmiResult>,
    error: &'static str,
    bands: &'static [crate::bmi::Band],
    bands_json: String,
    waist_men: f64,
    waist_women: f64,
    refs: Vec<&'a Source>,
}

impl BmiPage<'_> {
    /// Left edge and width of a band on the 0–100 scale drawing.
    fn band_x(&self, i: &usize) -> String {
        vn_dot(crate::bmi::position(self.bands[*i].from))
    }
    fn band_w(&self, i: &usize) -> String {
        let start = crate::bmi::position(self.bands[*i].from);
        let end = self
            .bands
            .get(*i + 1)
            .map_or(100.0, |b| crate::bmi::position(b.from));
        // A gap to the next band: neighbours differ in hue, hardly in lightness.
        let gap = if *i + 1 < self.bands.len() { 0.7 } else { 0.0 };
        vn_dot(end - start - gap)
    }
}

/// A number for an SVG attribute (always a dot).
fn vn_dot(v: f64) -> String {
    format!("{v:.1}")
}

pub async fn bmi(s: Site, Query(q): Query<BmiQuery>) -> Response {
    use crate::bmi;
    let clip = |v: String| v.chars().take(8).collect::<String>();
    let (cao, nang, vong) = (clip(q.cao), clip(q.nang), clip(q.vong));
    let gioi = if q.gioi == "nam" || q.gioi == "nu" {
        q.gioi
    } else {
        String::new()
    };
    let mut error = "";
    let mut result = None;
    if !cao.is_empty() || !nang.is_empty() {
        match (bmi::parse(&cao), bmi::parse(&nang)) {
            (Some(h), Some(w)) => match bmi::bmi(h, w) {
                Ok(v) => {
                    let limit = bmi::waist_limit(&gioi);
                    let waist = bmi::parse(&vong)
                        .filter(|v| (bmi::WAIST_CM.0..=bmi::WAIST_CM.1).contains(v));
                    result = Some(BmiResult {
                        value: s.lang.num(v),
                        band: bmi::band(v),
                        pos: vn_dot(bmi::position(v)),
                        waist_over: limit.zip(waist).map(|(l, w)| w >= l),
                        waist_limit: limit.map(|v| s.lang.num(v)).unwrap_or_default(),
                    });
                }
                Err(e) => error = e,
            },
            _ => error = "Hãy nhập chiều cao (cm) và cân nặng (kg) bằng số.",
        }
    }
    let page = chrome(
        &s,
        "Tính chỉ số BMI",
        "Nhập chiều cao, cân nặng để biết thiếu cân, bình thường, thừa cân hay béo phì theo ngưỡng Bộ Y tế dùng cho người châu Á.",
        "bmi",
        "/bmi",
    );
    let ids = [
        "cc-qd2892-beo-phi".to_owned(),
        "bn-qd4031-dai-thao-duong".to_owned(),
        "cc-who-bmi-5-19".to_owned(),
        "cc-who-child-growth".to_owned(),
    ];
    let refs = s.lib().sources_of(&ids);
    let bands_json = serde_json::to_string(&bmi::bands(s.lib())).unwrap_or_default();
    // A result depends on the query: keep it out of shared caches.
    let cache = if result.is_some() || !error.is_empty() {
        "private, no-store"
    } else {
        PAGE_CACHE
    };
    html(
        StatusCode::OK,
        BmiPage {
            page,
            cao,
            nang,
            vong,
            gioi,
            result,
            error,
            bands: &bmi::BANDS,
            bands_json,
            waist_men: bmi::WAIST_MEN,
            waist_women: bmi::WAIST_WOMEN,
            refs,
        }
        .render(),
        cache,
    )
}

// ---------------------------------------------------------------- search

#[derive(Deserialize)]
pub struct SearchQuery {
    #[serde(default)]
    q: String,
}

#[derive(Template)]
#[template(path = "search.html")]
struct SearchPage<'a> {
    page: Chrome<'a>,
    hits: Vec<&'a Entry>,
    /// Medicines match, but this visitor may not see them.
    locked: bool,
    /// The search kept only the best recipes: offer the recipe list.
    more_recipes: bool,
    urgent: Option<&'static Topic>,
    topics: &'static [&'static str],
}

/// Topics offered on an empty search page and when nothing was found. Each
/// one must give results (test `offered_topics_have_results`).
pub const TOPICS: [&str; 10] = [
    "Tăng huyết áp",
    "Tiểu đường",
    "Mỡ máu",
    "Đau dạ dày",
    "Mất ngủ",
    "Dị ứng",
    "Tiêm chủng cho trẻ",
    "Mang thai",
    "Loãng xương",
    "Thực phẩm nhiều sắt",
];

pub async fn search(s: Site, Query(q): Query<SearchQuery>) -> Response {
    let query: String = q.q.chars().take(100).collect();
    let mut hits = s.lib().search(&query, 50);
    let locked = hide_medicines(&s, &mut hits).await;
    let recipes = hits.iter().filter(|e| e.url.contains("/nau-an/")).count();
    let mut page = chrome(
        &s,
        if query.trim().is_empty() {
            "Tìm kiếm".to_owned()
        } else {
            s.lib().f("Tìm: {0}", &[query.trim()])
        },
        "Tìm chất dinh dưỡng, thực phẩm, thuốc, độ tuổi.",
        "",
        "/tim-kiem",
    );
    page.noindex = true;
    let urgent = emergency::find(&query, s.lang);
    page.q = query;
    html(
        StatusCode::OK,
        SearchPage {
            page,
            hits,
            locked,
            more_recipes: recipes == Library::MAX_RECIPES,
            urgent,
            topics: &TOPICS,
        }
        .render(),
        gate::CACHE,
    )
}

/// Whether a search result is a medicine page behind the door.
fn is_medicine(e: &Entry) -> bool {
    e.url
        .split_once("/thuoc/")
        .is_some_and(|(_, slug)| !gate::OPEN_MEDICINES.contains(&slug))
}

/// Takes the medicines out of search results for a visitor who may not see
/// them; true when there were any. Asks who is there only when it matters.
async fn hide_medicines(s: &Site, hits: &mut Vec<&Entry>) -> bool {
    if !hits.iter().any(|e| is_medicine(e)) || gate::pass(s, &gate::MEDICINES).await.is_ok() {
        return false;
    }
    hits.retain(|e| !is_medicine(e));
    true
}

#[derive(serde::Serialize)]
struct Suggestion<'a> {
    kind: &'a str,
    title: &'a str,
    url: &'a str,
}

/// Suggestions while typing. The ranking lives on the server only; the query
/// is neither logged nor cached.
pub async fn suggest(s: Site, Query(q): Query<SearchQuery>) -> Response {
    let query: String = q.q.chars().take(100).collect();
    // Enough to fill the list again when medicines are hidden.
    let mut hits = s.lib().suggest(&query, 40);
    let few = hits.len().min(8);
    let near = hits[..few].iter().any(|e| is_medicine(e));
    let locked = hide_medicines(&s, &mut hits).await && near;
    let door = format!("{}/thuoc", s.lang.base());
    let urgent = emergency::find(&query, s.lang).map(|t| {
        let title = s.lib().f(
            "Gọi {0}. Việc cần làm: {1}",
            &[&emergency::numbers(), s.lib().t(t.name)],
        );
        (title, format!("{}{}", s.lang.base(), t.path()))
    });
    let mut list: Vec<Suggestion> = Vec::new();
    if let Some((title, url)) = &urgent {
        // One line for the page is enough.
        hits.retain(|e| !e.url.ends_with(emergency::PAGE));
        list.push(Suggestion {
            kind: s.lib().t("Khẩn cấp"),
            title,
            url,
        });
    }
    let room = 8 - list.len() - usize::from(locked);
    list.extend(hits.into_iter().take(room).map(|e| Suggestion {
        kind: &e.kind,
        title: &e.title,
        url: &e.url,
    }));
    if locked {
        list.push(Suggestion {
            kind: s.lib().t("Thuốc"),
            title: s.lib().t("Có thuốc khớp: mở mục thuốc để xem"),
            url: &door,
        });
    }
    ([(CACHE_CONTROL, "no-store")], axum::Json(list)).into_response()
}

// ---------------------------------------------------------------- sitemap

/// Every public page that search engines may keep, without the language.
/// Medicines behind the password stay out.
fn public_paths(lib: &Library) -> Vec<String> {
    let mut out: Vec<String> = ["/", "/muc", "/mon-an", "/bmi", "/nguon"]
        .map(str::to_owned)
        .into();
    out.extend(
        NAV.iter()
            .filter(|n| n.key != "thuoc")
            .map(|n| n.href.to_owned()),
    );
    let mut add = |dir: &str, slugs: &mut dyn Iterator<Item = &String>| {
        out.extend(slugs.map(|slug| format!("{dir}/{slug}")));
    };
    add("/dinh-duong", &mut lib.nutrients.iter().map(|x| &x.slug));
    add("/thuc-pham", &mut lib.foods.iter().map(|x| &x.slug));
    add("/mon-an", &mut lib.dishes.iter().map(|x| &x.slug));
    add("/nau-an", &mut lib.recipes.iter().map(|x| &x.slug));
    add("/theo-tuoi", &mut lib.stages.iter().map(|x| &x.slug));
    add(
        "/thuc-pham-chuc-nang",
        &mut lib.supplements.iter().map(|x| &x.slug),
    );
    add("/huong-dan", &mut lib.guides.iter().map(|x| &x.meta.slug));
    add(
        "/thuoc",
        &mut lib
            .medicines
            .iter()
            .map(|x| &x.slug)
            .filter(|slug| gate::OPEN_MEDICINES.contains(&slug.as_str())),
    );
    out
}

/// `/sitemap.xml`. Paths are slugs, so nothing needs escaping.
pub async fn sitemap(s: Site) -> Response {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for path in public_paths(s.lib()) {
        xml.push_str(&format!(
            "<url><loc>{}{path}</loc></url>\n",
            s.cfg.public_origin
        ));
    }
    xml.push_str("</urlset>\n");
    (
        [
            (
                axum::http::header::CONTENT_TYPE,
                "application/xml; charset=utf-8",
            ),
            (CACHE_CONTROL, PAGE_CACHE),
        ],
        xml,
    )
        .into_response()
}

// ---------------------------------------------------------------- 404

#[derive(Template)]
#[template(path = "not_found.html")]
struct NotFoundPage<'a> {
    page: Chrome<'a>,
}

pub async fn not_found(s: Site) -> Response {
    missing(&s)
}

pub fn missing(s: &Site) -> Response {
    let mut page = chrome(s, "Không tìm thấy trang", "", "", "/404");
    page.noindex = true;
    html(
        StatusCode::NOT_FOUND,
        NotFoundPage { page }.render(),
        "no-store",
    )
}
