//! Public pages. Every page is server-rendered; JavaScript only adds instant
//! search, the theme toggle and click-to-load videos.

use askama::Template;
use axum::extract::{Path, Query, State};
use axum::http::header::CACHE_CONTROL;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use qhealth_content::*;
use serde::Deserialize;

use crate::app::{Shared, html, theme_of};

const PAGE_CACHE: &str = "public, max-age=300";

/// What the layout needs on every page.
pub struct Chrome<'a> {
    pub title: String,
    pub description: String,
    /// Which top navigation item is current (`dinh-duong`, `thuoc`…).
    pub nav: &'static str,
    pub theme: &'static str,
    pub canonical: String,
    pub path: String,
    pub css: &'a str,
    pub js: &'a str,
    pub icon: &'a str,
    pub noindex: bool,
    pub q: String,
}

impl Chrome<'_> {
    /// The top navigation, for the layout.
    pub fn nav_items(&self) -> &'static [NavItem] {
        &NAV
    }
}

pub struct NavItem {
    pub key: &'static str,
    pub href: &'static str,
    pub label: &'static str,
}

/// The top navigation, in order.
pub const NAV: [NavItem; 7] = [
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
        key: "theo-tuoi",
        href: "/theo-tuoi",
        label: "Theo độ tuổi",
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

pub fn chrome<'a>(
    s: &'a Shared,
    headers: &HeaderMap,
    title: impl Into<String>,
    description: impl Into<String>,
    nav: &'static str,
    path: impl Into<String>,
) -> Chrome<'a> {
    let path = path.into();
    Chrome {
        title: title.into(),
        description: description.into(),
        nav,
        theme: theme_of(headers),
        canonical: format!("{}{}", s.cfg.public_origin, path),
        path,
        css: s.assets.url("css/app.css"),
        js: s.assets.url("js/app.js"),
        icon: s.assets.url("static/favicon.svg"),
        noindex: false,
        q: String::new(),
    }
}

/// Vietnamese number format: decimal comma, dot for thousands, at most two
/// decimals, no trailing zeros.
pub fn vn_num(v: f64) -> String {
    let rounded = (v * 100.0).round() / 100.0;
    let int = rounded.trunc() as i64;
    let frac = ((rounded.fract().abs()) * 100.0).round() as i64;
    let digits = int.abs().to_string();
    let mut grouped = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            grouped.push('.');
        }
        grouped.push(c);
    }
    let sign = if rounded < 0.0 { "-" } else { "" };
    match frac {
        0 => format!("{sign}{grouped}"),
        f if f % 10 == 0 => format!("{sign}{grouped},{}", f / 10),
        f => format!("{sign}{grouped},{f:02}"),
    }
}

// ---------------------------------------------------------------- home

#[derive(Template)]
#[template(path = "home.html")]
struct HomePage<'a> {
    page: Chrome<'a>,
    lib: &'a Library,
    stages: &'a [Stage],
}

pub async fn home(State(s): State<Shared>, headers: HeaderMap) -> Response {
    let page = chrome(
        &s,
        &headers,
        "QHealth: sổ tay sức khỏe gia đình",
        "Dinh dưỡng, thực phẩm, thuốc, thực phẩm chức năng và việc cần làm theo từng độ tuổi, có nguồn Bộ Y tế.",
        "",
        "/",
    );
    html(
        StatusCode::OK,
        HomePage {
            page,
            lib: &s.lib,
            stages: &s.lib.stages,
        }
        .render(),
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

pub async fn nutrients(State(s): State<Shared>, headers: HeaderMap) -> Response {
    let groups = NutrientGroup::ALL
        .iter()
        .map(|&g| NutrientGroupView {
            label: g.label(),
            key: g.key(),
            items: s.lib.nutrients.iter().filter(|n| n.group == g).collect(),
        })
        .filter(|g| !g.items.is_empty())
        .collect();
    let page = chrome(
        &s,
        &headers,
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

pub async fn nutrient(
    State(s): State<Shared>,
    headers: HeaderMap,
    Path(slug): Path<String>,
) -> Response {
    let Some(n) = s.lib.nutrient(&slug) else {
        return not_found(State(s.clone()), headers).await;
    };
    let rich = s
        .lib
        .foods_rich_in(&n.slug, 8)
        .into_iter()
        .map(|(f, v)| (f, format!("{} {}", vn_num(v), n.unit)))
        .collect();
    let page = chrome(
        &s,
        &headers,
        n.name.clone(),
        n.summary.clone(),
        "dinh-duong",
        format!("/dinh-duong/{}", n.slug),
    );
    let p = NutrientPage {
        page,
        n,
        group: n.group.label(),
        rich,
        supplements: s.lib.supplements_for(&n.slug).collect(),
        refs: s.lib.sources_of(&n.refs),
        lib: &s.lib,
    };
    html(StatusCode::OK, p.render(), PAGE_CACHE)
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

fn per(f: &Food, key: &str) -> String {
    f.per_100g
        .get(key)
        .map(|v| vn_num(*v))
        .unwrap_or_else(|| "–".into())
}

pub async fn foods(
    State(s): State<Shared>,
    headers: HeaderMap,
    Query(q): Query<FoodsQuery>,
) -> Response {
    let choices: Vec<&Nutrient> = s.lib.ranked_nutrients().collect();
    let rank = choices
        .iter()
        .find(|n| n.slug == q.chat)
        .map(|&n| RankView {
            n,
            rows: s
                .lib
                .foods_rich_in(&n.slug, usize::MAX)
                .into_iter()
                .map(|(food, v)| RankRow {
                    food,
                    group: food.group.label(),
                    amount: vn_num(v),
                })
                .collect(),
        });
    let groups = FoodGroup::ALL
        .iter()
        .map(|&g| FoodGroupView {
            label: g.label(),
            items: s
                .lib
                .foods
                .iter()
                .filter(|f| f.group == g)
                .map(|f| FoodRow {
                    food: f,
                    energy: per(f, "nang-luong"),
                    protein: per(f, "protein"),
                })
                .collect(),
        })
        .filter(|g| !g.items.is_empty())
        .collect();
    let (title, path) = match &rank {
        Some(r) => (
            format!("Thực phẩm nhiều {}", lower_first(&r.n.name)),
            format!("/thuc-pham?chat={}", r.n.slug),
        ),
        None => (
            "Thực phẩm và thành phần dinh dưỡng".to_owned(),
            "/thuc-pham".to_owned(),
        ),
    };
    let page = chrome(
        &s,
        &headers,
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
    group: &'static str,
    rows: Vec<CompositionRow<'a>>,
    refs: Vec<&'a Source>,
}

pub async fn food(
    State(s): State<Shared>,
    headers: HeaderMap,
    Path(slug): Path<String>,
) -> Response {
    let Some(f) = s.lib.food(&slug) else {
        return not_found(State(s.clone()), headers).await;
    };
    // Rows in the order of the nutrient list, not alphabetical.
    let rows = s
        .lib
        .nutrients
        .iter()
        .filter_map(|n| {
            f.per_100g.get(&n.slug).map(|v| CompositionRow {
                nutrient: n,
                value: vn_num(*v),
            })
        })
        .collect();
    let summary = if f.summary.is_empty() {
        format!("Thành phần dinh dưỡng của {} trong 100 g.", f.name)
    } else {
        f.summary.clone()
    };
    let page = chrome(
        &s,
        &headers,
        f.name.clone(),
        summary,
        "thuc-pham",
        format!("/thuc-pham/{}", f.slug),
    );
    html(
        StatusCode::OK,
        FoodPage {
            page,
            f,
            group: f.group.label(),
            rows,
            refs: s.lib.sources_of(&f.refs),
        }
        .render(),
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

pub async fn stages(State(s): State<Shared>, headers: HeaderMap) -> Response {
    let page = chrome(
        &s,
        &headers,
        "Theo độ tuổi: cần làm gì để phòng bệnh",
        "Tiêm chủng, khám định kỳ, tầm soát, dinh dưỡng và vận động cho từng giai đoạn của đời người.",
        "theo-tuoi",
        "/theo-tuoi",
    );
    html(
        StatusCode::OK,
        StagesPage {
            page,
            stages: &s.lib.stages,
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
    lib: &'a Library,
}

impl<'a> StagePage<'a> {
    fn action_sources(&self, a: &'a Action) -> Vec<&'a Source> {
        self.lib.sources_of(&a.refs)
    }
}

pub async fn stage(
    State(s): State<Shared>,
    headers: HeaderMap,
    Path(slug): Path<String>,
) -> Response {
    let list = &s.lib.stages;
    let Some(pos) = list.iter().position(|st| st.slug == slug) else {
        return not_found(State(s.clone()), headers).await;
    };
    let st = &list[pos];
    let page = chrome(
        &s,
        &headers,
        format!("{} ({})", st.name, st.ages),
        st.summary.clone(),
        "theo-tuoi",
        format!("/theo-tuoi/{}", st.slug),
    );
    let p = StagePage {
        page,
        st,
        prev: pos.checked_sub(1).and_then(|i| list.get(i)),
        next: list.get(pos + 1),
        lib: &s.lib,
    };
    html(StatusCode::OK, p.render(), PAGE_CACHE)
}

// ---------------------------------------------------------------- medicines

#[derive(Template)]
#[template(path = "medicines.html")]
struct MedicinesPage<'a> {
    page: Chrome<'a>,
    groups: Vec<(String, Vec<&'a Medicine>)>,
}

pub async fn medicines(State(s): State<Shared>, headers: HeaderMap) -> Response {
    let mut groups: Vec<(String, Vec<&Medicine>)> = Vec::new();
    for m in &s.lib.medicines {
        match groups.iter_mut().find(|(g, _)| *g == m.group) {
            Some((_, list)) => list.push(m),
            None => groups.push((m.group.clone(), vec![m])),
        }
    }
    let page = chrome(
        &s,
        &headers,
        "Thuốc thường gặp trong gia đình",
        "Công dụng, lưu ý và nhóm thuốc kê đơn hay không kê đơn. Không thay cho chỉ định của bác sĩ.",
        "thuoc",
        "/thuoc",
    );
    html(
        StatusCode::OK,
        MedicinesPage { page, groups }.render(),
        PAGE_CACHE,
    )
}

#[derive(Template)]
#[template(path = "medicine.html")]
struct MedicinePage<'a> {
    page: Chrome<'a>,
    m: &'a Medicine,
    refs: Vec<&'a Source>,
}

pub async fn medicine(
    State(s): State<Shared>,
    headers: HeaderMap,
    Path(slug): Path<String>,
) -> Response {
    let Some(m) = s.lib.medicine(&slug) else {
        return not_found(State(s.clone()), headers).await;
    };
    let page = chrome(
        &s,
        &headers,
        m.name.clone(),
        m.summary.clone(),
        "thuoc",
        format!("/thuoc/{}", m.slug),
    );
    html(
        StatusCode::OK,
        MedicinePage {
            page,
            m,
            refs: s.lib.sources_of(&m.refs),
        }
        .render(),
        PAGE_CACHE,
    )
}

// ---------------------------------------------------------------- supplements

#[derive(Template)]
#[template(path = "supplements.html")]
struct SupplementsPage<'a> {
    page: Chrome<'a>,
    items: Vec<&'a Supplement>,
}

pub async fn supplements(State(s): State<Shared>, headers: HeaderMap) -> Response {
    let mut items: Vec<&Supplement> = s.lib.supplements.iter().collect();
    items.sort_by(|a, b| {
        a.evidence
            .cmp(&b.evidence)
            .then_with(|| a.name.cmp(&b.name))
    });
    let page = chrome(
        &s,
        &headers,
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

pub async fn supplement(
    State(s): State<Shared>,
    headers: HeaderMap,
    Path(slug): Path<String>,
) -> Response {
    let Some(sp) = s.lib.supplement(&slug) else {
        return not_found(State(s.clone()), headers).await;
    };
    let page = chrome(
        &s,
        &headers,
        sp.name.clone(),
        sp.summary.clone(),
        "tpcn",
        format!("/thuc-pham-chuc-nang/{}", sp.slug),
    );
    html(
        StatusCode::OK,
        SupplementPage {
            page,
            sp,
            nutrient: s.lib.nutrient(&sp.nutrient),
            refs: s.lib.sources_of(&sp.refs),
        }
        .render(),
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

pub async fn videos(State(s): State<Shared>, headers: HeaderMap) -> Response {
    let mut channels: Vec<ChannelView> = s
        .lib
        .channels
        .iter()
        .map(|c| ChannelView {
            c,
            videos: s
                .lib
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
        &headers,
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

pub async fn moh(State(s): State<Shared>, headers: HeaderMap) -> Response {
    let page = chrome(
        &s,
        &headers,
        "Khuyến cáo của Bộ Y tế",
        "Tháp dinh dưỡng, lời khuyên dinh dưỡng hợp lý, giới hạn muối và đường, tiêm chủng và khám sức khỏe theo hướng dẫn chính thức.",
        "bo-y-te",
        "/bo-y-te",
    );
    html(
        StatusCode::OK,
        MohPage {
            page,
            guides: s.lib.guides_in("bo-y-te").collect(),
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
    refs: Vec<&'a Source>,
}

pub async fn guide(
    State(s): State<Shared>,
    headers: HeaderMap,
    Path(slug): Path<String>,
) -> Response {
    let Some(g) = s.lib.guide(&slug) else {
        return not_found(State(s.clone()), headers).await;
    };
    let nav = if g.meta.section == "bo-y-te" {
        "bo-y-te"
    } else {
        ""
    };
    let page = chrome(
        &s,
        &headers,
        g.meta.title.clone(),
        g.meta.summary.clone(),
        nav,
        format!("/huong-dan/{}", g.meta.slug),
    );
    html(
        StatusCode::OK,
        GuidePage {
            page,
            g,
            refs: s.lib.sources_of(&g.meta.refs),
        }
        .render(),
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
const SOURCE_GROUPS: [(&str, &str); 6] = [
    ("dd-", "Dinh dưỡng"),
    ("tp-", "Thực phẩm"),
    ("yt-", "Độ tuổi, tiêm chủng và hướng dẫn của Bộ Y tế"),
    ("th-", "Thuốc và thực phẩm chức năng"),
    ("vd-", "Kênh bác sĩ"),
    ("cc-", "Công cụ"),
];

pub async fn sources(State(s): State<Shared>, headers: HeaderMap) -> Response {
    let mut sources: Vec<&Source> = s.lib.sources.iter().collect();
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
        &headers,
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
        vn_dot(end - start)
    }
}

/// A number for an SVG attribute (always a dot).
fn vn_dot(v: f64) -> String {
    format!("{v:.1}")
}

pub async fn bmi(
    State(s): State<Shared>,
    headers: HeaderMap,
    Query(q): Query<BmiQuery>,
) -> Response {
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
                        value: vn_num(v),
                        band: bmi::band(v),
                        pos: vn_dot(bmi::position(v)),
                        waist_over: limit.zip(waist).map(|(l, w)| w >= l),
                        waist_limit: limit.map(vn_num).unwrap_or_default(),
                    });
                }
                Err(e) => error = e,
            },
            _ => error = "Hãy nhập chiều cao (cm) và cân nặng (kg) bằng số.",
        }
    }
    let page = chrome(
        &s,
        &headers,
        "Tính chỉ số BMI",
        "Nhập chiều cao, cân nặng để biết thiếu cân, bình thường, thừa cân hay béo phì theo ngưỡng Bộ Y tế dùng cho người châu Á.",
        "bmi",
        "/bmi",
    );
    let ids = [
        "cc-qd2892-beo-phi".to_owned(),
        "yt-qd5481-dai-thao-duong".to_owned(),
        "cc-who-bmi-5-19".to_owned(),
        "cc-who-child-growth".to_owned(),
    ];
    let refs = s.lib.sources_of(&ids);
    let bands_json = serde_json::to_string(&bmi::BANDS).unwrap_or_default();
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

pub async fn search(
    State(s): State<Shared>,
    headers: HeaderMap,
    Query(q): Query<SearchQuery>,
) -> Response {
    let query: String = q.q.chars().take(100).collect();
    let hits = s.lib.search(&query, 50);
    let mut page = chrome(
        &s,
        &headers,
        if query.trim().is_empty() {
            "Tìm kiếm".to_owned()
        } else {
            format!("Tìm: {}", query.trim())
        },
        "Tìm chất dinh dưỡng, thực phẩm, thuốc, độ tuổi.",
        "",
        "/tim-kiem",
    );
    page.noindex = true;
    page.q = query;
    html(
        StatusCode::OK,
        SearchPage {
            page,
            hits,
            topics: &TOPICS,
        }
        .render(),
        "no-cache",
    )
}

#[derive(serde::Serialize)]
struct Suggestion<'a> {
    kind: &'a str,
    title: &'a str,
    url: &'a str,
}

/// Suggestions while typing. The ranking lives on the server only; the query
/// is neither logged nor cached.
pub async fn suggest(State(s): State<Shared>, Query(q): Query<SearchQuery>) -> Response {
    let query: String = q.q.chars().take(100).collect();
    let list: Vec<Suggestion> = s
        .lib
        .suggest(&query, 8)
        .into_iter()
        .map(|e| Suggestion {
            kind: e.kind,
            title: &e.title,
            url: &e.url,
        })
        .collect();
    ([(CACHE_CONTROL, "no-store")], axum::Json(list)).into_response()
}

// ---------------------------------------------------------------- 404

#[derive(Template)]
#[template(path = "not_found.html")]
struct NotFoundPage<'a> {
    page: Chrome<'a>,
}

pub async fn not_found(State(s): State<Shared>, headers: HeaderMap) -> Response {
    let mut page = chrome(&s, &headers, "Không tìm thấy trang", "", "", "/404");
    page.noindex = true;
    html(
        StatusCode::NOT_FOUND,
        NotFoundPage { page }.render(),
        "no-store",
    )
}

#[cfg(test)]
mod tests {
    use super::vn_num;

    #[test]
    fn numbers() {
        assert_eq!(vn_num(0.0), "0");
        assert_eq!(vn_num(2200.0), "2.200");
        assert_eq!(vn_num(1234567.5), "1.234.567,5");
        assert_eq!(vn_num(0.25), "0,25");
        assert_eq!(vn_num(3.104), "3,1");
        assert_eq!(vn_num(-1.5), "-1,5");
    }
}
