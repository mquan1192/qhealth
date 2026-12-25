//! The downloadable picture of a recipe: the whole recipe, from the
//! ingredients to the plate, on one long PNG. The layout is written as SVG
//! here and turned into pixels by resvg, with the fonts of `fonts/`.
//!
//! SVG does not wrap text, so [`Type::wrap`] measures it with the same fonts.

use std::fmt::Write as _;

use qhealth_content::{Library, Recipe};
use resvg::usvg::{Font, FontData, FontKey, FontResolver};
use resvg::{tiny_skia, usvg};
use skrifa::instance::{LocationRef, Size};
use skrifa::{FontRef, MetadataProvider};

use crate::recipes::{Facts, amount_text, art, clock};

const REGULAR: &[u8] = include_bytes!("../fonts/BeVietnamPro-Regular.ttf");
const BOLD: &[u8] = include_bytes!("../fonts/BeVietnamPro-Bold.ttf");

/// Width of the drawing in its own units, and pixels per unit.
const W: f32 = 1080.0;
const SCALE: f32 = 1.25;
const EDGE: f32 = 56.0;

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

/// The whole picture as SVG, with its height.
fn svg(lib: &Library, r: &Recipe, host: &str) -> Result<(String, f32), String> {
    let lang = lib.lang;
    let facts = Facts::of(lib, r);
    let mut s = Sheet {
        ty: Type::load()?,
        svg: String::new(),
    };
    let body = W - 2.0 * EDGE;

    // Title, with the finished dish.
    let title = style(62.0, true, "#ffffff");
    let lead = style(28.0, false, "#dcefe8");
    let left = 560.0;
    let head = 60.0
        + s.height(left, &r.name, title, 1.2)
        + 18.0
        + s.height(left, &r.summary, lead, 1.5)
        + 26.0
        + 76.0
        + 48.0;
    let head = head.max(390.0);
    s.rect(0.0, 0.0, W, head, 0.0, GREEN);
    let mut y = s.block(EDGE, 60.0, left, &r.name, title, 1.2) + 18.0;
    y = s.block(EDGE, y, left, &r.summary, lead, 1.5) + 26.0;
    let credit = lib.f("Theo kênh YouTube {0}", &[&r.video.channel]);
    s.line(EDGE, y + 28.0, &credit, style(28.0, true, "#ffffff"));
    let address = format!("youtube.com/{}", r.video.handle);
    s.line(EDGE, y + 66.0, &address, style(26.0, false, "#dcefe8"));
    if let Some(last) = r.steps.last() {
        s.art(W - EDGE - 372.0, (head - 248.0) / 2.0, 372.0, &last.art);
    }

    // One portion in numbers.
    let mut y = head + 36.0;
    let cells = [
        (
            lib.f("{0} phần", &[&r.servings.to_string()]),
            "Cả công thức",
        ),
        (format!("≈{} kcal", facts.kcal), "Mỗi phần"),
        (format!("{} g", facts.protein), "Đạm mỗi phần"),
        (format!("{} g", facts.salt), "Muối mỗi phần"),
    ];
    let cell = (body - 3.0 * 18.0) / 4.0;
    for (i, (value, label)) in cells.iter().enumerate() {
        let x = EDGE + i as f32 * (cell + 18.0);
        s.rect(x, y, cell, 116.0, 18.0, "#ffffff");
        let mid = x + cell / 2.0;
        s.centre(mid, y + 54.0, value, style(36.0, true, INK));
        s.centre(mid, y + 92.0, lib.t(label), style(23.0, false, MUTED));
    }
    y += 116.0 + 48.0;

    // Ingredients, two parts per row.
    s.line(EDGE, y + 30.0, lib.t("Nguyên liệu"), style(40.0, true, INK));
    y += 58.0;
    // The second column is wider: the longest names and amounts are there.
    let cols = [440.0, body - 24.0 - 440.0];
    let name = style(26.0, false, INK);
    for pair in r.parts.chunks(2) {
        let rows = pair.iter().map(|p| p.items.len()).max().unwrap_or(0);
        let h = 78.0 + rows as f32 * 44.0 + 12.0;
        for (i, part) in pair.iter().enumerate() {
            let col = cols[i];
            let x = EDGE + i as f32 * (cols[0] + 24.0);
            s.rect(x, y, col, h, 18.0, "#ffffff");
            s.line(x + 26.0, y + 50.0, &part.title, style(28.0, true, FOOD));
            for (k, item) in part.items.iter().enumerate() {
                let base = y + 78.0 + k as f32 * 44.0 + 30.0;
                s.line(x + 26.0, base, &item.name, name);
                let amount = amount_text(lang, item, 1.0);
                s.right(x + col - 26.0, base, &amount, style(23.0, true, INK));
            }
        }
        y += h + 24.0;
    }

    if !r.warning.is_empty() {
        let st = style(25.0, false, "#6f3a00");
        let h = s.height(body - 60.0, &r.warning, st, 1.5) + 48.0 + 40.0;
        s.rect(EDGE, y, body, h, 18.0, "#fff3df");
        s.rect(EDGE, y, 8.0, h, 4.0, "#f1c27d");
        let title = style(28.0, true, "#6f3a00");
        s.line(EDGE + 32.0, y + 50.0, lib.t("Lưu ý an toàn"), title);
        s.block(EDGE + 32.0, y + 64.0, body - 60.0, &r.warning, st, 1.5);
        y += h + 24.0;
    }

    // The steps, drawing on the left.
    y += 24.0;
    s.line(EDGE, y + 30.0, lib.t("Cách làm"), style(40.0, true, INK));
    y += 62.0;
    let pic = 330.0;
    let text_x = EDGE + 24.0 + pic + 30.0;
    let text_w = W - EDGE - 28.0 - text_x;
    let head_st = style(31.0, true, INK);
    let brief = style(26.0, false, INK);
    for (i, step) in r.steps.iter().enumerate() {
        let title_h = s.height(text_w - 62.0, &step.title, head_st, 1.3).max(48.0);
        let h = title_h + 12.0 + s.height(text_w, &step.brief, brief, 1.5);
        let art_h = pic * 160.0 / 240.0;
        let card = h.max(art_h) + 48.0;
        s.rect(EDGE, y, body, card, 20.0, "#ffffff");
        s.art(EDGE + 24.0, y + (card - art_h) / 2.0, pic, &step.art);
        let top = y + (card - h) / 2.0;
        let _ = write!(
            s.svg,
            r#"<circle cx="{}" cy="{}" r="24" fill="{GREEN}"/>"#,
            text_x + 24.0,
            top + 24.0
        );
        let number = style(28.0, true, "#ffffff");
        s.centre(text_x + 24.0, top + 34.0, &(i + 1).to_string(), number);
        let one = (48.0 - 31.0 * 1.3) / 2.0;
        s.block(
            text_x + 62.0,
            top + one,
            text_w - 62.0,
            &step.title,
            head_st,
            1.3,
        );
        s.block(
            text_x,
            top + title_h + 12.0,
            text_w,
            &step.brief,
            brief,
            1.5,
        );
        y += card + 20.0;
    }

    // Where it comes from.
    y += 24.0;
    let small = style(23.0, false, "#dcefe8");
    let note = lib.t(
        "Dấu ≈ là QHealth ước lượng. Calo, đạm và muối do QHealth tính từ nguyên liệu, như khi ăn hết nước trộn. Hình vẽ của QHealth.",
    );
    let foot = 40.0 + 44.0 + 40.0 + 40.0 + 14.0 + s.height(body, note, small, 1.5) + 50.0 + 24.0;
    s.rect(0.0, y, W, foot, 0.0, GREEN);
    y += 40.0;
    s.line(EDGE, y + 32.0, &credit, style(32.0, true, "#ffffff"));
    y += 44.0;
    let white = style(26.0, false, "#ffffff");
    s.line(EDGE, y + 30.0, &lib.f("Kênh: {0}", &[&address]), white);
    y += 40.0;
    let clip = format!("youtu.be/{}", r.video.id);
    let last = r.steps.last().map_or(0, |s| s.end);
    let watch = lib.f("Xem video {0} phút: {1}", &[&clock(last), &clip]);
    s.line(EDGE, y + 30.0, &watch, white);
    y += 54.0;
    y = s.block(EDGE, y, body, note, small, 1.5);
    let page = format!("{host}{}/nau-an/{}", lang.base(), r.slug);
    s.line(EDGE, y + 32.0, &page, style(23.0, true, "#ffffff"));
    y += 50.0 + 24.0;

    let doc = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{y}" viewBox="0 0 {W} {y}" font-family="Be Vietnam Pro"><rect width="{W}" height="{y}" fill="{PAPER}"/>{}</svg>"#,
        s.svg
    );
    Ok((doc, y))
}

/// Renders the picture. Takes about 70 MB for a moment:
/// call it from a blocking thread, one at a time.
pub fn png(lib: &Library, r: &Recipe, host: &str) -> Result<Vec<u8>, String> {
    let (doc, height) = svg(lib, r, host)?;
    let fonts = usvg::Resolvers {
        font: &Fonts,
        ..usvg::Resolvers::default()
    };
    let tree = usvg::Tree::from_str(&doc, &usvg::Options::default(), &fonts)
        .map_err(|e| format!("poster: {e}"))?;
    let mut map = tiny_skia::Pixmap::new((W * SCALE) as u32, (height * SCALE).ceil() as u32)
        .ok_or("poster: too large")?;
    let zoom = tiny_skia::Transform::from_scale(SCALE, SCALE);
    resvg::render(&tree, zoom, &mut map.as_mut());
    map.encode_png().map_err(|e| format!("poster: {e}"))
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
                assert!(lines.len() > 1);
                for l in &lines {
                    assert!(ty.regular.width(l, 26.0) <= 500.0, "{l}");
                }
                let flat = |t: &str| t.replace(' ', "");
                assert_eq!(flat(&lines.concat()), flat(&s.brief));
            }
        }
    }

    #[test]
    fn breaks_where_a_line_may_break() {
        assert_eq!(pieces("Cho 50 g đường"), ["Cho ", "50 g ", "đường"]);
        assert_eq!(pieces("thêm ½ muỗng"), ["thêm ", "½ muỗng"]);
    }

    /// A character without a glyph would be an empty box on the picture.
    #[test]
    fn the_fonts_have_every_character() {
        let ty = Type::load().unwrap();
        for lib in [Library::load().unwrap()] {
            for r in &lib.recipes {
                let (doc, _) = svg(&lib, r, "qhealth.qhome.cloud").unwrap();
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
                let (doc, height) = svg(&lib, r, "qhealth.qhome.cloud").unwrap();
                assert!(doc.contains(&r.video.channel) && doc.contains(&r.video.handle));
                assert!(height < 8000.0, "{height}");
            }
        }
    }
}
