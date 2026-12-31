//! Cooking pages: `/nau-an`, one page per dish, and its picture to download
//! (see [`crate::poster`]).

use std::collections::VecDeque;

use askama::Template;
use axum::body::Bytes;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use qhealth_content::fit::{Check, Fit, Level, State, Topic};
use qhealth_content::*;
use tokio::sync::Mutex;

use crate::app::{Site, html};
use crate::pages::{Chrome, PAGE_CACHE, chrome, missing};
use crate::poster;

/// The most salt an adult should eat in a day, in grams (the guide
/// `muoi-duong-chat-beo` cites it).
const SALT_A_DAY: f64 = 5.0;

/// The photo of the finished dish at 480 × 270, for the list.
pub const SMALL_PHOTO: &str = "nho";

/// The drawings of the steps, for the page and the picture. Without the
/// `<svg>` around them, 240 × 160; the classes `a-…` move on the page.
pub fn art(name: &str) -> &'static str {
    macro_rules! drawings {
        ($($n:literal)*) => {
            match name {
                $($n => include_str!(concat!("../../../web/art/", $n, ".svg")),)*
                _ => "",
            }
        };
    }
    drawings! {
        "bay-dia"
        "ca-uop"
        "can-bot"
        "cat-rau"
        "che-rau"
        "chien-ngap-dau"
        "chien-thit"
        "com-chien"
        "danh-bong"
        "de-rao"
        "do-khuon"
        "gia-coi"
        "goi-la"
        "hap"
        "hap-muc"
        "kho-ca"
        "kho-thit"
        "khuay-bot"
        "loc-nuoc"
        "lo-nuong"
        "luoc-ga"
        "luoc-trung"
        "mien-rao"
        "muc"
        "nau-com"
        "ngam-nuoc"
        "nhoi-bot"
        "noi-day-nap"
        "noi-soi"
        "nuoc-tron"
        "nuong"
        "phi-thom"
        "rua-rau"
        "ruoi-sot"
        "sot-soi"
        "thai-bo"
        "to-canh"
        "to-chao"
        "tom"
        "tron-do"
        "tron-ga"
        "tron-goi"
        "trang-tri"
        "trung-chao"
        "tu-lanh"
        "u-bot"
        "uop"
        "uop-muoi"
        "vo-vien"
        "xao-bo"
        "xao-mien"
        "xao-rau"
        "xao-tom"
        "xay"
        "xe-ga"
        "xien-que"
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

/// "45 phút", "2 giờ", "1 giờ 30 phút".
pub fn duration(lib: &Library, minutes: u32) -> String {
    let (h, m) = (minutes / 60, minutes % 60);
    let hours = lib.f("{0} giờ", &[&h.to_string()]);
    let rest = lib.f("{0} phút", &[&m.to_string()]);
    match (h, m) {
        (0, _) => rest,
        (_, 0) => hours,
        _ => format!("{hours} {rest}"),
    }
}

/// "2½", "1/3": quarters and thirds as a cook reads them, other numbers as
/// they are. The font has no single glyph for a third.
fn spoons(lang: Lang, q: f64) -> String {
    // Not "373 1/3 ml".
    if q > 20.0 {
        return lang.num(q.round());
    }
    let whole = (q + 0.01).floor();
    let part = [
        (0.25, "¼"),
        (0.33, "1/3"),
        (0.5, "½"),
        (0.67, "2/3"),
        (0.75, "¾"),
    ]
    .into_iter()
    .find(|(v, _)| (q - whole - v).abs() < 0.01);
    match part {
        Some((_, sign)) if whole == 0.0 => sign.to_owned(),
        Some((_, sign)) if sign.len() == 3 => format!("{} {sign}", lang.num(whole)),
        Some((_, sign)) => format!("{}{sign}", lang.num(whole)),
        None => lang.num(q),
    }
}

/// The amount of an ingredient for `scale` times the recipe, `≈24 g · 2
/// muỗng canh`. `setupPortions` in `app.js` writes the same.
pub fn amount_text(lang: Lang, i: &RecipeItem, scale: f64) -> String {
    let grams = i.g.map(|g| {
        let about = if i.assumed { "≈" } else { "" };
        let g = g * scale;
        // "1,5 g muối", but "24 g".
        let g = if g < 10.0 {
            (g * 10.0).round() / 10.0
        } else {
            g.round()
        };
        format!("{about}{} g", lang.num(g))
    });
    let measure = match i.qty {
        Some(q) => i.unit.replace("{0}", &spoons(lang, q * scale)),
        None => i.unit.clone(),
    };
    [grams.unwrap_or_default(), measure]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

// ---------------------------------------------------------------- illnesses

/// Where a dish stands for a condition, in a few words.
pub fn level_text(lib: &Library, f: &Fit) -> String {
    match f.level {
        Level::Within => lib.t("Trong mức lọc").to_owned(),
        Level::Unsure => lib.t("Chưa đủ dữ liệu").to_owned(),
        Level::Near | Level::Over => lib.f("Vượt {0} mức", &[&f.over().count().to_string()]),
    }
}

/// "Muối 1,8 g, mức lọc 1 g".
pub fn over_text(lib: &Library, c: &Check) -> String {
    let text = match c.topic {
        Topic::Salt => "Muối {0} g, mức lọc không quá {1} g",
        Topic::SatFat => "Béo bão hòa {0}% năng lượng, mức lọc dưới {1}%",
        Topic::FreeSugar => "Đường thêm vào {0}% năng lượng, mức lọc dưới {1}%",
        Topic::Carb => "Bột đường {0}% năng lượng, mức lọc không quá {1}%",
        Topic::Cholesterol => "Cholesterol {0} mg, mức lọc không quá {1} mg",
        Topic::PurineFoods => "Thịt, cá, đậu {0} g, mức lọc không quá {1} g",
        Topic::Fried => {
            return lib
                .t(if c.state == State::Over {
                    "Món chiên, rán"
                } else {
                    "Không phải món chiên, rán"
                })
                .to_owned();
        }
        Topic::Cake => {
            return lib
                .t(if c.state == State::Over {
                    "Thuộc nhóm bánh, chè: nên hạn chế khi bị tiểu đường"
                } else {
                    "Không thuộc nhóm bánh, chè"
                })
                .to_owned();
        }
        Topic::Avoid if c.state != State::Over => {
            return lib
                .t(if c.state == State::Within {
                    "Không có nội tạng, nước hầm xương thịt, hải sản có vỏ, rượu"
                } else {
                    "Nội tạng, nước hầm xương thịt, hải sản có vỏ, rượu"
                })
                .to_owned();
        }
        Topic::Avoid => {
            let names = c.names.join(", ");
            return lib.f("Có món nên tránh hoặc hạn chế khi bị gút: {0}", &[&names]);
        }
        Topic::Disputed => {
            let names = c.names.join(", ");
            return lib.f("Có {0}: các nguồn chưa thống nhất", &[&names]);
        }
    };
    lib.f(text, &[&lib.lang.num(c.value), &lib.lang.num(c.limit)])
}

/// "Muối 1,8 g" for a card; `None` for the kinds of food, which every listed
/// dish passes.
pub fn short_text(lib: &Library, c: &Check) -> Option<String> {
    let text = match c.topic {
        Topic::Salt => "Muối {0} g",
        Topic::SatFat => "Béo bão hòa {0}%",
        Topic::FreeSugar => "Đường thêm vào {0}%",
        Topic::Carb => "Bột đường {0}%",
        Topic::Cholesterol => "Cholesterol {0} mg",
        Topic::PurineFoods => "Thịt, cá, đậu {0} g",
        Topic::Fried | Topic::Cake | Topic::Avoid | Topic::Disputed => return None,
    };
    Some(lib.f(text, &[&lib.lang.num(c.value)]))
}

pub struct CheckView {
    /// `ok`, `over` or `unsure`, for the mark.
    pub kind: &'static str,
    /// The mark in words.
    pub said: &'static str,
    pub text: String,
}

pub struct FitView {
    pub name: &'static str,
    pub guide: &'static str,
    pub kind: &'static str,
    pub level: String,
    pub checks: Vec<CheckView>,
}

fn fit_views(lib: &Library, fits: &[Fit]) -> Vec<FitView> {
    let check = |c: &Check| {
        let mut text = over_text(lib, c);
        if c.state == State::Unsure && c.topic != Topic::Disputed {
            text.push_str(&if c.names.is_empty() {
                lib.t(". Sát mức, mà lượng nguyên liệu là ước tính")
                    .to_owned()
            } else {
                lib.f(". Chưa tính được: {0}", &[&c.names.join(", ")])
            });
        }
        let (kind, said) = match c.state {
            State::Within => ("ok", "Đạt"),
            State::Over => ("over", "Vượt"),
            State::Unsure => ("unsure", "Chưa rõ"),
        };
        CheckView { kind, said, text }
    };
    fits.iter()
        .map(|f| FitView {
            name: f.condition.label(),
            guide: f.condition.guide(),
            kind: match f.level {
                Level::Within => "ok",
                Level::Near | Level::Over => "over",
                Level::Unsure => "unsure",
            },
            level: level_text(lib, f),
            checks: f
                .checks
                .iter()
                // Without mushrooms there is nothing to say of them.
                .filter(|c| c.topic != Topic::Disputed || c.state != State::Within)
                .map(check)
                .collect(),
        })
        .collect()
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
    work: String,
    /// Empty when nothing has to wait.
    wait: String,
    facts: Facts,
    bars: Vec<Bar>,
    salt_share: String,
    salt_width: String,
    parts: Vec<PartView<'a>>,
    steps: Vec<StepView<'a>>,
    lighter: Vec<LighterView<'a>>,
    /// Empty for what is not eaten alone.
    fits: Vec<FitView>,
    fit_guide: &'static str,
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
            // "Thịt sườn (từ 1 kg sườn đã nấu chín)": the list says the rest.
            name: name.split(" (").next().unwrap_or(name).to_owned(),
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
    let Some(at) = lib.recipes.iter().position(|r| r.slug == slug) else {
        return missing(&s);
    };
    let r = &lib.recipes[at];
    let facts = Facts::of(lib, r);
    let about = lib.f(
        "Cách làm {0} từng bước có hình, theo kênh YouTube {1}. Mỗi phần khoảng {2} kcal.",
        &[&lower_first(&r.name), &r.video.channel, &facts.kcal],
    );
    let title = lib.f("Cách làm {0}", &[&lower_first(&r.name)]);
    let path = format!("/nau-an/{}", r.slug);
    let mut page = chrome(&s, title, about, "nau-an", path);
    page.og_image = s.assets.url(&r.photo_file(&r.photo));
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
        work: duration(lib, r.work),
        wait: if r.wait > 0 {
            duration(lib, r.wait)
        } else {
            String::new()
        },
        facts,
        bars: bars(lib, r),
        salt_share: lib.lang.num(share.round()),
        salt_width: format!("{:.1}", share.min(100.0)),
        parts,
        steps,
        lighter,
        fits: fit_views(lib, lib.traits(at).fits.as_deref().unwrap_or_default()),
        fit_guide: fit::GUIDE,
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
        let assets = crate::assets::Assets::load().unwrap();
        for r in &Library::load().unwrap().recipes {
            for s in &r.steps {
                assert!(!art(&s.art).is_empty(), "{}: drawing {:?}", r.slug, s.art);
            }
            assert!(!art(r.cover()).is_empty(), "{}: cover", r.slug);
            for p in r.photos() {
                assets.url(&r.photo_file(p));
            }
            assets.url(&r.photo_file(SMALL_PHOTO));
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
            meatless: false,
        };
        let vi = |i: &RecipeItem, k| amount_text(Lang::Vi, i, k);
        let oil = item(Some(24.0), Some(2.0), "{0} muỗng canh", true);
        assert_eq!(vi(&oil, 1.0), "≈24 g · 2 muỗng canh");
        assert_eq!(vi(&oil, 0.25), "≈6 g · ½ muỗng canh");
        for (q, text) in [
            (0.25, "¼"),
            (1.5, "1½"),
            (0.33, "1/3"),
            (2.67, "2 2/3"),
            (3.0, "3"),
            (373.33, "373"),
        ] {
            assert_eq!(spoons(qhealth_content::Lang::Vi, q), text);
        }
        assert_eq!(vi(&oil, 0.75), "≈18 g · 1½ muỗng canh");
        assert_eq!(vi(&item(None, None, "tùy thích", false), 1.0), "tùy thích");
        assert_eq!(vi(&item(Some(1.5), None, "", false), 1.0), "1,5 g");
        assert_eq!(vi(&item(Some(200.0), None, "", false), 1.0), "200 g");
    }
}
