//! Word search over the whole library.
//!
//! Every page is split into fields (title, other names, summary, body). A
//! page scores for each query word and word pair it holds, more in the title
//! than in the body and more for rare words. Words match whole. When the
//! query has diacritics they count ("đau" is not "dầu"); without them any
//! spelling matches. Filler words are skipped and everyday phrases are
//! mapped to the words the pages use. English and Japanese have their own
//! way of cutting words and their own lists in [`words`].

use std::collections::HashMap;

use crate::i18n::Lang;
use crate::{text, words};

/// Weight of a word in the title, other names, summary and body.
const WEIGHTS: [f32; 4] = [6.0, 5.0, 2.5, 1.0];
/// Repeats of a word in one field count less and less.
const SATURATION: f32 = 1.2;
/// A pair of neighbouring words says more than the two words apart.
const PAIR: f32 = 1.6;
/// A hit must carry this share of the weight of the query's words, so a
/// topic the site lacks gives no result instead of noise.
const MIN_SHARE: f32 = 0.55;
/// Hits far below the best one are noise.
const MIN_OF_BEST: f32 = 0.2;
/// Added when the question names an age inside a life stage.
const AGE_BOOST: f32 = 45.0;

/// How one language cuts text into words and what it does with a question.
struct Rules {
    cut: fn(&str) -> Vec<text::Syllable>,
    filler: Vec<text::Syllable>,
    /// Longest first.
    phrases: Vec<(Vec<text::Syllable>, Vec<text::Syllable>)>,
    units: Vec<Vec<text::Syllable>>,
    /// Words that say the question is about a child.
    child: Vec<text::Syllable>,
    age: fn(&[text::Syllable]) -> Option<f32>,
}

impl Rules {
    fn of(lang: Lang) -> Self {
        let make = |cut: fn(&str) -> Vec<text::Syllable>,
                    filler: &str,
                    phrases: &[(&str, &str)],
                    units: &[&str],
                    child: &str,
                    age| {
            let mut phrases: Vec<_> = phrases.iter().map(|(a, b)| (cut(a), cut(b))).collect();
            phrases.sort_by_key(|(a, _)| std::cmp::Reverse(a.len()));
            Self {
                cut,
                filler: cut(filler),
                phrases,
                units: units.iter().map(|u| cut(u)).collect(),
                child: cut(child),
                age,
            }
        };
        match lang {
            Lang::Vi => make(text::syllables, FILLER, &PHRASES, &UNITS, "trẻ nhi", age_in),
            Lang::En => make(
                words::english,
                words::EN_FILLER,
                &words::EN_PHRASES,
                &[],
                "child",
                words::english_age,
            ),
            Lang::Ja => make(
                words::japanese,
                words::JA_FILLER,
                &words::JA_PHRASES,
                &[],
                "子",
                words::japanese_age,
            ),
        }
    }

    fn is_filler(&self, w: &text::Syllable, accented: bool) -> bool {
        self.filler.iter().any(|f| same(w, f, accented))
    }
}

/// Words that carry no topic in a question. Diacritics matter here too:
/// "cần" is filler, "cân" is not.
const FILLER: &str = "gì nào bao nhiêu có cần không nên cho thì là bị cái và để được khi mỗi một \
ngày những các làm sao thế ăn uống dùng nhất tôi mình con hay tốt mấy bằng của với ở ai nếu \
cách như độ phải loại chất thuốc thực phẩm bệnh nhiều giàu tuổi tháng tác dụng";

/// Everyday phrase → the words the pages use.
const PHRASES: [(&str, &str); 30] = [
    ("cao huyết áp", "tăng huyết áp"),
    ("huyết áp cao", "tăng huyết áp"),
    ("đái tháo đường", "tiểu đường"),
    ("mỡ máu cao", "mỡ máu cholesterol"),
    ("mỡ máu", "mỡ máu cholesterol"),
    ("mỡ trong máu", "mỡ máu cholesterol"),
    ("bà bầu", "mang thai"),
    ("có bầu", "mang thai"),
    ("mang bầu", "mang thai"),
    ("có thai", "mang thai"),
    ("bao tử", "dạ dày"),
    ("người già", "người cao tuổi"),
    ("người lớn tuổi", "người cao tuổi"),
    ("em bé", "trẻ"),
    ("cho bé", "cho trẻ"),
    ("bé", "trẻ"),
    ("con sốt", "trẻ sốt"),
    ("con bị", "trẻ bị"),
    ("ăn dặm", "ăn bổ sung bú mẹ"),
    ("mề đay", "mày đay"),
    ("axit", "acid"),
    ("iốt", "iod"),
    ("i ốt", "iod"),
    ("gout", "gút"),
    ("chân răng", "lợi"),
    ("bổ máu", "thiếu máu sắt"),
    // A sauce, not a fever; see `Library::build_index`.
    ("nước sốt", "nước xốt"),
    ("sốt cà", "xốt cà"),
    ("sốt dầu hào", "xốt dầu hào"),
    ("sốt mận", "xốt mận"),
];

/// Names of illnesses whose words mean something else apart: a page on
/// bleeding is no answer to "sốt xuất huyết". They count as one word.
const UNITS: [&str; 5] = [
    "rối loạn tiền đình",
    "sốt xuất huyết",
    "tay chân miệng",
    "gan nhiễm mỡ",
    "tiền đình",
];

/// A page as the index sees it.
pub struct Page {
    pub title: String,
    pub names: String,
    /// What the page's subject itself is called, for `not_for_children`.
    pub called: String,
    pub summary: String,
    pub body: String,
    /// Ages in years this page is for: from, up to (not included).
    pub ages: Option<(f32, f32)>,
    /// Not offered when the question is about a child, unless it is named.
    pub not_for_children: bool,
    /// Between two pages of one name, the lower one gives way.
    pub prior: f32,
    /// A cooking page. There are hundreds, so they do not decide which words
    /// of the other pages are rare.
    pub recipe: bool,
}

#[derive(Debug, Default)]
pub struct Index {
    lang: Lang,
    /// Words with their diacritics, then without: page and weight.
    exact: HashMap<String, Vec<(u32, f32)>>,
    folded: HashMap<String, Vec<(u32, f32)>>,
    pages: Vec<PageInfo>,
    /// Pages that decide which words are rare: all but the recipes, or all in
    /// an index of recipes only.
    judges: usize,
}

#[derive(Debug)]
struct PageInfo {
    ages: Option<(f32, f32)>,
    not_for_children: bool,
    prior: f32,
    recipe: bool,
    judge: bool,
    title_len: usize,
    /// Folded words of [`Page::called`].
    called: Vec<String>,
}

/// One word or word pair of the query.
struct Term {
    list: Vec<(u32, f32)>,
    weight: f32,
    /// Whole words decide whether a page covers the question.
    word: bool,
}

impl Index {
    pub fn build(pages: &[Page], lang: Lang) -> Self {
        let mut idx = Self {
            lang,
            ..Self::default()
        };
        let rules = Rules::of(lang);
        let mixed = pages.iter().any(|p| !p.recipe);
        for (n, p) in pages.iter().enumerate() {
            let fields = [&p.title, &p.names, &p.summary, &p.body]
                .map(|s| join_units((rules.cut)(s), &rules.units, true));
            let mut exact: HashMap<String, [f32; 4]> = HashMap::new();
            let mut folded: HashMap<String, [f32; 4]> = HashMap::new();
            for (f, words) in fields.iter().enumerate() {
                let mut add = |e: String, d: String| {
                    exact.entry(e).or_default()[f] += 1.0;
                    folded.entry(d).or_default()[f] += 1.0;
                };
                for w in words {
                    add(w.exact.clone(), w.folded.clone());
                }
                for p in words.windows(2) {
                    add(
                        pair(&p[0].exact, &p[1].exact),
                        pair(&p[0].folded, &p[1].folded),
                    );
                }
            }
            for (from, to) in [(exact, &mut idx.exact), (folded, &mut idx.folded)] {
                for (word, counts) in from {
                    let w = counts
                        .iter()
                        .zip(WEIGHTS)
                        .map(|(c, w)| w * c / (c + SATURATION))
                        .sum();
                    to.entry(word).or_default().push((n as u32, w));
                }
            }
            idx.pages.push(PageInfo {
                ages: p.ages,
                not_for_children: p.not_for_children,
                prior: p.prior,
                recipe: p.recipe,
                judge: !(mixed && p.recipe),
                title_len: p.title.len(),
                called: (rules.cut)(&p.called)
                    .into_iter()
                    .map(|w| w.folded)
                    .collect(),
            });
        }
        idx.judges = idx.pages.iter().filter(|p| p.judge).count();
        idx
    }

    pub fn is_recipe(&self, page: usize) -> bool {
        self.pages[page].recipe
    }

    /// Page numbers, best first. `typing`: the last word may be unfinished.
    pub fn search(&self, query: &str, limit: usize, typing: bool) -> Vec<usize> {
        let rules = Rules::of(self.lang);
        let words = (rules.cut)(query);
        if words.is_empty() {
            return Vec::new();
        }
        let accented = words.iter().any(|w| w.accented());
        let words = join_units(
            rewrite(words, &rules.phrases, typing),
            &rules.units,
            accented,
        );
        let last = words.len() - 1;
        let filler: Vec<bool> = words.iter().map(|w| rules.is_filler(w, accented)).collect();
        // An unfinished last word is not judged as filler ("khoai la…").
        let keep_all = filler.iter().all(|f| *f);
        let age = (rules.age)(&words);
        let mut terms = Vec::new();
        for (i, w) in words.iter().enumerate() {
            let open = typing && i == last;
            if filler[i] && !keep_all && !open {
                continue;
            }
            // The number of an age is handled by the age boost.
            if age.is_some() && w.exact.bytes().all(|b| b.is_ascii_digit()) {
                continue;
            }
            let mut list = self.lookup(&w.exact, &w.folded, accented);
            // Vietnamese words are short: only a long unknown word, such as
            // the start of a medicine's name, is completed after typing.
            if open || (list.is_empty() && w.folded.len() >= 5) {
                self.add_prefix(&w.folded, &mut list);
            }
            let weight = if filler[i] && !keep_all { 0.3 } else { 1.0 };
            terms.push(self.term(list, weight, true));
        }
        for i in 1..words.len() {
            // In Japanese the letters of a word stand apart, so every pair
            // tells something and a pair without filler is part of a word.
            if filler[i - 1] && filler[i] && self.lang != Lang::Ja {
                continue;
            }
            let (a, b) = (&words[i - 1], &words[i]);
            let list = self.lookup(
                &pair(&a.exact, &b.exact),
                &pair(&a.folded, &b.folded),
                accented,
            );
            // Two whole katakana words side by side are not one longer word.
            let letter = |w: &str| w.chars().count() == 1;
            let word = self.lang == Lang::Ja
                && !filler[i - 1]
                && !filler[i]
                && (letter(&a.exact) || letter(&b.exact));
            terms.push(self.term(list, PAIR, word));
        }

        let full: f32 = terms.iter().filter(|t| t.word).map(|t| t.weight).sum();
        let mut score = vec![0f32; self.pages.len()];
        let mut share = vec![0f32; self.pages.len()];
        for t in &terms {
            for &(p, w) in &t.list {
                score[p as usize] += t.weight * w;
                if t.word {
                    share[p as usize] += t.weight;
                }
            }
        }
        let child = age.is_some_and(|a| a < 18.0)
            || words
                .iter()
                .any(|w| rules.child.iter().any(|c| same(w, c, accented)));
        for (i, p) in self.pages.iter().enumerate() {
            score[i] *= p.prior;
            if let (Some(a), Some((from, to))) = (age, p.ages)
                && (from..to).contains(&a)
            {
                score[i] += AGE_BOOST;
                share[i] = full;
            }
            if child
                && p.not_for_children
                && !words
                    .iter()
                    .any(|w| p.called.contains(&w.folded) && w.folded.len() > 5)
            {
                score[i] = 0.0;
            }
        }
        let best = (0..score.len())
            .filter(|&i| share[i] >= full * MIN_SHARE)
            .map(|i| score[i])
            .fold(0.0, f32::max);
        let mut hits: Vec<usize> = (0..score.len())
            .filter(|&i| score[i] > 0.0 && share[i] >= full * MIN_SHARE)
            .filter(|&i| score[i] >= best * MIN_OF_BEST)
            .collect();
        hits.sort_by(|&a, &b| {
            score[b]
                .total_cmp(&score[a])
                .then_with(|| self.pages[a].title_len.cmp(&self.pages[b].title_len))
        });
        hits.truncate(limit);
        hits
    }

    /// Pages with a word: as typed when the query has diacritics, falling
    /// back to any spelling when that finds nothing.
    fn lookup(&self, exact: &str, folded: &str, accented: bool) -> Vec<(u32, f32)> {
        let hit = if accented {
            self.exact.get(exact)
        } else {
            None
        };
        hit.or_else(|| self.folded.get(folded))
            .cloned()
            .unwrap_or_default()
    }

    /// Adds pages that hold a longer word starting with `start`.
    fn add_prefix(&self, start: &str, list: &mut Vec<(u32, f32)>) {
        if start.len() < 2 {
            return;
        }
        let mut best: HashMap<u32, f32> = list.iter().copied().collect();
        for (word, pages) in &self.folded {
            if word.len() > start.len() && !word.contains(' ') && word.starts_with(start) {
                for &(p, w) in pages {
                    let e = best.entry(p).or_default();
                    *e = e.max(w * 0.8);
                }
            }
        }
        *list = best.into_iter().collect();
    }

    /// Rare words weigh more; a word no page holds weighs most of all.
    fn term(&self, list: Vec<(u32, f32)>, factor: f32, word: bool) -> Term {
        let n = self.judges as f32;
        let judges = list.iter().filter(|(p, _)| self.pages[*p as usize].judge);
        let df = (judges.count() as f32).max(0.5);
        Term {
            weight: factor * (1.0 + n / df).ln(),
            list,
            word,
        }
    }
}

fn pair(a: &str, b: &str) -> String {
    format!("{a} {b}")
}

/// Makes one word of each run of words that is in `units`.
fn join_units(
    words: Vec<text::Syllable>,
    units: &[Vec<text::Syllable>],
    accented: bool,
) -> Vec<text::Syllable> {
    let mut out = Vec::with_capacity(words.len());
    let mut i = 0;
    while i < words.len() {
        let unit = units.iter().find(|u| {
            words
                .get(i..i + u.len())
                .is_some_and(|part| part.iter().zip(*u).all(|(w, f)| same(w, f, accented)))
        });
        if let Some(u) = unit {
            let glue =
                |f: fn(&text::Syllable) -> &str| u.iter().map(f).collect::<Vec<_>>().join("_");
            out.push(text::Syllable {
                exact: glue(|w| &w.exact),
                folded: glue(|w| &w.folded),
            });
            i += u.len();
        } else {
            out.push(words[i].clone());
            i += 1;
        }
    }
    out
}

fn same(a: &text::Syllable, b: &text::Syllable, accented: bool) -> bool {
    if accented {
        a.exact == b.exact
    } else {
        a.folded == b.folded
    }
}

/// Applies the phrases once, left to right, longest phrase first. While
/// typing, the last word of a phrase may be unfinished ("cao huyết á").
fn rewrite(
    words: Vec<text::Syllable>,
    table: &[(Vec<text::Syllable>, Vec<text::Syllable>)],
    typing: bool,
) -> Vec<text::Syllable> {
    let accented = words.iter().any(|w| w.accented());
    let mut out = Vec::new();
    let mut i = 0;
    'words: while i < words.len() {
        for (from, to) in table {
            let Some(part) = words.get(i..i + from.len()) else {
                continue;
            };
            let ends = typing && from.len() > 2 && i + from.len() == words.len();
            let hit = part.iter().zip(from).enumerate().all(|(n, (w, f))| {
                same(w, f, accented)
                    || (ends && n + 1 == from.len() && f.folded.starts_with(&w.folded))
            });
            // Without diacritics "be" could be "bé", "bè" or "bẻ".
            if hit && (accented || from.len() > 1 || from[0].exact == from[0].folded) {
                out.extend(to.iter().cloned());
                i += from.len();
                continue 'words;
            }
        }
        out.push(words[i].clone());
        i += 1;
    }
    out
}

/// The age a question names, in years: "40 tuổi", "6 tháng tuổi".
fn age_in(words: &[text::Syllable]) -> Option<f32> {
    words.windows(2).enumerate().find_map(|(i, w)| {
        let n: f32 = w[0].folded.parse().ok()?;
        let unit = w[1].folded.as_str();
        let next = words.get(i + 2).map(|w| w.folded.as_str());
        match unit {
            "tuoi" if n <= 120.0 => Some(n),
            "thang" if n <= 60.0 && next == Some("tuoi") => Some(n / 12.0),
            _ => None,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ages() {
        let age = |s: &str| age_in(&text::syllables(s));
        assert_eq!(age("40 tuổi cần khám gì"), Some(40.0));
        assert_eq!(age("bé 6 tháng tuổi"), Some(0.5));
        assert_eq!(age("uống 2 viên"), None);
        assert_eq!(age("vitamin b12"), None);
        assert_eq!(age("999 tuổi"), None);
    }

    #[test]
    fn phrases_need_the_same_diacritics() {
        let words = |s: &str| -> String {
            let v = rewrite(text::syllables(s), &Rules::of(Lang::Vi).phrases, false);
            v.iter()
                .map(|w| w.folded.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        };
        assert_eq!(words("cao huyết áp"), "tang huyet ap");
        assert_eq!(words("cao huyet ap"), "tang huyet ap");
        assert_eq!(words("quả bầu"), "qua bau");
        assert_eq!(words("bẻ"), "be");
    }
}
