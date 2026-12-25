//! Links from our texts to the legal documents on QLaw, the law site of
//! QHome. `content/qlaw.toml` lists the documents that QLaw holds, so a
//! document it lacks stays plain text instead of a dead link.

use std::ops::Range;

use serde::Deserialize;

use crate::model::{Source, SourceKind};

const QLAW: &str = "https://qlaw.qhome.cloud";

/// One legal document that QLaw holds.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Law {
    /// The number as QLaw writes it: `13/2026/TT-BYT`.
    pub number: String,
    /// `Luật`, `Thông tư`…
    pub kind: String,
    /// Other ways our texts name it: `Luật Phòng bệnh`, `Thông tư 13/2026`.
    #[serde(default)]
    pub also: Vec<String>,
    /// When we last opened it on QLaw, `YYYY-MM-DD`.
    pub checked: String,
}

impl Law {
    /// `Thông tư 13/2026/TT-BYT`.
    pub fn label(&self) -> String {
        format!("{} {}", self.kind, self.number)
    }

    /// QLaw's address for a number leads straight to the document, and to the
    /// article when one is named. The number is used rather than QLaw's own
    /// id, which depends on where QLaw got its copy.
    pub fn url(&self, article: Option<&str>) -> String {
        let q = match article {
            Some(a) => format!("Điều {a} {}", self.number),
            None => self.number.clone(),
        };
        format!("{QLAW}/tim?q={}", encode(&q))
    }
}

/// A place in a text that names a document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mention {
    pub range: Range<usize>,
    pub url: String,
    law: usize,
}

/// The documents on QLaw with every way to name them.
#[derive(Debug, Clone, Default)]
pub struct Laws {
    list: Vec<Law>,
    /// Name and position in `list`, longest name first.
    names: Vec<(String, usize)>,
}

impl Laws {
    pub fn new(list: Vec<Law>) -> Self {
        let mut names = Vec::new();
        for (i, l) in list.iter().enumerate() {
            names.push((l.number.clone(), i));
            names.push((l.label(), i));
            names.extend(l.also.iter().map(|n| (n.clone(), i)));
        }
        names.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then_with(|| a.0.cmp(&b.0)));
        Self { list, names }
    }

    pub fn list(&self) -> &[Law] {
        &self.list
    }

    /// Every place in `text` that names a document, in order. `Điều 3` right
    /// before the name is part of the place and of the address.
    pub fn mentions(&self, text: &str) -> Vec<Mention> {
        let mut out: Vec<Mention> = Vec::new();
        let mut from = 0;
        for (pos, _) in text.char_indices() {
            if pos < from || !free(text[..pos].chars().next_back()) {
                continue;
            }
            let rest = &text[pos..];
            let Some((name, law)) = self.names.iter().find(|(n, _)| {
                rest.starts_with(n.as_str()) && free(rest[n.len()..].chars().next())
            }) else {
                continue;
            };
            let article = article_before(&text[from..pos]);
            out.push(Mention {
                range: article.map_or(pos, |(len, _)| pos - len)..pos + name.len(),
                url: self.list[*law].url(article.map(|(_, a)| a)),
                law: *law,
            });
            from = pos + name.len();
        }
        out
    }

    /// The document that a source is, or that it reports on: the first one
    /// its title names.
    pub fn of_source(&self, s: &Source) -> Option<&Law> {
        self.mentions(&s.title).first().map(|m| &self.list[m.law])
    }

    /// [`Self::of_source`] when the source is the document itself, not news about it.
    pub fn is_source(&self, s: &Source) -> Option<&Law> {
        (s.kind == SourceKind::Law)
            .then(|| self.of_source(s))
            .flatten()
    }

    /// `text` as HTML, with a link where it names a document. Only the first
    /// of equal links is made.
    pub fn html(&self, text: &str) -> String {
        let mut done = Vec::new();
        self.html_once(text, &mut done)
    }

    /// [`Self::html`] over several texts of one page; `done` holds the
    /// addresses that already have a link.
    pub(crate) fn html_once(&self, text: &str, done: &mut Vec<String>) -> String {
        let mut out = String::with_capacity(text.len());
        let mut at = 0;
        for m in self.mentions(text) {
            if done.contains(&m.url) {
                continue;
            }
            escape(&text[at..m.range.start], &mut out);
            out.push_str("<a href=\"");
            escape(&m.url, &mut out);
            out.push_str("\" rel=\"noopener\" target=\"_blank\">");
            escape(&text[m.range.clone()], &mut out);
            out.push_str("</a>");
            at = m.range.end;
            done.push(m.url);
        }
        escape(&text[at..], &mut out);
        out
    }
}

/// Whether a name may start after, or end before, this character:
/// `13/2026` is not a name inside `113/2026` or `13/2026/NĐ-CP`.
fn free(c: Option<char>) -> bool {
    c.is_none_or(|c| !c.is_alphanumeric() && c != '/' && c != '-')
}

/// `Điều 3 ` at the end of a text: its length and the article number.
fn article_before(text: &str) -> Option<(usize, &str)> {
    let t = text.strip_suffix(' ')?;
    let start = t.rfind(' ')? + 1;
    let article = &t[start..];
    let digits = article.trim_end_matches(|c: char| c.is_ascii_lowercase() || c == 'đ');
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let head = t[..start - 1]
        .strip_suffix("Điều")
        .or_else(|| t[..start - 1].strip_suffix("điều"))?;
    free(head.chars().next_back()).then_some((text.len() - head.len(), article))
}

/// Percent-encodes a query value.
fn encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~/".contains(&b) {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn escape(s: &str, out: &mut String) {
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn laws() -> Laws {
        let law = |number: &str, kind: &str, also: &[&str]| Law {
            number: number.into(),
            kind: kind.into(),
            also: also.iter().map(|&s| s.into()).collect(),
            checked: "2026-12-25".into(),
        };
        Laws::new(vec![
            law("13/2026/TT-BYT", "Thông tư", &["Thông tư 13/2026"]),
            law("114/2025/QH15", "Luật", &["Luật Phòng bệnh"]),
            law("13/2016/TTLT-BYT-BGDĐT", "Thông tư liên tịch", &[]),
        ])
    }

    fn places(text: &str) -> Vec<(String, String)> {
        laws()
            .mentions(text)
            .into_iter()
            .map(|m| {
                let q = m.url.rsplit_once("?q=").unwrap().1.to_owned();
                (text[m.range].to_owned(), q)
            })
            .collect()
    }

    fn pair(a: &str, b: &str) -> (String, String) {
        (a.into(), b.into())
    }

    #[test]
    fn finds_the_longest_name() {
        assert_eq!(
            places("Theo Thông tư 13/2026/TT-BYT và Luật Phòng bệnh."),
            [
                pair("Thông tư 13/2026/TT-BYT", "13/2026/TT-BYT"),
                pair("Luật Phòng bệnh", "114/2025/QH15"),
            ]
        );
        assert_eq!(
            places("(Thông tư 13/2026)"),
            [pair("Thông tư 13/2026", "13/2026/TT-BYT")]
        );
    }

    #[test]
    fn an_article_is_part_of_the_link() {
        assert_eq!(
            places("Theo Điều 3 Thông tư 13/2026/TT-BYT: viêm gan B"),
            [pair(
                "Điều 3 Thông tư 13/2026/TT-BYT",
                "%C4%90i%E1%BB%81u%203%2013/2026/TT-BYT"
            )]
        );
        // A number that is no article.
        assert_eq!(
            places("Có 3 Thông tư 13/2026/TT-BYT")[0].0,
            "Thông tư 13/2026/TT-BYT"
        );
    }

    #[test]
    fn other_documents_stay_plain() {
        for t in [
            "Thông tư 113/2026/TT-BYT",
            "Thông tư 13/2026/TT-BYTX",
            "Thông tư 13/2026/TT-BTC",
            "Quyết định 1675/QĐ-BYT",
            "Điều",
            "",
        ] {
            assert!(places(t).is_empty(), "{t}");
        }
    }

    #[test]
    fn html_is_escaped_and_links_once() {
        let html = laws().html("<b> Luật Phòng bệnh & Luật Phòng bệnh");
        assert!(
            html.starts_with("&lt;b&gt; <a href=\"https://qlaw.qhome.cloud/tim?q=114/2025/QH15\"")
        );
        assert!(html.ends_with("</a> &amp; Luật Phòng bệnh"), "{html}");
        assert_eq!(html.matches("<a ").count(), 1);
    }

    #[test]
    fn letters_outside_ascii_are_encoded() {
        assert!(
            laws().list()[2]
                .url(None)
                .ends_with("13/2016/TTLT-BYT-BGD%C4%90T")
        );
    }
}
