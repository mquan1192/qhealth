//! The downloadable picture of a recipe: the whole recipe, from the
//! ingredients to the plate, on one PNG in the shape of a phone's screen. The
//! layout is written as SVG here and turned into pixels by resvg, with the
//! fonts of `fonts/`; [`png`] keeps the file and the memory small.
//!
//! SVG does not wrap text, so [`Type::wrap`] measures it with the same fonts.

use std::collections::HashMap;
use std::fmt::Write as _;

use qhealth_content::{Library, Recipe, RecipeStep, lower_first};
use resvg::usvg::{Font, FontData, FontKey, FontResolver};
use resvg::{tiny_skia, usvg};
use skrifa::instance::{LocationRef, Size};
use skrifa::{FontRef, MetadataProvider};

use crate::recipes::{Facts, amount_text, art, clock, duration};

const REGULAR: &[u8] = include_bytes!("../fonts/BeVietnamPro-Regular.ttf");
const BOLD: &[u8] = include_bytes!("../fonts/BeVietnamPro-Bold.ttf");

/// Height by width of a phone's screen (19.5 : 9). [`layout`] finds the
/// narrowest width, in steps of 20 units, that gives this shape.
const SHAPE: f32 = 19.5 / 9.0;
const WIDTHS: std::ops::RangeInclusive<u16> = 65..=110;
/// Pixels per unit. Body text of 27 units is then 54 pixels high, as much as
/// text of 18 points on a phone with three pixels per point: whoever zooms in
/// until it reads like a page still sees one pixel for one pixel.
pub const FULL: f32 = 2.0;
/// For the preview on the page.
pub const SMALL: f32 = 0.5;
const EDGE: f32 = 56.0;

const REPO: &str = "github.com/mquan1192/qhealth";

const PAPER: &str = "#f6f4ee";
const INK: &str = "#18231f";
const MUTED: &str = "#56625d";
const GREEN: &str = "#0e6b55";
const FOOD: &str = "#a35a00";

/// Gives resvg the two fonts above.
struct Fonts;

impl FontResolver for Fonts {
    fn select_font(&self, font: &Font) -> Option<FontKey> {
        Some(FontKey(u64::from(font.weight() >= 600)))
    }

    fn select_fallback(&self, _: char, _: &Font, _: &[FontKey]) -> Option<FontKey> {
        None
    }

    fn load(&self, key: FontKey) -> Option<FontData> {
        Some(FontData::new(if key.0 == 1 { BOLD } else { REGULAR }, 0))
    }
}

struct Weight<'a>(FontRef<'a>);

impl Weight<'_> {
    /// Width of a character for a font size of 1; `None` without a glyph.
    fn advance(&self, c: char) -> Option<f32> {
        let glyph = self.0.charmap().map(c)?;
        self.0
            .glyph_metrics(Size::new(1.0), LocationRef::default())
            .advance_width(glyph)
    }

    fn width(&self, s: &str, size: f32) -> f32 {
        s.chars()
            .map(|c| self.advance(c).unwrap_or(1.0) * size)
            .sum()
    }
}

struct Type<'a> {
    regular: Weight<'a>,
    bold: Weight<'a>,
}

impl Type<'static> {
    fn load() -> Result<Self, String> {
        let face = |b: &'static [u8]| FontRef::new(b).map_err(|e| format!("poster font: {e}"));
        Ok(Self {
            regular: Weight(face(REGULAR)?),
            bold: Weight(face(BOLD)?),
        })
    }
}

impl Type<'_> {
    fn weight(&self, bold: bool) -> &Weight<'_> {
        if bold { &self.bold } else { &self.regular }
    }

    /// Breaks a text into lines no wider than `max`.
    fn wrap(&self, s: &str, size: f32, bold: bool, max: f32) -> Vec<String> {
        let w = self.weight(bold);
        let mut lines = Vec::new();
        let mut line = String::new();
        for piece in pieces(s) {
            let candidate = format!("{line}{piece}");
            if !line.is_empty() && w.width(candidate.trim_end(), size) > max {
                lines.push(line.trim_end().to_owned());
                line = piece.trim_start().to_owned();
            } else {
                line = candidate;
            }
        }
        if !line.trim().is_empty() {
            lines.push(line.trim_end().to_owned());
        }
        lines
    }
}

/// The pieces a line may be broken between: words, with the space after them.
/// A number keeps its unit, and `·` its left neighbour.
fn pieces(s: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in s.split_inclusive(' ') {
        match out.last_mut() {
            Some(last) if word.starts_with('·') || ends_in_number(last) => last.push_str(word),
            _ => out.push(word.to_owned()),
        }
    }
    out
}

fn ends_in_number(s: &str) -> bool {
    s.trim_end()
        .ends_with(|c: char| c.is_ascii_digit() || c == '½')
}

/// A sentence per line of a list: easier to follow at the stove than a block.
fn sentences(s: &str) -> impl Iterator<Item = &str> {
    s.split_inclusive(". ").map(str::trim)
}

/// Lists: height of a line, room for the dot, space between two points.
const LEADING: f32 = 1.42;
const BULLET: f32 = 26.0;
const BETWEEN: f32 = 5.0;

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Font size, weight and colour of a text.
#[derive(Clone, Copy)]
struct Style {
    size: f32,
    bold: bool,
    fill: &'static str,
}

const fn style(size: f32, bold: bool, fill: &'static str) -> Style {
    Style { size, bold, fill }
}

/// The drawing under construction.
struct Sheet<'a> {
    ty: Type<'a>,
    svg: String,
}

impl Sheet<'_> {
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, fill: &str) {
        let _ = write!(
            self.svg,
            r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="{fill}"/>"#
        );
    }

    /// One line; `y` is the baseline.
    fn line(&mut self, x: f32, y: f32, s: &str, st: Style) {
        let weight = if st.bold { 700 } else { 400 };
        let _ = write!(
            self.svg,
            r#"<text x="{x}" y="{y}" font-size="{}" font-weight="{weight}" fill="{}">{}</text>"#,
            st.size,
            st.fill,
            escape(s)
        );
    }

    /// One line made smaller when it would be wider than `max`.
    fn fitted(&mut self, x: f32, y: f32, max: f32, s: &str, st: Style) {
        let w = self.ty.weight(st.bold).width(s, st.size);
        let size = st.size * (max / w).min(1.0);
        self.line(x, y, s, Style { size, ..st });
    }

    fn right(&mut self, x: f32, y: f32, s: &str, st: Style) {
        let w = self.ty.weight(st.bold).width(s, st.size);
        self.line(x - w, y, s, st);
    }

    fn centre(&mut self, x: f32, y: f32, s: &str, st: Style) {
        let w = self.ty.weight(st.bold).width(s, st.size);
        self.line(x - w / 2.0, y, s, st);
    }

    /// Wrapped text from `y` (its top) down; returns where it ends.
    fn block(&mut self, x: f32, y: f32, max: f32, s: &str, st: Style, leading: f32) -> f32 {
        let step = st.size * leading;
        let lines = self.ty.wrap(s, st.size, st.bold, max);
        for (i, l) in lines.iter().enumerate() {
            // The baseline sits in the middle of the line's box.
            let y = y + step * i as f32 + step / 2.0 + st.size * 0.36;
            self.line(x, y, l, st);
        }
        y + step * lines.len() as f32
    }

    /// The sentences of a text as a list; returns where it ends.
    fn list(&mut self, x: f32, y: f32, max: f32, s: &str, st: Style) -> f32 {
        let mut y = y;
        for one in sentences(s) {
            let middle = y + st.size * LEADING / 2.0;
            let _ = write!(
                self.svg,
                r#"<circle cx="{}" cy="{middle}" r="4.5" fill="{}"/>"#,
                x + 6.0,
                st.fill
            );
            y = self.block(x + BULLET, y, max - BULLET, one, st, LEADING) + BETWEEN;
        }
        y - BETWEEN
    }

    fn list_height(&self, max: f32, s: &str, st: Style) -> f32 {
        sentences(s)
            .map(|one| self.height(max - BULLET, one, st, LEADING) + BETWEEN)
            .sum::<f32>()
            - BETWEEN
    }

    fn height(&self, max: f32, s: &str, st: Style, leading: f32) -> f32 {
        self.ty.wrap(s, st.size, st.bold, max).len() as f32 * st.size * leading
    }

    fn art(&mut self, x: f32, y: f32, w: f32, name: &str) {
        let _ = write!(
            self.svg,
            r#"<g transform="translate({x} {y}) scale({})">{}</g>"#,
            w / 240.0,
            art(name)
        );
    }
}

/// The whole picture as SVG, with its width and height.
fn layout(lib: &Library, r: &Recipe, host: &str) -> Result<(String, f32, f32), String> {
    let mut last = None;
    for w in WIDTHS.map(|w| f32::from(w) * 20.0) {
        let (body, h) = sheet(lib, r, host, w)?;
        let fits = h <= w * SHAPE;
        last = Some((body, w, h));
        if fits {
            break;
        }
    }
    let (body, w, h) = last.ok_or("poster: no width")?;
    // What is left goes above and below, in the colours of head and foot.
    let full = h.max(w * SHAPE).round();
    let top = ((full - h) / 2.0).round();
    let doc = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{full}" viewBox="0 0 {w} {full}" font-family="Be Vietnam Pro"><rect width="{w}" height="{full}" fill="{GREEN}"/><g transform="translate(0 {top})"><rect width="{w}" height="{h}" fill="{PAPER}"/>{body}</g></svg>"#
    );
    Ok((doc, w, full))
}

/// Everything on a sheet `w` wide, with its height.
fn sheet(lib: &Library, r: &Recipe, host: &str, w: f32) -> Result<(String, f32), String> {
    let lang = lib.lang;
    let facts = Facts::of(lib, r);
    let mut s = Sheet {
        ty: Type::load()?,
        svg: String::new(),
    };
    let body = w - 2.0 * EDGE;
    let half = (body - GAP) / 2.0;

    // Title, with the finished dish.
    let title = style(76.0, true, "#ffffff");
    let lead = style(31.0, false, "#dcefe8");
    let pic = 480.0;
    let left = body - pic - 48.0;
    let text = s.height(left, &r.name, title, 1.2)
        + 16.0
        + s.height(left, &r.summary, lead, 1.5)
        + 24.0
        + 80.0;
    let head = (text + 104.0).max(pic / 1.5 + 88.0);
    s.rect(0.0, 0.0, w, head, 0.0, GREEN);
    let mut y = s.block(EDGE, (head - text) / 2.0, left, &r.name, title, 1.2) + 16.0;
    y = s.block(EDGE, y, left, &r.summary, lead, 1.5) + 24.0;
    let credit = lib.f("Theo kênh YouTube {0}", &[&r.video.channel]);
    s.line(EDGE, y + 30.0, &credit, style(31.0, true, "#ffffff"));
    let address = format!("youtube.com/{}", r.video.handle);
    s.line(EDGE, y + 72.0, &address, style(28.0, false, "#dcefe8"));
    s.art(w - EDGE - pic, (head - pic / 1.5) / 2.0, pic, r.cover());

    // One portion in numbers.
    let mut y = head + 32.0;
    let cells = [
        (
            lib.f("{0} phần", &[&r.servings.to_string()]),
            "Cả công thức",
        ),
        (format!("≈{} kcal", facts.kcal), "Mỗi phần"),
        (format!("{} g", facts.protein), "Đạm mỗi phần"),
        (format!("{} g", facts.salt), "Muối mỗi phần"),
    ];
    let cell = (body - 3.0 * GAP) / 4.0;
    for (i, (value, label)) in cells.iter().enumerate() {
        let x = EDGE + i as f32 * (cell + GAP);
        s.rect(x, y, cell, 116.0, 18.0, "#ffffff");
        let mid = x + cell / 2.0;
        s.centre(mid, y + 54.0, value, style(38.0, true, INK));
        s.centre(mid, y + 94.0, lib.t(label), style(25.0, false, MUTED));
    }
    y += 116.0 + 40.0;

    // Ingredients: each part goes to the shorter of two columns.
    s.line(EDGE, y + 32.0, lib.t("Nguyên liệu"), style(42.0, true, INK));
    y += 58.0;
    let mut ends = [y, y];
    let name = style(27.0, false, INK);
    for part in &r.parts {
        let col = usize::from(ends[1] < ends[0]);
        let (x, y) = (EDGE + col as f32 * (half + GAP), ends[col]);
        let h = 72.0 + part.items.len() as f32 * 44.0 + 14.0;
        s.rect(x, y, half, h, 18.0, "#ffffff");
        s.line(x + 28.0, y + 48.0, &part.title, style(29.0, true, FOOD));
        for (k, item) in part.items.iter().enumerate() {
            let base = y + 72.0 + k as f32 * 44.0 + 30.0;
            let amount = amount_text(lang, item, 1.0);
            let value = style(26.0, true, INK);
            let room = half - 56.0 - 16.0 - s.ty.bold.width(&amount, value.size);
            s.fitted(x + 28.0, base, room, &item.name, name);
            s.right(x + half - 28.0, base, &amount, value);
        }
        ends[col] = y + h + GAP;
    }
    y = ends[0].max(ends[1]);

    if !r.warning.is_empty() {
        let st = style(27.0, false, "#6f3a00");
        let h = s.list_height(body - 64.0, &r.warning, st) + 64.0 + 24.0;
        s.rect(EDGE, y, body, h, 18.0, "#fff3df");
        s.rect(EDGE, y, 8.0, h, 4.0, "#f1c27d");
        let title = style(29.0, true, "#6f3a00");
        s.line(EDGE + 32.0, y + 48.0, lib.t("Lưu ý an toàn"), title);
        s.list(EDGE + 32.0, y + 64.0, body - 64.0, &r.warning, st);
        y += h + GAP;
    }

    // The steps, two per row, read left to right.
    y += 16.0;
    s.line(EDGE, y + 32.0, lib.t("Cách làm"), style(42.0, true, INK));
    let mut time = lib.f("Đứng bếp ≈{0}", &[&duration(lib, r.work)]);
    if r.wait > 0 {
        time += &lib.f(", chờ ≈{0}", &[&duration(lib, r.wait)]);
    }
    s.right(w - EDGE, y + 32.0, &time, style(29.0, true, FOOD));
    y += 58.0;
    for (i, pair) in r.steps.chunks(2).enumerate() {
        let h = pair
            .iter()
            .map(|step| step_card(&s, half, step))
            .fold(0.0, f32::max);
        for (k, step) in pair.iter().enumerate() {
            let x = EDGE + k as f32 * (half + GAP);
            s.step(x, y, half, h, i * 2 + k + 1, step);
        }
        y += h + GAP;
    }

    // Where it comes from.
    y += 12.0;
    s.rect(0.0, y, w, 1000.0, 0.0, GREEN);
    let white = style(27.0, false, "#ffffff");
    let bold = style(33.0, true, "#ffffff");
    let right = EDGE + half + GAP;
    let top = y + 32.0;
    // Two credits: whose recipe it is, and who made this sheet.
    s.line(EDGE, top + 32.0, &credit, bold);
    s.line(EDGE, top + 76.0, &lib.f("Kênh: {0}", &[&address]), white);
    let clip = format!("youtu.be/{}", r.video.id);
    let last = r.steps.last().map_or(0, |s| s.end);
    let watch = lib.f("Xem video {0} phút: {1}", &[&clock(last), &clip]);
    s.fitted(EDGE, top + 116.0, half, &watch, white);
    s.line(
        right,
        top + 32.0,
        lib.t("Trình bày và tính dinh dưỡng: QHealth"),
        bold,
    );
    let page = format!("{host}{}/nau-an/{}", lang.base(), r.slug);
    s.fitted(right, top + 76.0, half, &page, white);
    s.line(right, top + 116.0, &lib.f("Mã nguồn: {0}", &[REPO]), white);
    let note = lib.t(
        "Số có dấu ≈ và thời gian sơ chế là QHealth ước lượng. Calo, đạm và muối do QHealth tính từ nguyên liệu, như khi ăn hết cả phần nước. Hình vẽ của QHealth.",
    );
    let small = style(24.0, false, "#dcefe8");
    let end = s.block(EDGE, top + 142.0, body, note, small, 1.5);
    Ok((s.svg, end + 36.0))
}

/// Space between cards, the drawing of a step, and the space inside a card.
const GAP: f32 = 22.0;
const ART: f32 = 276.0;
const PAD: f32 = 24.0;
const STEP: Style = style(33.0, true, INK);
const BRIEF: Style = style(27.0, false, INK);
const DONE: Style = style(26.0, true, GREEN);
const HOW: Style = style(26.0, true, FOOD);

/// Height of the card of a step: the drawing with the title beside it, and
/// the text below.
fn step_card(s: &Sheet, w: f32, step: &RecipeStep) -> f32 {
    let max = w - 2.0 * PAD;
    let done = done_text(step).map_or(0.0, |d| 10.0 + s.height(max, &d, DONE, LEADING));
    PAD + ART / 1.5 + 14.0 + s.list_height(max, &step.brief, BRIEF) + done + PAD
}

/// The last line of a card: how to see that the step is done.
fn done_text(step: &RecipeStep) -> Option<String> {
    (!step.done.is_empty()).then(|| format!("Đạt khi: {}", lower_first(&step.done)))
}

/// Time and heat, below the title.
fn how(step: &RecipeStep) -> String {
    [step.time.as_str(), step.heat.as_str()]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

impl Sheet<'_> {
    fn step(&mut self, x: f32, y: f32, w: f32, h: f32, number: usize, step: &RecipeStep) {
        self.rect(x, y, w, h, 20.0, "#ffffff");
        self.art(x + PAD, y + PAD, ART, &step.art);
        let tx = x + PAD + ART + 26.0;
        let tw = x + w - PAD - tx;
        let how = how(step);
        let title = self.height(tw, &step.title, STEP, 1.3) + self.height(tw, &how, HOW, 1.35);
        let top = y + PAD + (ART / 1.5 - 56.0 - 14.0 - title) / 2.0;
        let _ = write!(
            self.svg,
            r#"<circle cx="{}" cy="{}" r="28" fill="{GREEN}"/>"#,
            tx + 28.0,
            top + 28.0
        );
        let white = style(32.0, true, "#ffffff");
        self.centre(tx + 28.0, top + 39.5, &number.to_string(), white);
        let next = self.block(tx, top + 70.0, tw, &step.title, STEP, 1.3);
        self.block(tx, next, tw, &how, HOW, 1.35);
        let below = y + PAD + ART / 1.5 + 14.0;
        let max = w - 2.0 * PAD;
        let end = self.list(x + PAD, below, max, &step.brief, BRIEF);
        if let Some(done) = done_text(step) {
            self.block(x + PAD, end + 10.0, max, &done, DONE, LEADING);
        }
    }
}

/// Renders the picture. Call it from a blocking thread, one at a time.
///
/// The drawing has flat colours, so 256 of them are enough: one byte per
/// pixel instead of four, and a much smaller file for a difference nobody
/// sees. They are picked from a small rendering first. The large one is drawn
/// in bands, so that it never is in memory as a whole.
pub fn png(lib: &Library, r: &Recipe, host: &str, scale: f32) -> Result<Vec<u8>, String> {
    let (doc, w, h) = layout(lib, r, host)?;
    let fonts = usvg::Resolvers {
        font: &Fonts,
        ..usvg::Resolvers::default()
    };
    let tree = usvg::Tree::from_str(&doc, &usvg::Options::default(), &fonts)
        .map_err(|e| format!("poster: {e}"))?;
    let mut palette = Palette::of(&bands(&tree, w, h, SMALL)?.collect::<Vec<_>>());

    let failed = |e: png::EncodingError| format!("poster: {e}");
    let (width, height) = ((w * scale) as u32, (h * scale) as u32);
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(png::ColorType::Indexed);
    encoder.set_palette(palette.colours.concat());
    encoder.set_compression(png::Compression::High);
    encoder.set_filter(png::Filter::NoFilter);
    let mut writer = encoder.write_header().map_err(failed)?;
    let mut stream = writer.stream_writer().map_err(failed)?;
    for band in bands(&tree, w, h, scale)? {
        let row: Vec<u8> = band
            .pixels()
            .iter()
            .map(|p| palette.index(rgb(*p)))
            .collect();
        std::io::Write::write_all(&mut stream, &row).map_err(|e| format!("poster: {e}"))?;
    }
    stream.finish().map_err(failed)?;
    writer.finish().map_err(failed)?;
    Ok(out)
}

/// Rows drawn at a time.
const BAND: u32 = 512;

/// The drawing from top to bottom, in pieces.
fn bands(
    tree: &usvg::Tree,
    w: f32,
    h: f32,
    scale: f32,
) -> Result<impl Iterator<Item = tiny_skia::Pixmap>, String> {
    let (width, height) = ((w * scale) as u32, (h * scale) as u32);
    if width == 0 || height == 0 {
        return Err("poster: empty".into());
    }
    Ok((0..height).step_by(BAND as usize).filter_map(move |top| {
        let mut map = tiny_skia::Pixmap::new(width, BAND.min(height - top))?;
        let at = tiny_skia::Transform::from_scale(scale, scale).post_translate(0.0, -(top as f32));
        resvg::render(tree, at, &mut map.as_mut());
        Some(map)
    }))
}

type Rgb = [u8; 3];

/// The sheet is opaque, so the colours are as they are stored.
fn rgb(p: tiny_skia::PremultipliedColorU8) -> Rgb {
    [p.red(), p.green(), p.blue()]
}

fn distance(a: Rgb, b: Rgb) -> u32 {
    a.iter()
        .zip(b)
        .map(|(&a, b)| u32::from(a.abs_diff(b)).pow(2))
        .sum()
}

struct Palette {
    colours: Vec<Rgb>,
    known: HashMap<Rgb, u8>,
}

impl Palette {
    /// The colour of the most pixels first; then, again and again, the one
    /// that is worst served by those there are, by its number of pixels.
    fn of(maps: &[tiny_skia::Pixmap]) -> Self {
        let mut count = HashMap::<Rgb, u32>::new();
        for p in maps.iter().flat_map(|m| m.pixels()) {
            *count.entry(rgb(*p)).or_default() += 1;
        }
        // Sorted, so that the same recipe always gives the same file.
        let mut left: Vec<(Rgb, f64, u32)> = count
            .into_iter()
            .map(|(c, n)| (c, f64::from(n).sqrt(), u32::MAX))
            .collect();
        left.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let mut colours = Vec::new();
        let mut next = left.first().map(|x| x.0);
        while let Some(c) = next.filter(|_| colours.len() < 256) {
            colours.push(c);
            let mut worst = 0.0;
            next = None;
            for (other, weight, d) in &mut left {
                *d = distance(c, *other).min(*d);
                let cost = f64::from(*d) * *weight;
                if cost > worst {
                    worst = cost;
                    next = Some(*other);
                }
            }
        }
        Self {
            colours,
            known: HashMap::new(),
        }
    }

    /// The nearest colour of the palette.
    fn index(&mut self, c: Rgb) -> u8 {
        *self.known.entry(c).or_insert_with(|| {
            let nearest = (0u8..=255)
                .zip(&self.colours)
                .min_by_key(|(_, p)| distance(c, **p));
            nearest.map_or(0, |(i, _)| i)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_fit_and_keep_every_word() {
        let ty = Type::load().unwrap();
        for lib in [Library::load().unwrap()] {
            for s in lib.recipes.iter().flat_map(|r| &r.steps) {
                let lines = ty.wrap(&s.brief, 26.0, false, 500.0);
                assert!(!lines.is_empty());
                for l in &lines {
                    assert!(ty.regular.width(l, 26.0) <= 500.0, "{l}");
                }
                let flat = |t: &str| t.replace(' ', "");
                assert_eq!(flat(&lines.concat()), flat(&s.brief));
            }
        }
    }

    /// [`Sheet::fitted`] makes a long name smaller, but it must stay readable.
    #[test]
    fn names_leave_room_for_the_amounts() {
        let ty = Type::load().unwrap();
        let half = (f32::from(*WIDTHS.start()) * 20.0 - 2.0 * EDGE - GAP) / 2.0;
        let lib = Library::load().unwrap();
        let long: Vec<String> = lib
            .recipes
            .iter()
            .flat_map(Recipe::items)
            .filter(|i| {
                let amount = amount_text(qhealth_content::Lang::Vi, i, 1.0);
                let name = ty.regular.width(&i.name, 27.0 * 0.85);
                name + ty.bold.width(&amount, 26.0) > half - 72.0
            })
            .map(|i| {
                let amount = amount_text(qhealth_content::Lang::Vi, i, 1.0);
                format!("{} | {amount}", i.name)
            })
            .collect();
        assert!(long.is_empty(), "too long: {long:?}");
    }

    #[test]
    fn a_point_per_sentence() {
        let s = "Rửa rau. Để ráo 1.5 giờ. Trộn đều.";
        let all: Vec<_> = sentences(s).collect();
        assert_eq!(all, ["Rửa rau.", "Để ráo 1.5 giờ.", "Trộn đều."]);
    }

    #[test]
    fn breaks_where_a_line_may_break() {
        assert_eq!(pieces("Cho 50 g đường"), ["Cho ", "50 g ", "đường"]);
        assert_eq!(pieces("thêm ½ muỗng"), ["thêm ", "½ muỗng"]);
    }

    /// The colours stand for what was drawn: none is off by much.
    #[test]
    fn few_colours_look_like_all_of_them() {
        let lib = &Library::load().unwrap();
        // Drawing is slow: share the recipes among the cores.
        let workers = std::thread::available_parallelism().map_or(2, usize::from);
        std::thread::scope(|scope| {
            for n in 0..workers {
                scope.spawn(move || {
                    for r in lib.recipes.iter().skip(n).step_by(workers) {
                        colours_are_close(lib, r);
                    }
                });
            }
        });
    }

    fn colours_are_close(lib: &Library, r: &Recipe) {
        let (doc, w, h) = layout(lib, r, "qhealth.qhome.cloud").unwrap();
        let fonts = usvg::Resolvers {
            font: &Fonts,
            ..usvg::Resolvers::default()
        };
        let tree = usvg::Tree::from_str(&doc, &usvg::Options::default(), &fonts).unwrap();
        let maps: Vec<_> = bands(&tree, w, h, SMALL).unwrap().collect();
        let mut palette = Palette::of(&maps);
        let (mut sum, mut n, mut worst) = (0u64, 0u64, 0);
        for p in maps.iter().flat_map(|m| m.pixels()) {
            let p = rgb(*p);
            let i = usize::from(palette.index(p));
            let d = distance(p, palette.colours[i]);
            (sum, n, worst) = (sum + u64::from(d), n + 1, worst.max(d));
        }
        let mean = sum as f64 / n as f64;
        assert!(mean < 1.0 && worst < 1200, "{}: {mean} {worst}", r.slug);
    }

    /// A character without a glyph would be an empty box on the picture.
    #[test]
    fn the_fonts_have_every_character() {
        let ty = Type::load().unwrap();
        for lib in [Library::load().unwrap()] {
            for r in &lib.recipes {
                let (doc, ..) = layout(&lib, r, "qhealth.qhome.cloud").unwrap();
                for c in doc.chars().filter(|c| !c.is_control()) {
                    for w in [&ty.regular, &ty.bold] {
                        assert!(w.advance(c).is_some(), "{:?}: {c:?}", lib.lang);
                    }
                }
            }
        }
    }

    #[test]
    fn the_picture_names_the_channel() {
        for lib in [Library::load().unwrap()] {
            for r in &lib.recipes {
                let (doc, w, h) = layout(&lib, r, "qhealth.qhome.cloud").unwrap();
                assert!(doc.contains(&r.video.channel) && doc.contains(&r.video.handle));
                assert!(doc.contains("QHealth") && doc.contains(REPO));
                // One screen of a phone, without cutting anything off.
                assert!((h / w - SHAPE).abs() < 0.01, "{}: {w} x {h}", r.slug);
            }
        }
    }
}
