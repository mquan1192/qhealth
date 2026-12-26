//! The ingredients in a video's description, written by the channel as
//! `1 mc đường / 1 tbsp sugar ( 15g )`: the Vietnamese half, the amounts, and
//! a guess at the food of QHealth's table. An amount that the channel does
//! not give stays empty.

use std::fmt::Write as _;

use qhealth_content::Library;
use qhealth_content::text::{fold, syllables};

/// One line of the list.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Item {
    pub name: String,
    pub g: Option<f64>,
    pub qty: Option<f64>,
    /// As in the recipe files: `{0} muỗng canh`.
    pub unit: String,
    /// What the fields cannot say: a range, millilitres.
    pub note: String,
    /// The line comes after a blank one.
    pub gap: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Part {
    pub title: String,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct List {
    /// What the heading says after `Nguyên liệu`: `8 phần`.
    pub servings: String,
    pub parts: Vec<Part>,
}

impl List {
    pub fn items(&self) -> impl Iterator<Item = &Item> {
        self.parts.iter().flat_map(|p| &p.items)
    }
}

/// Units as written, folded, and as the recipe files write them. `g` and `ml`
/// are handled apart.
const UNITS: [(&str, &str); 35] = [
    ("muong canh", "{0} muỗng canh"),
    ("muong ca phe", "{0} muỗng cà phê"),
    ("thia canh", "{0} muỗng canh"),
    ("thia ca phe", "{0} muỗng cà phê"),
    ("mcf", "{0} muỗng cà phê"),
    ("mcp", "{0} muỗng cà phê"),
    ("mc", "{0} muỗng canh"),
    ("tbsp", "{0} muỗng canh"),
    ("tsp", "{0} muỗng cà phê"),
    ("chen", "{0} chén"),
    ("ly", "{0} ly"),
    ("trai", "{0} trái"),
    ("qua", "{0} quả"),
    ("cu", "{0} củ"),
    ("tep", "{0} tép"),
    ("la", "{0} lá"),
    ("cay", "{0} cây"),
    ("con", "{0} con"),
    ("mieng", "{0} miếng"),
    ("lat", "{0} lát"),
    ("nhanh", "{0} nhánh"),
    ("khuc", "{0} khúc"),
    ("dau", "{0} đầu"),
    ("bo", "{0} bó"),
    ("goi", "{0} gói"),
    ("hop", "{0} hộp"),
    ("lon", "{0} lon"),
    ("tai", "{0} tai"),
    ("bia", "{0} bìa"),
    ("o", "{0} ổ"),
    ("cai", "{0} cái"),
    ("nhum", "{0} nhúm"),
    ("re", "{0} rễ"),
    ("hat", "{0} hạt"),
    ("tac", "{0} tấc"),
];

/// Words that are a unit only with this spelling: `bơ` is not `bó`.
const EXACT: [(&str, &str); 6] = [
    ("bo", "bó"),
    ("la", "lá"),
    ("dau", "đầu"),
    ("o", "ổ"),
    ("cai", "cái"),
    ("re", "rễ"),
];

/// Everyday names the table does not list as other names.
const ALSO: [(&str, &str); 13] = [
    ("đường", "duong-kinh"),
    ("muối", "muoi-an"),
    ("muối biển", "muoi-an"),
    ("dầu", "dau-an"),
    ("dầu nóng", "dau-an"),
    ("thơm", "dua-thom"),
    ("nếp", "gao-nep"),
    ("me", "me"),
    ("me vắt", "me"),
    ("bột nêm", "bot-nem-ga"),
    ("bột nêm gà", "bot-nem-ga"),
    ("hạt nêm", "bot-nem-ga"),
    ("trứng", "trung-ga"),
];

/// The dry rice of the table; `gao-te` there is cooked rice.
const DRY_RICE: &str = "gao-te-kho";

/// Reads the list from a whole description.
pub fn parse(description: &str) -> List {
    let mut list = List::default();
    let mut gap = false;
    for (n, raw) in section(description).into_iter().enumerate() {
        let line = raw.trim();
        if line.is_empty() {
            gap = true;
            continue;
        }
        if n == 0 && is_heading(line) {
            list.servings = servings(line);
            continue;
        }
        let (bullet, text) = unbullet(line);
        let item = item(text);
        let numbered = item.g.is_some() || item.qty.is_some() || !item.note.is_empty();
        // `◽️ Nước súp / Chicken broth`, or `Nước chấm:`.
        if !numbered && (bullet || vietnamese(text).ends_with(':')) {
            list.parts.push(Part {
                title: item.name,
                items: Vec::new(),
            });
        } else if !item.name.is_empty() {
            if list.parts.is_empty() {
                list.parts.push(Part {
                    title: "Nguyên liệu".into(),
                    items: Vec::new(),
                });
            }
            if let Some(p) = list.parts.last_mut() {
                let gap = gap && !p.items.is_empty();
                p.items.push(Item { gap, ..item });
            }
        }
        gap = false;
    }
    list.parts.retain(|p| !p.items.is_empty());
    list
}

/// The lines of the description that hold the ingredients, heading first:
/// from `Nguyên liệu` to the hashtags, links and credits. Without a heading,
/// from the first line that starts with an amount. The channel also links to
/// another video in the middle of a list, so a link ends the list only when
/// no amount comes after it.
fn section(description: &str) -> Vec<String> {
    let lines: Vec<&str> = description.lines().collect();
    let start = lines.iter().position(|l| is_heading(l)).or_else(|| {
        lines
            .iter()
            .position(|l| item(unbullet(l.trim()).1).measured())
    });
    let Some(start) = start else {
        return Vec::new();
    };
    let rest = &lines[start + 1..];
    let hard = rest
        .iter()
        .position(|l| is_end(l) && !has_link(l))
        .unwrap_or(rest.len());
    let len = (0..hard)
        .find(|&i| {
            has_link(rest[i])
                && !rest[i..hard]
                    .iter()
                    .any(|l| !has_link(l) && item(unbullet(l.trim()).1).measured())
        })
        .unwrap_or(hard);
    let mut out: Vec<String> = std::iter::once(&lines[start])
        .chain(&rest[..len])
        .filter_map(|l| without_link(l))
        .collect();
    while out.last().is_some_and(|l| l.trim().is_empty()) {
        out.pop();
    }
    out
}

fn has_link(line: &str) -> bool {
    line.contains("http")
}

/// The line without its link: `Chả mỡ / Pork bologna ( https://… )` is still
/// an ingredient, `Cách làm / Recipe: https://…` is nothing.
fn without_link(line: &str) -> Option<String> {
    let Some(at) = line.find("http") else {
        return Some(line.to_owned());
    };
    let text = line[..at].trim_end_matches(|c: char| c.is_whitespace() || ":([-".contains(c));
    let f = fold(unbullet(text.trim()).1);
    let only_link = f.is_empty()
        || [
            "cach ",
            "cong thuc",
            "video",
            "link",
            "recipe",
            "how to",
            "xem ",
        ]
        .iter()
        .any(|w| f.starts_with(w));
    (!only_link).then(|| text.to_owned())
}

impl Item {
    fn measured(&self) -> bool {
        self.g.is_some() || self.qty.is_some()
    }
}

/// `🌿 Nguyên liệu / Ingredients:`, not a sentence that has these words.
fn is_heading(line: &str) -> bool {
    let f = fold(unbullet(line.trim()).1);
    (f.starts_with("nguyen lieu") || f.starts_with("ingredient") || f.starts_with("thanh phan"))
        && f.chars().count() < 90
}

fn is_end(line: &str) -> bool {
    let l = fold(line.trim());
    let first = l.trim_start_matches(|c: char| !c.is_alphanumeric() && c != '#' && c != '_');
    first.starts_with(['#'])
        || l.starts_with("___")
        || l.starts_with('©')
        || l.contains("http")
        || [
            "music",
            "facebook",
            "fan page",
            "link ",
            "danh muc",
            "copyright",
            "ban quyen",
            "cam on",
            "ung ho",
            "cach lam",
            "instruction",
            "huong dan",
        ]
        .iter()
        .any(|w| first.starts_with(w))
}

/// Takes the marks before the words; true when there was one.
fn unbullet(line: &str) -> (bool, &str) {
    let text = line.trim_start_matches(|c: char| !c.is_alphanumeric() && c != '(' && c != '½');
    (text.len() < line.len(), text)
}

fn servings(heading: &str) -> String {
    let after = heading
        .split_once(':')
        .map(|x| x.1)
        .or_else(|| heading.split_once('(').map(|x| x.1))
        .unwrap_or("");
    vietnamese(after)
        .trim_matches(|c: char| !c.is_alphanumeric())
        .to_owned()
}

/// The half before ` / `. `1/2` has no spaces around its bar.
fn vietnamese(line: &str) -> &str {
    line.split(" / ").next().unwrap_or(line).trim()
}

/// Splits `a ( b )` at the last bracket, when it closes the line.
fn bracket(line: &str) -> (&str, &str) {
    let line = line.trim();
    if let Some(open) = line.strip_suffix(')').and_then(|l| l.rfind('(')) {
        (line[..open].trim(), line[open + 1..line.len() - 1].trim())
    } else {
        (line, "")
    }
}

/// An amount at the start of a text.
#[derive(Debug, PartialEq)]
struct Amount<'a> {
    low: f64,
    high: Option<f64>,
    unit: Unit,
    rest: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Unit {
    Gram,
    Ml,
    Count(&'static str),
    None,
}

fn item(line: &str) -> Item {
    let (body, inside) = bracket(line);
    let own = vietnamese(body);
    // Without an English half the bracket may belong to the name.
    let mut it = Item::default();
    let mut rest = own;
    if let Some(a) = amount(own) {
        rest = a.rest;
        it.set(&a);
    }
    match amount(inside).filter(|a| a.unit != Unit::None) {
        Some(a) => it.set(&a),
        None if !inside.is_empty() && !line.contains(" / ") => {
            it.add_note(&format!("({inside})"));
        }
        None => {}
    }
    // `1 con gà già 1,3kg`
    if it.g.is_none()
        && let Some((name, last)) = rest.rsplit_once(' ')
        && let Some(a) = amount(last)
        && matches!(a.unit, Unit::Gram)
        && a.rest.is_empty()
    {
        it.set(&a);
        rest = name;
    }
    it.name = capital(rest.trim_matches(|c: char| c == ':' || c == ',' || c.is_whitespace()));
    it
}

impl Item {
    fn set(&mut self, a: &Amount<'_>) {
        let range = a.high.map(|h| format!("{} đến {}", num(a.low), num(h)));
        match a.unit {
            Unit::Gram if self.g.is_none() => {
                self.g = Some(a.low);
                if let Some(r) = range {
                    self.add_note(&format!("kênh ghi {r} g"));
                }
            }
            // Beside grams, millilitres would show on the page as the amount.
            Unit::Ml if self.qty.is_none() && self.g.is_none() => {
                self.qty = Some(a.low);
                self.unit = "{0} ml".into();
                if let Some(r) = range {
                    self.add_note(&format!("kênh ghi {r} ml"));
                }
            }
            Unit::Ml => self.add_note(&format!("{} ml", range.unwrap_or_else(|| num(a.low)))),
            Unit::Count(_) | Unit::None if self.qty.is_none() => {
                self.qty = Some(a.low);
                self.unit = match a.unit {
                    Unit::Count(u) => u.into(),
                    _ => "{0}".into(),
                };
                if let Some(r) = range {
                    self.add_note(&format!("kênh ghi {r}"));
                }
            }
            _ => {}
        }
    }

    fn add_note(&mut self, s: &str) {
        if !self.note.is_empty() {
            self.note.push_str("; ");
        }
        self.note.push_str(s);
    }
}

fn amount(s: &str) -> Option<Amount<'_>> {
    let (low, rest) = number(s.trim_start())?;
    let (unit, after) = unit(rest);
    let tail = after.trim_start();
    // `45g - 60g đường`, `1 - 1,5 mcf muối`, `800g -1kg`
    if let Some(t) = tail.strip_prefix(['-', '–', '~'])
        && let Some((high, r)) = number(t.trim_start())
    {
        let written = r;
        let (unit2, r) = self::unit(written);
        // The unit is often written once, after the second number.
        let (low_by, high_by) = match (unit, unit2) {
            (Unit::None, _) => (scale(unit2, written), scale(unit2, written)),
            (_, Unit::None) => (scale(unit, rest), scale(unit, rest)),
            _ => (scale(unit, rest), scale(unit2, written)),
        };
        return Some(Amount {
            low: low * low_by,
            high: Some(high * high_by),
            unit: if unit2 == Unit::None { unit } else { unit2 },
            rest: r.trim(),
        });
    }
    Some(Amount {
        low: low * scale(unit, rest),
        high: None,
        unit,
        rest: tail.trim(),
    })
}

/// 1000 for `kg` and `lít`, with the unit as written at the start of `rest`.
fn scale(unit: Unit, rest: &str) -> f64 {
    let r = fold(rest.trim_start());
    let big = match unit {
        Unit::Gram => r.starts_with("kg") || r.starts_with("ky") || r.starts_with("ki"),
        Unit::Ml => r.starts_with('l'),
        _ => false,
    };
    if big { 1000.0 } else { 1.0 }
}

fn unit(s: &str) -> (Unit, &str) {
    let t = s.trim_start();
    let word_end = |t: &str| t.find(|c: char| !c.is_alphabetic()).unwrap_or(t.len());
    let first = &t[..word_end(t)];
    match fold(first).as_str() {
        "g" | "gr" | "gram" | "kg" | "ky" | "ki" => return (Unit::Gram, &t[first.len()..]),
        "ml" | "l" | "lit" | "liter" | "litre" => return (Unit::Ml, &t[first.len()..]),
        _ => {}
    }
    let mut end = 0;
    let mut best = (Unit::None, t);
    for _ in 0..3 {
        let from = end + t[end..].len() - t[end..].trim_start().len();
        let len = word_end(&t[from..]);
        if len == 0 {
            break;
        }
        end = from + len;
        let words = &t[..end];
        let f = fold(words);
        let spelled = EXACT
            .iter()
            .find(|(w, _)| *w == f)
            .is_none_or(|(_, exact)| syllables(exact) == syllables(words));
        if let Some((_, u)) = UNITS.iter().find(|(w, _)| *w == f).filter(|_| spelled) {
            best = (Unit::Count(u), &t[end..]);
        }
    }
    best
}

/// `2`, `1,5`, `1/2`, `½`, `1 + 2/3`, `1 1/2`.
fn number(s: &str) -> Option<(f64, &str)> {
    let (first, rest) = simple(s)?;
    let t = rest.trim_start();
    let plus = t.strip_prefix('+').map(str::trim_start);
    if let Some((more, r)) = plus.or(Some(t)).and_then(simple)
        && (plus.is_some() || (more < 1.0 && first.fract() == 0.0))
    {
        return Some((first + more, r));
    }
    Some((first, rest))
}

fn simple(s: &str) -> Option<(f64, &str)> {
    for (c, v) in [('½', 0.5), ('¼', 0.25), ('¾', 0.75), ('⅓', 1.0 / 3.0)] {
        if let Some(r) = s.strip_prefix(c) {
            return Some((v, r));
        }
    }
    let digits = |s: &str| s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    let n = digits(s);
    if n == 0 || n > 6 {
        return None;
    }
    let (whole, rest) = s.split_at(n);
    if let Some(r) = rest.strip_prefix([',', '.']) {
        let m = digits(r);
        if m > 0 && m < 7 {
            let v = format!("{whole}.{}", &r[..m]).parse().ok()?;
            return Some((v, &r[m..]));
        }
    }
    let whole: f64 = whole.parse().ok()?;
    if let Some(r) = rest.strip_prefix('/') {
        let m = digits(r);
        if let Ok(d) = r[..m].parse::<f64>()
            && d > 0.0
        {
            return Some((whole / d, &r[m..]));
        }
    }
    Some((whole, rest))
}

/// Up to two decimals, with a comma.
fn num(v: f64) -> String {
    format!("{}", (v * 100.0).round() / 100.0).replace('.', ",")
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

/// The food of the table that an ingredient most likely is. Names of one
/// syllable (`mè`, `gà`, `hành`) count only when they are the whole name.
pub fn food<'a>(lib: &'a Library, name: &str) -> Option<&'a str> {
    let words: Vec<String> = syllables(name).into_iter().map(|s| s.exact).collect();
    let exact = |s: &str| -> Vec<String> { syllables(s).into_iter().map(|s| s.exact).collect() };
    let known = |slug: &str| lib.food(slug).map(|f| f.slug.as_str());
    if let Some((_, slug)) = ALSO.iter().find(|(n, _)| exact(n) == words) {
        return known(slug);
    }
    // `Củ hành tây`, `Lá quế`: the first word only counts things.
    let starts = [0, usize::from(words.len() > 2)];
    let mut best: Option<(usize, &str)> = None;
    for f in &lib.foods {
        let own = f.name.split(['(', ',']).next().unwrap_or("");
        for n in std::iter::once(own).chain(f.aliases.iter().map(String::as_str)) {
            let n = exact(n);
            let hit = if n.len() < 2 {
                n == words
            } else {
                starts.iter().any(|&s| words[s..].starts_with(&n))
            };
            if hit && !n.is_empty() && best.is_none_or(|(len, _)| n.len() > len) {
                best = Some((n.len(), &f.slug));
            }
        }
    }
    match best {
        Some((_, "gao-te")) if words[0] != exact("cơm")[0] => known(DRY_RICE),
        None if words.first() == exact("gạo").first() => known(DRY_RICE),
        b => b.map(|x| x.1),
    }
}

/// The Vietnamese half of the list, for reading.
pub fn render_text(description: &str) -> String {
    let mut out = String::new();
    for l in section(description) {
        let (body, inside) = bracket(&l);
        out.push_str(vietnamese(body));
        if !inside.is_empty() {
            let _ = write!(out, " ({})", vietnamese(inside));
        }
        out.push('\n');
    }
    out
}

/// The `[[recipe.parts]]` of a recipe file, with what is left to decide.
pub fn render_toml(lib: &Library, list: &List) -> String {
    let mut out = String::from(
        "# Máy tách từ mô tả. `food` là đoán theo tên, cần soát (gạo sống khác cơm).\n",
    );
    if list.servings.is_empty() {
        out.push_str("# Kênh không ghi số phần.\n");
    } else {
        let _ = writeln!(out, "# Kênh ghi: {}.", list.servings);
    }
    let mut kcal = 0.0;
    let mut salt = 0.0;
    let mut left = Vec::new();
    let mut salty_left = false;
    let mut body = String::new();
    for p in &list.parts {
        let _ = writeln!(
            body,
            "\n[[recipe.parts]]\ntitle = {}\nitems = [",
            quote(&p.title)
        );
        for i in &p.items {
            if i.gap {
                body.push('\n');
            }
            let food = food(lib, &i.name);
            let _ = write!(body, "  {{ name = {}", quote(&i.name));
            if let Some(f) = food {
                let _ = write!(body, ", food = {}", quote(f));
            }
            for (key, v) in [("g", i.g), ("qty", i.qty)] {
                if let Some(v) = v {
                    let _ = write!(body, ", {key} = {:?}", (v * 100.0).round() / 100.0);
                }
            }
            if !i.unit.is_empty() {
                let _ = write!(body, ", unit = {}", quote(&i.unit));
            }
            body.push_str(" },");
            let mut notes = Vec::new();
            if !i.note.is_empty() {
                notes.push(i.note.replace(['\n', '\r'], " "));
            }
            if !i.measured() {
                notes.push("kênh không ghi lượng".into());
            }
            if !notes.is_empty() {
                let _ = write!(body, " # {}", notes.join("; "));
            }
            body.push('\n');
            match (food, i.g) {
                (Some(f), Some(g)) => {
                    kcal += lib.amount(f, g, "nang-luong");
                    salt += lib.amount(f, g, "natri") * qhealth_content::SALT_PER_SODIUM / 1000.0;
                }
                _ => {
                    left.push(i.name.as_str());
                    salty_left |= salty(lib, &i.name, food);
                }
            }
        }
        body.push_str("]\n");
    }
    let salt = if salty_left {
        "muối: chưa đủ dữ liệu".into()
    } else {
        format!("{} g muối", num((salt * 10.0).round() / 10.0))
    };
    let _ = writeln!(
        out,
        "# Tạm tính cả món, chỉ các mục có cả food và g: {kcal:.0} kcal, {salt}."
    );
    if !left.is_empty() {
        let _ = writeln!(out, "# Chưa tính: {}.", left.join(", "));
    }
    out + &body
}

/// Whether leaving an ingredient out makes the salt meaningless: a food with
/// over 1 g of sodium in 100 g, or a seasoning that the table does not have.
fn salty(lib: &Library, name: &str, food: Option<&str>) -> bool {
    let name = fold(name);
    food.is_some_and(|f| lib.amount(f, 100.0, "natri") > 1000.0)
        || ["muoi", "mam", "nem", "nuoc tuong", "xi dau", "dau hao"]
            .iter()
            .any(|w| name.contains(w))
}

/// A TOML basic string; JSON's escapes are valid TOML.
fn quote(s: &str) -> String {
    serde_json::Value::from(s).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const BEEF: &str = include_str!("../tests/mo-ta-mau.txt");

    fn one(line: &str) -> (String, Option<f64>, Option<f64>, String) {
        let i = item(line);
        (i.name, i.g, i.qty, i.unit)
    }

    #[test]
    fn a_link_inside_the_list_does_not_end_it() {
        let t = "Nguyên liệu / Ingredients:\n\n◽️ Bột / Batter\n170g bột gạo / 170g rice flour\n\nLink video: https://youtu.be/a\n\n◽️ Ăn kèm / Side\nChả mỡ / Pork bologna ( https://youtu.be/b )\n200g dưa leo / 200g cucumber\n\nCách làm / Recipe: https://youtu.be/c\nCảm ơn cả nhà\n5g muối / 5g salt\n";
        let list = parse(t);
        let parts: Vec<(&str, Vec<&str>)> = list
            .parts
            .iter()
            .map(|p| {
                (
                    p.title.as_str(),
                    p.items.iter().map(|i| i.name.as_str()).collect(),
                )
            })
            .collect();
        assert_eq!(
            parts,
            [
                ("Bột", vec!["Bột gạo"]),
                ("Ăn kèm", vec!["Chả mỡ", "Dưa leo"])
            ]
        );
        assert!(!render_text(t).contains("http"));
    }

    #[test]
    fn a_link_first_does_not_empty_the_list() {
        let list = parse(
            "Nguyên liệu:\n◽️ Bánh Mì / Banh Mi recipe: https://youtu.be/a\n◽️ Đồ chua\n100g cà rốt / 100g carrot\n#mon\n",
        );
        assert_eq!(list.items().count(), 1);
    }

    #[test]
    fn lines_of_the_channel() {
        let spoon = || "{0} muỗng canh".to_owned();
        assert_eq!(
            one("1 mc đường / 1 tbsp sugar ( 15g )"),
            ("Đường".into(), Some(15.0), Some(1.0), spoon())
        );
        assert_eq!(
            one("40g ớt bột Hàn Quốc / 40g Korean red pepper powder ( 5 tbsp )"),
            ("Ớt bột Hàn Quốc".into(), Some(40.0), Some(5.0), spoon())
        );
        assert_eq!(
            one("18g dầu ăn / 18g vegetable oil ( 1 + 1/2 tbsp )"),
            ("Dầu ăn".into(), Some(18.0), Some(1.5), spoon())
        );
        assert_eq!(
            one("1 cây cải thảo / 1 napa cabbage ( 800g -1kg )"),
            ("Cải thảo".into(), Some(800.0), Some(1.0), "{0} cây".into())
        );
        assert_eq!(
            one("1,5 lít nước / 1,5 liter water"),
            ("Nước".into(), None, Some(1500.0), "{0} ml".into())
        );
        assert_eq!(
            one("1 con gà già 1,3kg / 1 hen 1,3kg"),
            ("Gà già".into(), Some(1300.0), Some(1.0), "{0} con".into())
        );
        assert_eq!(
            one("6 - 8 trứng gà / 6 - 8 eggs"),
            ("Trứng gà".into(), None, Some(6.0), "{0}".into())
        );
        assert_eq!(
            one("30g bơ / 30g butter ( 2 tbsp )"),
            ("Bơ".into(), Some(30.0), Some(2.0), spoon())
        );
        assert_eq!(
            one("3 đầu hành trắng / 3 white parts of spring onion"),
            ("Hành trắng".into(), None, Some(3.0), "{0} đầu".into())
        );
        assert_eq!(
            one("Hành phi / Fried shallots "),
            ("Hành phi".into(), None, None, String::new())
        );
    }

    #[test]
    fn a_range_keeps_both_ends() {
        let i = item("45g - 60g đường / 45g - 60g sugar ( 3 - 4 tbsp )");
        assert_eq!((i.g, i.qty), (Some(45.0), Some(3.0)));
        assert_eq!(i.note, "kênh ghi 45 đến 60 g; kênh ghi 3 đến 4");
        let i = item("1 - 1,5 lít nước súp / 1 - 1,5 liter chicken broth");
        assert_eq!(
            (i.qty, i.note.as_str()),
            (Some(1000.0), "kênh ghi 1000 đến 1500 ml")
        );
        assert_eq!(item("2 mc dầu / 2 tbsp cooking oil ( 30ml )").note, "30 ml");
        let i = item("160g gạo dẻo / 160g jasmine rice ( 160ml )");
        assert_eq!((i.g, i.qty, i.unit.as_str()), (Some(160.0), None, ""));
    }

    #[test]
    fn the_list_stops_before_the_credits() {
        let list = parse(BEEF);
        assert_eq!(list.servings, "8 phần");
        assert_eq!(list.parts.len(), 2);
        assert_eq!(list.parts[1].title, "Ăn kèm");
        let names: Vec<_> = list.items().map(|i| i.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Nước",
                "Đường",
                "Thịt bò phi lê",
                "Đậu phộng rang",
                "Hành phi",
                "Bánh phồng tôm"
            ]
        );
        assert!(list.parts[0].items[2].gap);
        assert!(render_text(BEEF).contains("1 mc đường (15g)\n"));
        assert!(!render_text(BEEF).contains("Music"));
        assert_eq!(parse("Chỉ có lời chào.\n#abc"), List::default());
    }

    #[test]
    fn foods_are_guessed_with_care() {
        let lib = Library::load().unwrap();
        let f = |n| food(&lib, n);
        assert_eq!(f("Thịt bò phi lê"), Some("thit-bo"));
        assert_eq!(f("Củ hành tây"), Some("hanh-tay"));
        assert_eq!(f("Đường"), Some("duong-kinh"));
        assert_eq!(f("Đậu phộng rang"), Some("lac"));
        assert_eq!(f("Nước mắm"), Some("nuoc-mam"));
        assert_eq!(f("Bơ"), Some("bo"));
        for none in ["Nước", "Hành phi", "Tỏi phi", "Dầu tỏi", ""] {
            assert_eq!(f(none), None, "{none}");
        }
        // "Hành" alone is another name of the onion.
        assert_eq!(f("Hành lá"), Some("hanh-la"));
        // Never the cooked rice for raw rice.
        assert_ne!(f("Gạo dẻo"), Some("gao-te"));
        assert_ne!(f("Gạo trắng"), Some("gao-te"));
        assert_eq!(f("Cơm trắng"), Some("gao-te"));
    }

    #[test]
    fn the_toml_fits_a_recipe_file() {
        #[derive(serde::Deserialize)]
        struct Doc {
            recipe: R,
        }
        #[derive(serde::Deserialize)]
        struct R {
            parts: Vec<qhealth_content::RecipePart>,
        }
        let lib = Library::load().unwrap();
        let text = render_toml(&lib, &parse(BEEF));
        // Under `[recipe]` a part is `recipe.parts`, as in the recipe files.
        let doc: Doc = toml::from_str(&text).unwrap();
        assert_eq!(doc.recipe.parts.len(), 2);
        assert_eq!(doc.recipe.parts[0].items[2].g, Some(500.0));
        assert!(text.contains("# kênh không ghi lượng"));
        assert!(text.contains("# Chưa tính: Nước, "));
        assert!(text.contains(" g muối.\n"));
        let text = render_toml(&lib, &parse("Nguyên liệu:\n1 mcf muối / 1 tsp salt"));
        assert!(text.contains("muối: chưa đủ dữ liệu"));
    }
}
