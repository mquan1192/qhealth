//! Cooking pages: `/nau-an`, one page per dish, and its picture to download
//! (see [`crate::poster`]).

use std::collections::VecDeque;

use askama::Template;
use axum::body::Bytes;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use qhealth_content::*;
use tokio::sync::Mutex;

use crate::app::{Site, html};
use crate::pages::{Chrome, PAGE_CACHE, chrome, missing};
use crate::poster;

/// The most salt an adult should eat in a day, in grams (the guide
/// `muoi-duong-chat-beo` cites it).
const SALT_A_DAY: f64 = 5.0;

/// The drawings of the steps, for the page and the picture. Without the
/// `<svg>` around them, 240 × 160; the classes `a-…` move on the page.
pub fn art(name: &str) -> &'static str {
    match name {
        "rua-rau" => include_str!("../../../web/art/rua-rau.svg"),
        "che-rau" => include_str!("../../../web/art/che-rau.svg"),
        "nuoc-tron" => include_str!("../../../web/art/nuoc-tron.svg"),
        "thai-bo" => include_str!("../../../web/art/thai-bo.svg"),
        "phi-thom" => include_str!("../../../web/art/phi-thom.svg"),
        "xao-bo" => include_str!("../../../web/art/xao-bo.svg"),
        "de-rao" => include_str!("../../../web/art/de-rao.svg"),
        "tron-goi" => include_str!("../../../web/art/tron-goi.svg"),
        _ => "",
    }
}

/// The facts of one portion as printed: an estimate, so no false precision.
pub struct Facts {
    pub kcal: String,
    pub protein: String,
    pub fat: String,
    pub carb: String,
    pub fibre: String,
    pub salt: String,
}

impl Facts {
    pub fn of(lib: &Library, r: &Recipe) -> Self {
        let f = lib.recipe_facts(r);
        let n = |v: f64| lib.lang.num(v);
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

/// `0:41` for 41 seconds.
pub fn clock(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// The amount of an ingredient for `scale` times the recipe, `≈24 g · 2
/// muỗng canh`. `setupPortions` in `app.js` writes the same.
pub fn amount_text(lang: Lang, i: &RecipeItem, scale: f64) -> String {
    let grams = i.g.map(|g| {
        let about = if i.assumed { "≈" } else { "" };
        format!("{about}{} g", lang.num((g * scale).round()))
    });
    let measure = match i.qty {
        Some(q) if (q * scale - 0.5).abs() < 0.01 => i.unit.replace("{0}", "½"),
        Some(q) => i.unit.replace("{0}", &lang.num(q * scale)),
        None => i.unit.clone(),
    };
    [grams.unwrap_or_default(), measure]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

// ---------------------------------------------------------------- list

pub struct RecipeCard<'a> {
    pub r: &'a Recipe,
    pub photo: &'a str,
    pub facts: Facts,
}

pub struct RecipeGroupView<'a> {
    pub label: &'static str,
    pub items: Vec<RecipeCard<'a>>,
}

#[derive(Template)]
#[template(path = "recipes.html")]
struct RecipesPage<'a> {
    page: Chrome<'a>,
    groups: Vec<RecipeGroupView<'a>>,
}

pub async fn list(s: Site) -> Response {
    let lib = s.lib();
    let groups = RecipeGroup::ALL
        .iter()
        .map(|&g| RecipeGroupView {
            label: g.label(),
            items: lib
                .recipes
                .iter()
                .filter(|r| r.group == g)
                .map(|r| RecipeCard {
                    r,
                    photo: s.assets.url(&r.photo_file(&r.photo)),
                    facts: Facts::of(lib, r),
                })
                .collect(),
        })
        .filter(|g| !g.items.is_empty())
        .collect();
    let page = chrome(
        &s,
        "Nấu ăn: công thức từng bước",
        "Công thức có hình cho từng bước, calo và muối của mỗi phần, kèm ảnh tóm tắt để tải về.",
        "thuc-pham",
        "/nau-an",
    );
    html(
        StatusCode::OK,
        RecipesPage { page, groups }.render(),
        PAGE_CACHE,
    )
}

// ---------------------------------------------------------------- one recipe

/// One line of the energy chart.
pub struct Bar {
    pub name: String,
    pub kcal: String,
    /// Width in percent of the longest bar.
    pub width: String,
}

pub struct ItemView<'a> {
    pub item: &'a RecipeItem,
    pub amount: String,
}

pub struct PartView<'a> {
    pub title: &'a str,
    pub items: Vec<ItemView<'a>>,
}

pub struct PhotoView<'a> {
    pub url: &'a str,
    pub alt: &'a str,
}

pub struct StepView<'a> {
    pub step: &'a RecipeStep,
    pub art: &'static str,
    pub photos: Vec<PhotoView<'a>>,
    pub from: String,
    pub to: String,
}

pub struct LighterView<'a> {
    pub text: &'a str,
    pub saves: String,
}

#[derive(Template)]
#[template(path = "recipe.html")]
struct RecipePage<'a> {
    page: Chrome<'a>,
    r: &'a Recipe,
    group: &'static str,
    photo: &'a str,
    facts: Facts,
    bars: Vec<Bar>,
    salt_share: String,
    salt_width: String,
    parts: Vec<PartView<'a>>,
    steps: Vec<StepView<'a>>,
    lighter: Vec<LighterView<'a>>,
    refs: Vec<&'a Source>,
}

/// Energy by ingredient for one portion, largest first; what brings less than
/// 3 % is one line at the end.
fn bars(lib: &Library, r: &Recipe) -> Vec<Bar> {
    let mut list: Vec<(&str, &str, f64)> = Vec::new();
    for i in r.items().filter(|i| !i.food.is_empty()) {
        let kcal = lib.amount(&i.food, i.g.unwrap_or(0.0), "nang-luong") / f64::from(r.servings);
        match list.iter_mut().find(|(food, ..)| *food == i.food) {
            Some((_, name, sum)) => {
                *sum += kcal;
                // Garlic twice: the shorter name fits both.
                if i.name.len() < name.len() {
                    *name = &i.name;
                }
            }
            None => list.push((&i.food, &i.name, kcal)),
        }
    }
    let total: f64 = list.iter().map(|x| x.2).sum();
    list.sort_by(|a, b| b.2.total_cmp(&a.2));
    let (main, small): (Vec<_>, Vec<_>) = list.into_iter().partition(|x| x.2 >= total * 0.03);
    let rest: f64 = small.iter().map(|x| x.2).sum();
    let longest = main.first().map_or(1.0, |x| x.2);
    main.iter()
        .map(|&(_, name, kcal)| (name, kcal))
        .chain((rest > 0.0).then_some((lib.t("Còn lại"), rest)))
        .map(|(name, kcal)| Bar {
            name: name.to_owned(),
            kcal: lib.lang.num(kcal.round()),
            width: format!("{:.1}", kcal / longest * 100.0),
        })
        .collect()
}

/// What a swap takes off one portion: energy, or salt when that is the point.
fn saves(lib: &Library, r: &Recipe, l: &Lighter) -> String {
    let portions = f64::from(r.servings);
    let salt = lib.amount(&l.food, l.g, "natri") * SALT_PER_SODIUM / 1000.0 / portions;
    if salt >= 0.2 {
        let salt = lib.lang.num((salt * 10.0).round() / 10.0);
        return lib.f("bớt khoảng {0} g muối mỗi phần", &[&salt]);
    }
    let kcal = lib.amount(&l.food, l.g, "nang-luong") / portions;
    let kcal = lib.lang.num(kcal.round());
    lib.f("bớt khoảng {0} kcal mỗi phần", &[&kcal])
}

pub async fn show(s: Site, Path(slug): Path<String>) -> Response {
    let lib = s.lib();
    let Some(r) = lib.recipe(&slug) else {
        return missing(&s);
    };
    let facts = Facts::of(lib, r);
    let about = lib.f(
        "Cách làm {0} từng bước có hình, theo kênh YouTube {1}. Mỗi phần khoảng {2} kcal.",
        &[&lower_first(&r.name), &r.video.channel, &facts.kcal],
    );
    let title = lib.f("Cách làm {0}", &[&lower_first(&r.name)]);
    let path = format!("/nau-an/{}", r.slug);
    let page = chrome(&s, title, about, "thuc-pham", path);
    // From the salt as printed, so that the page adds up.
    let salt = (lib.recipe_facts(r).salt * 10.0).round() / 10.0;
    let share = salt / SALT_A_DAY * 100.0;
    let parts = r
        .parts
        .iter()
        .map(|p| PartView {
            title: &p.title,
            items: p
                .items
                .iter()
                .map(|item| ItemView {
                    item,
                    amount: amount_text(s.lang, item, 1.0),
                })
                .collect(),
        })
        .collect();
    let steps = r
        .steps
        .iter()
        .map(|step| StepView {
            step,
            art: art(&step.art),
            photos: step
                .photos
                .iter()
                .map(|p| PhotoView {
                    url: s.assets.url(&r.photo_file(&p.file)),
                    alt: &p.alt,
                })
                .collect(),
            from: clock(step.start),
            to: clock(step.end),
        })
        .collect();
    let lighter = r
        .lighter
        .iter()
        .map(|l| LighterView {
            text: &l.text,
            saves: saves(lib, r, l),
        })
        .collect();
    let view = RecipePage {
        page,
        r,
        group: r.group.label(),
        photo: s.assets.url(&r.photo_file(&r.photo)),
        facts,
        bars: bars(lib, r),
        salt_share: lib.lang.num(share.round()),
        salt_width: format!("{:.1}", share.min(100.0)),
        parts,
        steps,
        lighter,
        refs: lib.sources_of(&r.refs),
    };
    html(StatusCode::OK, view.render(), PAGE_CACHE)
}

// ---------------------------------------------------------------- picture

/// The pictures drawn last. The lock is held while one is drawn, so that
/// only one at a time takes memory, and a second visitor waits for the first.
#[derive(Default)]
pub struct Pictures(Mutex<VecDeque<(String, Bytes)>>);

/// Each is well under a megabyte.
const KEEP: usize = 24;

/// `/nau-an/{slug}/cong-thuc.png`, in Vietnamese only.
pub async fn picture(s: Site, Path(slug): Path<String>) -> Response {
    draw(s, slug, poster::FULL).await
}

/// `/nau-an/{slug}/xem-truoc.png`: the same, small, for the page.
pub async fn preview(s: Site, Path(slug): Path<String>) -> Response {
    draw(s, slug, poster::SMALL).await
}

async fn draw(s: Site, slug: String, scale: f32) -> Response {
    if s.lib().recipe(&slug).is_none() {
        return missing(&s);
    }
    let key = format!("{slug} {scale}");
    let mut kept = s.pictures.0.lock().await;
    let found = kept.iter().find(|(k, _)| *k == key).map(|(_, b)| b.clone());
    let bytes = if let Some(b) = found {
        b
    } else {
        let host = s.cfg.public_origin.clone();
        let state = s.shared();
        let drawn = tokio::task::spawn_blocking(move || {
            let lib = state.lib(Lang::Vi);
            let r = lib.recipe(&slug).ok_or("no such recipe")?;
            let host = host.split_once("://").map_or(host.as_str(), |(_, h)| h);
            poster::png(lib, r, host, scale)
        })
        .await;
        match drawn {
            Ok(Ok(png)) => {
                let b = Bytes::from(png);
                kept.push_back((key, b.clone()));
                if kept.len() > KEEP {
                    kept.pop_front();
                }
                b
            }
            e => {
                eprintln!("recipe picture: {e:?}");
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    [(CACHE_CONTROL, "no-store")],
                )
                    .into_response();
            }
        }
    };
    drop(kept);
    (
        [
            (CONTENT_TYPE, "image/png"),
            (CACHE_CONTROL, "public, max-age=3600"),
        ],
        bytes,
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_drawing_and_photo_is_there() {
        let assets = crate::assets::Assets::new();
        for r in &Library::load().unwrap().recipes {
            for s in &r.steps {
                assert!(!art(&s.art).is_empty(), "{}: drawing {:?}", r.slug, s.art);
            }
            for p in r.photos() {
                assets.url(&r.photo_file(p));
            }
        }
    }

    #[test]
    fn amounts() {
        let item = |g, qty, unit: &str, assumed| RecipeItem {
            name: String::new(),
            food: String::new(),
            g,
            qty,
            unit: unit.into(),
            assumed,
        };
        let vi = |i: &RecipeItem, k| amount_text(Lang::Vi, i, k);
        let oil = item(Some(24.0), Some(2.0), "{0} muỗng canh", true);
        assert_eq!(vi(&oil, 1.0), "≈24 g · 2 muỗng canh");
        assert_eq!(vi(&oil, 0.25), "≈6 g · ½ muỗng canh");
        assert_eq!(vi(&oil, 0.75), "≈18 g · 1,5 muỗng canh");
        assert_eq!(vi(&item(None, None, "tùy thích", false), 1.0), "tùy thích");
        assert_eq!(vi(&item(Some(200.0), None, "", false), 1.0), "200 g");
    }
}
