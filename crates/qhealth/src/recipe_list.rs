//! `/nau-an`: every recipe, with filters and its own search box. The filters
//! are links and live in the address, so they work without a script, can be
//! shared, and the back button undoes one.

use askama::Template;
use axum::extract::Query;
use axum::http::StatusCode;
use axum::response::Response;
use qhealth_content::cook::{self, CAKE_KINDS, Main, Traits, Wish};
use qhealth_content::fit::{Condition, Level, State, Topic};
use qhealth_content::*;
use serde::Deserialize;

use crate::app::{Site, html};
use crate::pages::{Chrome, PAGE_CACHE, chrome};
use crate::recipes::{Facts, SMALL_PHOTO, duration, short_text};

const PER_PAGE: usize = 24;
/// Grams of protein in one portion for the filter. Label texts carry the
/// same numbers.
const PROTEIN: f64 = 20.0;
const SALT: f64 = 1.5;
/// Longer texts are cut: nobody searches a dish with more.
pub const MAX_QUERY: usize = 100;

#[derive(Deserialize)]
pub struct ListQuery {
    #[serde(default)]
    q: String,
    #[serde(default)]
    nhom: String,
    #[serde(default)]
    loai: String,
    #[serde(default)]
    chinh: String,
    #[serde(default)]
    kcal: String,
    #[serde(default)]
    dam: String,
    #[serde(default)]
    muoi: String,
    #[serde(default)]
    chay: String,
    #[serde(default)]
    duong: String,
    #[serde(default)]
    beo: String,
    #[serde(default)]
    benh: String,
    #[serde(default)]
    trang: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Energy {
    Low,
    Middle,
    High,
}

impl Energy {
    const ALL: [Self; 3] = [Self::Low, Self::Middle, Self::High];

    /// By the figure as printed, so that no card contradicts its filter.
    fn of(kcal: f64) -> Self {
        match (kcal / 10.0).round() * 10.0 {
            k if k < 300.0 => Self::Low,
            k if k <= 500.0 => Self::Middle,
            _ => Self::High,
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Low => "duoi-300",
            Self::Middle => "300-500",
            Self::High => "tren-500",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Low => "Dưới 300 kcal",
            Self::Middle => "300–500 kcal",
            Self::High => "Trên 500 kcal",
        }
    }
}

/// One choice of one filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Choice {
    Group(RecipeGroup),
    /// By its place in `CAKE_KINDS`.
    Kind(usize),
    Main(Main),
    Energy(Energy),
    Protein,
    Salt,
    Sugar,
    SatFat,
    Meatless,
    For(Condition),
}

impl Choice {
    fn all() -> Vec<Self> {
        let mut all: Vec<Self> = RecipeGroup::ALL.map(Self::Group).to_vec();
        all.extend((0..CAKE_KINDS.len()).map(Self::Kind));
        all.extend(Main::ALL.map(Self::Main));
        all.extend(Energy::ALL.map(Self::Energy));
        all.extend([
            Self::Protein,
            Self::Salt,
            Self::Sugar,
            Self::SatFat,
            Self::Meatless,
        ]);
        all.extend(Condition::ALL.map(Self::For));
        all
    }

    fn label(self) -> &'static str {
        match self {
            Self::Group(g) => g.label(),
            Self::Kind(k) => CAKE_KINDS[k].1,
            Self::Main(m) => m.label(),
            Self::Energy(e) => e.label(),
            Self::Protein => "Đạm từ 20 g",
            Self::Salt => "Muối dưới 1,5 g",
            Self::Sugar => "Đường thêm vào dưới 10% calo",
            Self::SatFat => "Béo bão hòa dưới 10% calo",
            Self::Meatless => "Món chay",
            Self::For(c) => c.label(),
        }
    }

    /// Choices of one filter add up ("bò" or "gà"); filters narrow down.
    /// Every condition is a filter of its own: somebody with two needs dishes
    /// for both.
    fn same_filter(self, other: Self) -> bool {
        if let (Self::For(a), Self::For(b)) = (self, other) {
            return a == b;
        }
        std::mem::discriminant(&self) == std::mem::discriminant(&other)
    }

    fn fits(self, r: &Recipe, t: &Traits) -> bool {
        match self {
            Self::Group(g) => r.group == g,
            Self::Kind(k) => {
                r.group == RecipeGroup::Cake && r.tags.iter().any(|t| t == CAKE_KINDS[k].1)
            }
            Self::Main(m) => t.main.contains(&m),
            Self::Energy(e) => Energy::of(t.facts.kcal) == e,
            Self::Protein => t.facts.protein.round() >= PROTEIN,
            // By the printed figure too.
            Self::Salt => (t.facts.salt * 10.0).round() / 10.0 < SALT,
            Self::Sugar => t.within(Topic::FreeSugar),
            Self::SatFat => t.within(Topic::SatFat),
            Self::Meatless => t.meatless,
            Self::For(c) => t.fit(c).is_some_and(fit::Fit::listed),
        }
    }
}

/// Everything the visitor picked.
#[derive(Debug, Clone, Default, PartialEq)]
struct Pick {
    q: String,
    on: Vec<Choice>,
}

impl Pick {
    fn of(q: &ListQuery) -> Self {
        let text: String = q.q.chars().take(MAX_QUERY).collect();
        let (text, wishes) = cook::wishes(&text);
        let listed = |list: &str, key: &str| list.split(',').any(|k| k == key);
        let on = Choice::all()
            .into_iter()
            .filter(|c| match c {
                Choice::Group(g) => q.nhom == g.key(),
                Choice::Kind(k) => {
                    q.nhom == RecipeGroup::Cake.key() && listed(&q.loai, CAKE_KINDS[*k].0)
                }
                Choice::Main(m) => listed(&q.chinh, m.key()),
                Choice::Energy(e) => {
                    listed(&q.kcal, e.key())
                        || (*e == Energy::Low && wishes.contains(&Wish::LowEnergy))
                }
                Choice::Protein => q.dam == "20" || wishes.contains(&Wish::HighProtein),
                Choice::Salt => q.muoi == "1.5" || wishes.contains(&Wish::LowSalt),
                Choice::Sugar => q.duong == "10",
                Choice::SatFat => q.beo == "10",
                Choice::For(c) => listed(&q.benh, c.key()) || wishes.contains(&Wish::For(*c)),
                Choice::Meatless => q.chay == "1" || wishes.contains(&Wish::Meatless),
            })
            .collect();
        Self { q: text, on }
    }

    /// The same with one choice turned on or off. A dish is in one group, so
    /// a new group replaces the old one, and the cake kinds go with it.
    fn toggled(&self, c: Choice) -> Self {
        let mut next = self.clone();
        if matches!(c, Choice::Group(_)) {
            next.on.retain(|x| !matches!(x, Choice::Kind(_)));
        }
        if self.on.contains(&c) {
            next.on.retain(|x| *x != c);
        } else {
            if matches!(c, Choice::Group(_)) {
                next.on.retain(|x| !matches!(x, Choice::Group(_)));
            }
            next.on.push(c);
        }
        next
    }

    /// Query pairs without the page number.
    fn pairs(&self) -> Vec<(&'static str, String)> {
        let list = |f: fn(&Choice) -> Option<&'static str>| {
            Choice::all()
                .iter()
                .filter(|c| self.on.contains(c))
                .filter_map(f)
                .collect::<Vec<_>>()
                .join(",")
        };
        [
            ("q", self.q.clone()),
            (
                "nhom",
                list(|c| match c {
                    Choice::Group(g) => Some(g.key()),
                    _ => None,
                }),
            ),
            (
                "loai",
                list(|c| match c {
                    Choice::Kind(k) => Some(CAKE_KINDS[*k].0),
                    _ => None,
                }),
            ),
            (
                "chinh",
                list(|c| match c {
                    Choice::Main(m) => Some(m.key()),
                    _ => None,
                }),
            ),
            (
                "kcal",
                list(|c| match c {
                    Choice::Energy(e) => Some(e.key()),
                    _ => None,
                }),
            ),
            ("dam", list(|c| (*c == Choice::Protein).then_some("20"))),
            ("muoi", list(|c| (*c == Choice::Salt).then_some("1.5"))),
            ("duong", list(|c| (*c == Choice::Sugar).then_some("10"))),
            ("beo", list(|c| (*c == Choice::SatFat).then_some("10"))),
            (
                "benh",
                list(|c| match c {
                    Choice::For(c) => Some(c.key()),
                    _ => None,
                }),
            ),
            ("chay", list(|c| (*c == Choice::Meatless).then_some("1"))),
        ]
        .into_iter()
        .filter(|(_, v)| !v.is_empty())
        .collect()
    }

    fn href(&self, base: &str, page: usize) -> String {
        let mut pairs = self.pairs();
        if page > 1 {
            pairs.push(("trang", page.to_string()));
        }
        let query: Vec<String> = pairs
            .iter()
            .map(|(k, v)| format!("{k}={}", encode(v)))
            .collect();
        if query.is_empty() {
            format!("{base}/nau-an")
        } else {
            format!("{base}/nau-an?{}", query.join("&"))
        }
    }

    /// Whether a recipe passes, leaving out the filter `except` belongs to.
    fn passes(&self, r: &Recipe, t: &Traits, except: Option<Choice>) -> bool {
        self.on.iter().all(|c| {
            // Another group drops the kinds, so its count leaves them out.
            except.is_some_and(|e| {
                e.same_filter(*c) || matches!((e, c), (Choice::Group(_), Choice::Kind(_)))
            }) || self
                .on
                .iter()
                .filter(|x| x.same_filter(*c))
                .any(|x| x.fits(r, t))
        })
    }
}

/// Percent-encodes a query value; commas stay readable.
pub fn encode(v: &str) -> String {
    use std::fmt::Write;
    v.bytes().fold(String::new(), |mut out, b| {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b',' => {
                out.push(b as char);
            }
            _ => {
                let _ = write!(out, "%{b:02X}");
            }
        }
        out
    })
}

pub struct Chip {
    pub label: &'static str,
    pub href: String,
    /// Dishes left with this choice and the other filters.
    pub count: usize,
    pub on: bool,
}

pub struct ChipRow {
    pub label: &'static str,
    pub chips: Vec<Chip>,
}

pub struct RecipeCard<'a> {
    pub r: &'a Recipe,
    pub photo: &'a str,
    /// From the first step to the plate, waiting included.
    pub time: String,
    pub facts: Facts,
    /// For each picked condition: its name, and every figure with whether it
    /// is within the limit.
    pub fits: Vec<(&'static str, Vec<(String, bool)>)>,
}

pub fn card<'a>(s: &'a Site, r: &'a Recipe) -> RecipeCard<'a> {
    let lib = s.lib();
    RecipeCard {
        r,
        photo: s.assets.url(&r.photo_file(SMALL_PHOTO)),
        time: lib.f("≈{0}", &[&duration(lib, r.work + r.wait)]),
        facts: Facts::of(lib, r),
        fits: Vec::new(),
    }
}

/// `n` dishes for the home page, each of another group.
pub fn sample(s: &Site, n: usize) -> Vec<RecipeCard<'_>> {
    let mut groups = Vec::new();
    s.lib()
        .recipes
        .iter()
        .filter(|r| {
            !groups.contains(&r.group) && {
                groups.push(r.group);
                true
            }
        })
        .take(n)
        .map(|r| card(s, r))
        .collect()
}

#[derive(Template)]
#[template(path = "recipes.html")]
struct RecipesPage<'a> {
    page: Chrome<'a>,
    q: String,
    /// The picked filters, kept when a new text is searched.
    hidden: Vec<(&'static str, String)>,
    rows: Vec<ChipRow>,
    /// The picked conditions: name and guide.
    conditions: Vec<(&'static str, &'static str)>,
    /// Dishes within every limit of every picked condition.
    within: usize,
    fit_guide: &'static str,
    any: bool,
    clear: String,
    total: usize,
    cards: Vec<RecipeCard<'a>>,
    /// With no dish left: what to drop, and how many come back.
    drops: Vec<Chip>,
    at: usize,
    last: usize,
    before: String,
    after: String,
}

pub async fn list(s: Site, Query(query): Query<ListQuery>) -> Response {
    let lib = s.lib();
    let base = s.lang.base();
    let pick = Pick::of(&query);
    // Best match first, otherwise by group in the order of the chips.
    let found: Vec<usize> = if pick.q.is_empty() {
        let mut all: Vec<usize> = (0..lib.recipes.len()).collect();
        all.sort_by_key(|&i| lib.recipes[i].group as usize);
        all
    } else {
        lib.search_recipes(&pick.q)
    };
    let count = |p: &Pick, plus: Option<Choice>| {
        found
            .iter()
            .filter(|&&i| {
                let (r, t) = (&lib.recipes[i], lib.traits(i));
                p.passes(r, t, plus) && plus.is_none_or(|c| c.fits(r, t))
            })
            .count()
    };
    let chip = |c: Choice| Chip {
        label: c.label(),
        href: pick.toggled(c).href(base, 1),
        count: count(&pick, Some(c)),
        on: pick.on.contains(&c),
    };
    // A choice no recipe has at all is not shown yet, unless it is on.
    let known = |c: &Choice| {
        pick.on.contains(c)
            || lib
                .recipes
                .iter()
                .enumerate()
                .any(|(i, r)| c.fits(r, lib.traits(i)))
    };
    let row = |label, in_row: fn(&Choice) -> bool| ChipRow {
        label,
        chips: Choice::all()
            .into_iter()
            .filter(|c| in_row(c) && known(c))
            .map(chip)
            .collect(),
    };
    let mut rows = vec![
        row("Nhóm món", |c| matches!(c, Choice::Group(_))),
        row("Nguyên liệu chính", |c| matches!(c, Choice::Main(_))),
        row("Mỗi phần ăn", |c| {
            !matches!(
                c,
                Choice::Group(_) | Choice::Kind(_) | Choice::Main(_) | Choice::For(_)
            )
        }),
        row("Khi có bệnh", |c| matches!(c, Choice::For(_))),
    ];
    // The kinds only show once their group is picked.
    if pick.on.contains(&Choice::Group(RecipeGroup::Cake)) {
        rows.insert(1, row("Loại bánh, chè", |c| matches!(c, Choice::Kind(_))));
    }

    let conditions: Vec<Condition> = pick
        .on
        .iter()
        .filter_map(|c| match c {
            Choice::For(c) => Some(*c),
            _ => None,
        })
        .collect();
    let mut shown: Vec<usize> = found
        .iter()
        .copied()
        .filter(|&i| pick.passes(&lib.recipes[i], lib.traits(i), None))
        .collect();
    // For a condition: the worst of the picked ones decides, best dish first.
    let stands = |i: usize| {
        conditions
            .iter()
            .filter_map(|&c| lib.traits(i).fit(c))
            .fold((Level::Within, 1.0f64), |(level, by), f| {
                (level.max(f.level), by.max(f.excess()))
            })
    };
    if !conditions.is_empty() {
        shown.sort_by(|&a, &b| {
            let (a, b) = (stands(a), stands(b));
            a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
        });
    }
    let within = shown
        .iter()
        .filter(|&&i| stands(i).0 == Level::Within)
        .count();
    let mut drops = Vec::new();
    if shown.is_empty() {
        for &c in &pick.on {
            let next = pick.toggled(c);
            drops.push(Chip {
                label: c.label(),
                href: next.href(base, 1),
                count: count(&next, None),
                on: true,
            });
        }
        drops.retain(|d| d.count > 0);
    }
    let last = shown.len().div_ceil(PER_PAGE).max(1);
    let at = query.trang.parse().unwrap_or(1).clamp(1, last);
    let cards = shown
        .iter()
        .skip((at - 1) * PER_PAGE)
        .take(PER_PAGE)
        .map(|&i| {
            let mut card = card(&s, &lib.recipes[i]);
            let fits = conditions.iter().filter_map(|&c| lib.traits(i).fit(c));
            card.fits = fits
                .map(|f| {
                    let figure =
                        |c| short_text(lib, c).map(|text| (text, c.state == State::Within));
                    (
                        f.condition.label(),
                        f.checks.iter().filter_map(figure).collect(),
                    )
                })
                .collect();
            card
        })
        .collect();
    let page = chrome(
        &s,
        "Công thức nấu ăn",
        "Công thức có hình cho từng bước, calo và muối của mỗi phần, kèm ảnh tóm tắt để tải về.",
        "nau-an",
        "/nau-an",
    );
    let mut hidden = pick.pairs();
    hidden.retain(|(k, _)| *k != "q");
    let view = RecipesPage {
        page,
        hidden,
        rows,
        conditions: conditions.iter().map(|c| (c.label(), c.guide())).collect(),
        within,
        fit_guide: fit::GUIDE,
        any: pick != Pick::default(),
        clear: format!("{base}/nau-an"),
        total: shown.len(),
        cards,
        drops,
        at,
        last,
        before: pick.href(base, at - 1),
        after: pick.href(base, at + 1),
        q: pick.q,
    };
    html(StatusCode::OK, view.render(), PAGE_CACHE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query(q: &str, nhom: &str, chinh: &str, kcal: &str) -> ListQuery {
        ListQuery {
            q: q.into(),
            nhom: nhom.into(),
            loai: String::new(),
            chinh: chinh.into(),
            kcal: kcal.into(),
            dam: String::new(),
            muoi: String::new(),
            duong: String::new(),
            beo: String::new(),
            benh: String::new(),
            chay: String::new(),
            trang: String::new(),
        }
    }

    #[test]
    fn address_and_back() {
        let p = Pick::of(&query("thịt & rau", "kho", "ga,heo,nope", ""));
        assert_eq!(
            p.href("", 2),
            "/nau-an?q=th%E1%BB%8Bt%20%26%20rau&nhom=kho&chinh=heo,ga&trang=2"
        );
        let other = p.toggled(Choice::Group(RecipeGroup::Soup));
        assert!(other.href("", 1).contains("nhom=canh&"));
        assert_eq!(other.toggled(Choice::Group(RecipeGroup::Soup)).on.len(), 2);
        assert_eq!(Pick::default().href("", 1), "/nau-an");
    }

    #[test]
    fn cake_kinds() {
        let mut q = query("", "banh-che", "", "");
        q.loai = "che,mi,nope".into();
        let p = Pick::of(&q);
        assert_eq!(p.href("", 1), "/nau-an?nhom=banh-che&loai=mi,che");
        // Another group, or none, takes the kinds away.
        let soup = p.toggled(Choice::Group(RecipeGroup::Soup));
        assert_eq!(soup.href("", 1), "/nau-an?nhom=canh");
        let none = p.toggled(Choice::Group(RecipeGroup::Cake));
        assert_eq!(none.href("", 1), "/nau-an");
        q.nhom = String::new();
        assert_eq!(Pick::of(&q), Pick::default());
        // Every dish of the group is in a kind, and every kind has dishes.
        let lib = Library::load().unwrap();
        let mut seen = [0; CAKE_KINDS.len()];
        for (i, r) in lib.recipes.iter().enumerate() {
            if r.group == RecipeGroup::Cake {
                let kinds: Vec<usize> = (0..CAKE_KINDS.len())
                    .filter(|&k| Choice::Kind(k).fits(r, lib.traits(i)))
                    .collect();
                assert!(!kinds.is_empty(), "{}: no kind in {:?}", r.slug, r.tags);
                kinds.iter().for_each(|&k| seen[k] += 1);
            }
        }
        assert!(seen.iter().all(|&n| n > 0), "{seen:?}");
    }

    #[test]
    fn words_turn_filters_on() {
        let p = Pick::of(&query("canh ít muối", "", "", ""));
        assert_eq!((p.q.as_str(), &p.on[..]), ("canh", &[Choice::Salt][..]));
    }

    #[test]
    fn two_conditions_need_both() {
        let lib = Library::load().unwrap();
        let mut q = query("", "", "", "");
        let mut n = |benh: &str| {
            q.benh = benh.into();
            let p = Pick::of(&q);
            (0..lib.recipes.len())
                .filter(|&i| p.passes(&lib.recipes[i], lib.traits(i), None))
                .count()
        };
        let (one, other, both) = (n("huyet-ap"), n("gut"), n("huyet-ap,gut"));
        assert!(
            both > 0 && both < one && both < other,
            "{one} {other} {both}"
        );
        q.benh = "gut,nope,tieu-duong".into();
        assert_eq!(Pick::of(&q).href("", 1), "/nau-an?benh=tieu-duong,gut");
    }

    #[test]
    fn choices_add_up_and_filters_narrow() {
        let lib = Library::load().unwrap();
        let n = |p: &Pick| {
            (0..lib.recipes.len())
                .filter(|&i| p.passes(&lib.recipes[i], lib.traits(i), None))
                .count()
        };
        let beef = n(&Pick::of(&query("", "", "bo", "")));
        let both = n(&Pick::of(&query("", "", "bo,ga", "")));
        let salad = n(&Pick::of(&query("", "goi", "bo,ga", "")));
        assert!(beef > 0 && both > beef && salad < both);
        assert_eq!(n(&Pick::default()), lib.recipes.len());
    }
}
