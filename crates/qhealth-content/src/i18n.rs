//! English and Japanese. Vietnamese is the original: `content/i18n/` holds a
//! catalogue from the exact Vietnamese text to its two translations, and
//! [`Library::localized`] makes a whole library in the other language from it.
//! A text without a translation, or a translation whose Vietnamese text is
//! gone, is an error, so a page never mixes languages and never goes stale.
//! All of this holds only for the languages in [`Lang::SHOWN`].

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};

use serde::Deserialize;

use crate::{Library, text};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lang {
    #[default]
    Vi,
    En,
    Ja,
}

impl Lang {
    pub const ALL: [Self; 3] = [Self::Vi, Self::En, Self::Ja];

    /// The languages visitors get, Vietnamese first. English and Japanese are
    /// hidden for now (owner, 2026-12-25): their addresses lead to the
    /// Vietnamese page and new texts need no translation. To bring them back,
    /// put `Self::ALL` here, remove the `#[ignore = "hidden language"]` marks
    /// and translate what `qhealth check` lists.
    pub const SHOWN: &[Self] = &[Self::Vi];

    /// The `lang` attribute.
    pub fn code(self) -> &'static str {
        match self {
            Self::Vi => "vi",
            Self::En => "en",
            Self::Ja => "ja",
        }
    }

    /// What comes before every path of this language.
    pub fn base(self) -> &'static str {
        match self {
            Self::Vi => "",
            Self::En => "/en",
            Self::Ja => "/ja",
        }
    }

    /// Its own name, for the language switch.
    pub fn name(self) -> &'static str {
        match self {
            Self::Vi => "Tiếng Việt",
            Self::En => "English",
            Self::Ja => "日本語",
        }
    }

    /// The language of a request path, `/en/thuoc`.
    pub fn of_path(path: &str) -> Self {
        [Self::En, Self::Ja]
            .into_iter()
            .find(|l| {
                path.strip_prefix(l.base())
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
            })
            .unwrap_or_default()
    }

    /// A number with at most two decimals and no trailing zeros:
    /// `2.200` and `0,5` in Vietnamese, `2,200` and `0.5` in the others.
    pub fn num(self, v: f64) -> String {
        let rounded = (v * 100.0).round() / 100.0;
        let int = rounded.trunc() as i64;
        let frac = ((rounded.fract().abs()) * 100.0).round() as i64;
        let (group, point) = match self {
            Self::Vi => ('.', ','),
            _ => (',', '.'),
        };
        let digits = int.abs().to_string();
        let mut out = String::new();
        if rounded < 0.0 {
            out.push('-');
        }
        for (i, c) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i).is_multiple_of(3) {
                out.push(group);
            }
            out.push(c);
        }
        match frac {
            0 => {}
            f if f % 10 == 0 => out.push_str(&format!("{point}{}", f / 10)),
            f => out.push_str(&format!("{point}{f:02}")),
        }
        out
    }

    /// An amount written with digits and units only (`+7–10 / +35–40 g`)
    /// needs no translation, just the other number format.
    fn amount(self, s: &str) -> Option<String> {
        let plain = s
            .split(|c: char| !c.is_alphabetic())
            .all(|w| matches!(w, "" | "mg" | "µg" | "g" | "kcal" | "ml"));
        if !plain || !s.contains(|c: char| c.is_ascii_digit()) {
            return None;
        }
        Some(
            s.chars()
                .map(|c| match c {
                    '.' => ',',
                    ',' => '.',
                    '–' if self == Self::Ja => '～',
                    c => c,
                })
                .collect(),
        )
    }
}

/// True when the text has a letter that only Vietnamese uses.
pub fn is_vietnamese(s: &str) -> bool {
    s.chars().any(|c| {
        matches!(c, 'đ' | 'Đ' | 'ă' | 'Ă' | 'ơ' | 'Ơ' | 'ư' | 'Ư' | 'ĩ' | 'ũ')
            || ('\u{1ea0}'..='\u{1ef9}').contains(&c)
            || "àáãâèéêìíòóõôùúý".contains(c.to_lowercase().next().unwrap_or(c))
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TextFile {
    #[serde(default)]
    t: Vec<Text>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Text {
    vi: String,
    en: String,
    ja: String,
}

/// Display name first, then other names people search for.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Names {
    en: Vec<String>,
    ja: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NamesFile {
    nutrient: BTreeMap<String, Names>,
    food: BTreeMap<String, Names>,
    #[serde(default)]
    dish: BTreeMap<String, Names>,
    #[serde(default)]
    recipe: BTreeMap<String, Names>,
    supplement: BTreeMap<String, Names>,
}

/// The files of `content/i18n/`.
pub(crate) struct Catalog {
    content: HashMap<String, Text>,
    ui: HashMap<String, Text>,
    names: NamesFile,
}

impl Catalog {
    pub(crate) fn from_files(files: &[(&str, &str)]) -> Result<Self, Vec<String>> {
        let mut errors = Vec::new();
        let mut cat = Self {
            content: HashMap::new(),
            ui: HashMap::new(),
            names: NamesFile {
                nutrient: BTreeMap::new(),
                food: BTreeMap::new(),
                dish: BTreeMap::new(),
                recipe: BTreeMap::new(),
                supplement: BTreeMap::new(),
            },
        };
        for (path, src) in files {
            let Some(name) = path.strip_prefix("i18n/") else {
                continue;
            };
            if name == "names.toml" {
                match toml::from_str(src) {
                    Ok(n) => cat.names = n,
                    Err(e) => errors.push(format!("{path}: {e}")),
                }
                continue;
            }
            let map = if name == "ui.toml" {
                &mut cat.ui
            } else {
                &mut cat.content
            };
            match toml::from_str::<TextFile>(src) {
                Ok(f) => {
                    for t in f.t {
                        if t.en.trim().is_empty() || t.ja.trim().is_empty() {
                            errors.push(format!("{path}: {:?} is not translated", t.vi));
                        }
                        if let Some(old) = map.insert(t.vi.clone(), t) {
                            errors.push(format!("{path}: {:?} is there twice", old.vi));
                        }
                    }
                }
                Err(e) => errors.push(format!("{path}: {e}")),
            }
        }
        if errors.is_empty() {
            Ok(cat)
        } else {
            Err(errors)
        }
    }

    /// The words of the interface in one language.
    fn words(&self, lang: Lang) -> HashMap<String, String> {
        self.ui
            .iter()
            .map(|(vi, t)| (vi.clone(), pick(lang, t).to_owned()))
            .collect()
    }
}

fn pick(lang: Lang, t: &Text) -> &str {
    match lang {
        Lang::Vi => &t.vi,
        Lang::En => &t.en,
        Lang::Ja => &t.ja,
    }
}

/// One translation run: what was used and what was missing.
struct Run<'a> {
    lang: Lang,
    cat: &'a Catalog,
    used: RefCell<HashSet<String>>,
    missing: RefCell<Vec<String>>,
}

impl Run<'_> {
    fn text(&self, s: &mut String) {
        if s.is_empty() {
            return;
        }
        if let Some(t) = self.cat.content.get(s.as_str()) {
            self.used.borrow_mut().insert(t.vi.clone());
            pick(self.lang, t).clone_into(s);
        } else if let Some(a) = self.lang.amount(s) {
            *s = a;
        } else {
            self.missing
                .borrow_mut()
                .push(format!("i18n: no {} for {s:?}", self.lang.code()));
        }
    }

    fn list(&self, l: &mut [String]) {
        l.iter_mut().for_each(|s| self.text(s));
    }

    /// Takes the names from `names.toml`. The Vietnamese name moves to
    /// `other`, where the Vietnamese page shows the English one.
    fn names(
        &self,
        table: &BTreeMap<String, Names>,
        slug: &str,
        name: &mut String,
        other: &mut String,
        aliases: &mut Vec<String>,
    ) {
        let list = table.get(slug).map(|n| match self.lang {
            Lang::Ja => &n.ja,
            _ => &n.en,
        });
        let Some((first, rest)) = list.and_then(|l| l.split_first()) else {
            self.missing
                .borrow_mut()
                .push(format!("i18n/names.toml: no name for {slug}"));
            return;
        };
        *other = std::mem::replace(name, first.clone());
        *aliases = rest.to_vec();
    }
}

impl Library {
    /// This library in another language, with its own search index.
    pub(crate) fn localized(&self, lang: Lang, cat: &Catalog) -> Result<Self, Vec<String>> {
        let run = Run {
            lang,
            cat,
            used: RefCell::default(),
            missing: RefCell::default(),
        };
        let mut lib = Self {
            lang,
            words: cat.words(lang),
            sources: self.sources.clone(),
            nutrients: self.nutrients.clone(),
            foods: self.foods.clone(),
            dishes: self.dishes.clone(),
            recipes: self.recipes.clone(),
            stages: self.stages.clone(),
            medicines: self.medicines.clone(),
            supplements: self.supplements.clone(),
            channels: self.channels.clone(),
            videos: self.videos.clone(),
            guides: self.guides.clone(),
            laws: self.laws.clone(),
            source_pos: self.source_pos.clone(),
            ..Self::default()
        };
        // Titles and publishers of sources stay as printed on the source.
        for s in &mut lib.sources {
            run.text(&mut s.note);
            if s.date.contains(char::is_alphabetic) {
                run.text(&mut s.date);
            }
        }
        for n in &mut lib.nutrients {
            let t = &cat.names.nutrient;
            run.names(t, &n.slug, &mut n.name, &mut n.name_en, &mut n.aliases);
            run.text(&mut n.summary);
            run.text(&mut n.upper_limit);
            for l in [
                &mut n.roles,
                &mut n.food_sources,
                &mut n.deficiency,
                &mut n.excess,
                &mut n.tips,
            ] {
                run.list(l);
            }
            for i in &mut n.intake {
                run.text(&mut i.who);
                run.text(&mut i.amount);
                run.text(&mut i.note);
            }
        }
        for f in &mut lib.foods {
            let t = &cat.names.food;
            run.names(t, &f.slug, &mut f.name, &mut f.name_en, &mut f.aliases);
            run.text(&mut f.summary);
            run.list(&mut f.notes);
        }
        for d in &mut lib.dishes {
            let t = &cat.names.dish;
            run.names(t, &d.slug, &mut d.name, &mut d.name_en, &mut d.aliases);
            run.text(&mut d.serving);
            run.text(&mut d.summary);
            run.list(&mut d.notes);
            for i in &mut d.ingredients {
                run.text(&mut i.label);
            }
        }
        for r in &mut lib.recipes {
            let t = &cat.names.recipe;
            run.names(t, &r.slug, &mut r.name, &mut r.name_en, &mut r.aliases);
            run.list(&mut r.tags);
            run.text(&mut r.summary);
            run.text(&mut r.photo_alt);
            run.text(&mut r.warning);
            run.text(&mut r.warning_more);
            run.list(&mut r.notes);
            for p in &mut r.parts {
                run.text(&mut p.title);
                for i in &mut p.items {
                    run.text(&mut i.name);
                    run.text(&mut i.unit);
                }
            }
            for s in &mut r.steps {
                run.text(&mut s.title);
                run.text(&mut s.brief);
                run.list(&mut s.body);
                run.text(&mut s.why);
                for p in &mut s.photos {
                    run.text(&mut p.alt);
                }
            }
            for l in &mut r.lighter {
                run.text(&mut l.text);
            }
        }
        for s in &mut lib.stages {
            run.text(&mut s.name);
            run.text(&mut s.ages);
            run.text(&mut s.summary);
            for a in &mut s.actions {
                run.text(&mut a.title);
                run.text(&mut a.detail);
                run.text(&mut a.when);
            }
        }
        for m in &mut lib.medicines {
            m.name_en = m.name.clone();
            run.text(&mut m.name);
            run.text(&mut m.group);
            run.text(&mut m.status_note);
            run.text(&mut m.summary);
            for l in [
                &mut m.uses,
                &mut m.warnings,
                &mut m.avoid,
                &mut m.interactions,
            ] {
                run.list(l);
            }
        }
        for s in &mut lib.supplements {
            let t = &cat.names.supplement;
            run.names(t, &s.slug, &mut s.name, &mut s.name_en, &mut s.aliases);
            run.text(&mut s.summary);
            run.text(&mut s.food_first);
            for l in [&mut s.may_help, &mut s.not_shown, &mut s.cautions] {
                run.list(l);
            }
        }
        for c in &mut lib.channels {
            run.text(&mut c.who);
            run.text(&mut c.note);
        }
        // The title is the video's own; the rest is ours.
        for v in lib.videos.iter_mut().filter(|v| v.checked) {
            run.text(&mut v.summary);
            run.list(&mut v.tags);
        }
        for g in &mut lib.guides {
            run.text(&mut g.meta.title);
            run.text(&mut g.meta.summary);
            run.text(&mut g.meta.keywords);
            let blocks: Vec<String> = blocks(&g.body)
                .into_iter()
                .map(|b| {
                    let mut b = b.to_owned();
                    run.text(&mut b);
                    b
                })
                .collect();
            g.body = blocks
                .join("\n\n")
                .replace("](/", &format!("]({}/", lang.base()));
            g.html = text::markdown(&g.body, &lib.laws);
        }

        let mut errors = run.missing.into_inner();
        let used = run.used.into_inner();
        errors.extend(
            cat.content
                .keys()
                .filter(|vi| !used.contains(*vi))
                .map(|vi| format!("i18n: {vi:?} is no longer in the content")),
        );
        if errors.is_empty() {
            lib.build_index();
            Ok(lib)
        } else {
            errors.sort();
            errors.dedup();
            Err(errors)
        }
    }

    /// A text of the interface, written in Vietnamese in the code, in this
    /// library's language. Tests check that every one is in `ui.toml`.
    pub fn t<'a>(&'a self, vi: &'a str) -> &'a str {
        self.words.get(vi).map_or(vi, String::as_str)
    }

    /// [`Self::t`] with `{0}`, `{1}`… replaced by `args`.
    pub fn f(&self, vi: &str, args: &[&str]) -> String {
        let mut out = self.t(vi).to_owned();
        for (i, a) in args.iter().enumerate() {
            out = out.replacen(&format!("{{{i}}}"), a, 1);
        }
        out
    }
}

/// The blocks of a Markdown text: what stands between empty lines.
fn blocks(body: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = None;
    let mut end = 0;
    let mut pos = 0;
    for line in body.split_inclusive('\n') {
        if line.trim().is_empty() {
            if let Some(s) = start.take() {
                out.push(body[s..end].trim());
            }
        } else {
            start.get_or_insert(pos);
            end = pos + line.len();
        }
        pos += line.len();
    }
    if let Some(s) = start {
        out.push(body[s..end].trim());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        let vi = |v| Lang::Vi.num(v);
        assert_eq!(vi(0.0), "0");
        assert_eq!(vi(2200.0), "2.200");
        assert_eq!(vi(1234567.5), "1.234.567,5");
        assert_eq!(vi(0.25), "0,25");
        assert_eq!(vi(3.104), "3,1");
        assert_eq!(vi(-1.5), "-1,5");
        assert_eq!(Lang::En.num(1234567.5), "1,234,567.5");
        assert_eq!(Lang::Ja.num(0.05), "0.05");
    }

    #[test]
    fn amounts() {
        let en = |s| Lang::En.amount(s);
        assert_eq!(en("2.200 kcal").as_deref(), Some("2,200 kcal"));
        assert_eq!(
            en("1.300 µg (1,3 mg)").as_deref(),
            Some("1,300 µg (1.3 mg)")
        );
        assert_eq!(Lang::Ja.amount("+7–10 g").as_deref(), Some("+7～10 g"));
        assert_eq!(en("19 g (6 tháng đầu)"), None);
        assert_eq!(en("mg"), None);
    }

    #[test]
    fn paths() {
        assert_eq!(Lang::of_path("/en"), Lang::En);
        assert_eq!(Lang::of_path("/ja/thuoc"), Lang::Ja);
        assert_eq!(Lang::of_path("/english"), Lang::Vi);
        assert_eq!(Lang::of_path("/"), Lang::Vi);
    }

    #[test]
    fn splits_blocks() {
        assert_eq!(blocks("\na\nb\n\n \n# c\n"), ["a\nb", "# c"]);
    }

    #[test]
    fn missing_and_stale_texts_are_errors() {
        let cat = |t: &str| {
            Catalog::from_files(&[("i18n/x.toml", t)]).unwrap_or_else(|e| panic!("{e:?}"))
        };
        let src = "[[source]]\nid='s'\ntitle='T'\npublisher='P'\nurl='https://e.org/'\ndate='2016'\naccessed='2026-12-19'\nkind='official'\nnote='Ghi chú'\n";
        let lib = Library::from_files([("s.toml", src)]).unwrap();
        let errs = lib.localized(Lang::En, &cat("")).unwrap_err();
        assert!(errs[0].contains("no en for \"Ghi chú\""), "{errs:?}");
        let one = "[[t]]\nvi='Ghi chú'\nen='Note'\nja='注'\n";
        let en = lib.localized(Lang::En, &cat(one)).unwrap();
        assert_eq!(en.sources[0].note, "Note");
        let two = format!("{one}[[t]]\nvi='Cũ'\nen='Old'\nja='古'\n");
        let errs = lib.localized(Lang::Ja, &cat(&two)).unwrap_err();
        assert!(errs[0].contains("no longer in the content"), "{errs:?}");
    }

    /// Every number of a Vietnamese text is in both translations. Months may
    /// be written as names in English, and "3 tháng đầu" as a trimester.
    #[test]
    fn numbers_survive_translation() {
        let cat = Catalog::from_files(crate::FILES).unwrap_or_else(|e| panic!("{e:?}"));
        let mut bad = Vec::new();
        for t in cat.content.values().chain(cat.ui.values()) {
            // "BS.CK1" is a doctor's degree.
            let vi = numbers_in(&t.vi.replace("CK1", ""), Lang::Vi);
            for (lang, s) in [(Lang::En, &t.en), (Lang::Ja, &t.ja)] {
                let got = numbers_in(s, lang);
                let lost: Vec<_> = vi.iter().filter(|n| !got.contains(n)).collect();
                let trimester = t.vi.contains("3 tháng ")
                    && (s.contains("rimester") || s.contains("妊娠") || s.contains("初期"))
                    && lost.iter().all(|n| *n == "3");
                if !lost.is_empty() && !trimester {
                    bad.push(format!("{}: {lost:?}\n  {}\n  {s}", lang.code(), t.vi));
                }
            }
        }
        assert!(bad.is_empty(), "{}\n{}", bad.len(), bad.join("\n"));
    }

    /// Numbers without separators for thousands and with a decimal point.
    fn numbers_in(s: &str, lang: Lang) -> Vec<String> {
        const MONTHS: [&str; 12] = [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ];
        let mut s = s.to_owned();
        if lang == Lang::En {
            for (i, m) in MONTHS.iter().enumerate() {
                s = s.replace(m, &format!(" {} ", i + 1));
            }
        }
        // Links hold numbers of their own.
        let mut text = String::new();
        let mut rest = s.as_str();
        while let Some(i) = rest.find("](") {
            text.push_str(&rest[..i]);
            rest = rest[i..].find(')').map_or("", |e| &rest[i + e..]);
        }
        text.push_str(rest);
        let (group, point) = if lang == Lang::Vi {
            ('.', ',')
        } else {
            (',', '.')
        };
        let c: Vec<char> = text.chars().collect();
        let digit = |i: usize| c.get(i).is_some_and(char::is_ascii_digit);
        let mut out = Vec::new();
        let mut i = 0;
        while i < c.len() {
            if !digit(i) {
                i += 1;
                continue;
            }
            let mut n = String::new();
            while i < c.len() {
                if digit(i) {
                    n.push(c[i]);
                } else if c[i] == group
                    && digit(i + 1)
                    && digit(i + 2)
                    && digit(i + 3)
                    && !digit(i + 4)
                {
                } else if (c[i] == point || (lang == Lang::Vi && c[i] == group))
                    && digit(i + 1)
                    && !n.contains('.')
                {
                    n.push('.');
                } else {
                    break;
                }
                i += 1;
            }
            let whole = n.split('.').next().unwrap_or("").trim_start_matches('0');
            let frac = n.split_once('.').map_or("", |(_, f)| f);
            let whole = if whole.is_empty() { "0" } else { whole };
            out.push(if frac.is_empty() {
                whole.to_owned()
            } else {
                format!("{whole}.{frac}")
            });
        }
        out
    }
}
