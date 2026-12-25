//! Text helpers: Vietnamese folding for search, safe Markdown rendering.

use pulldown_cmark::{CowStr, Event, Options, Parser, Tag, TagEnd, html};

use crate::law::Laws;

/// Lower-cases and removes Vietnamese diacritics so `Sắt` matches `sat` and
/// `đậu` matches `dau`. Handles precomposed letters and combining marks.
pub fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars().flat_map(char::to_lowercase) {
        if ('\u{300}'..='\u{36f}').contains(&c) {
            continue;
        }
        out.push(base(c));
    }
    out
}

/// One word of a text, as the search compares it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Syllable {
    /// Letters with their hats and hooks, then the tone as a digit, so both
    /// tone placements ("khoẻ", "khỏe") and both Unicode forms are equal.
    pub exact: String,
    /// Without any diacritics.
    pub folded: String,
}

impl Syllable {
    pub fn accented(&self) -> bool {
        self.exact != self.folded
    }
}

/// Splits text into search words.
pub fn syllables(s: &str) -> Vec<Syllable> {
    s.split(|c: char| !c.is_alphanumeric() && !is_mark(c))
        .filter(|w| w.chars().any(char::is_alphanumeric))
        .map(syllable)
        .collect()
}

fn is_mark(c: char) -> bool {
    ('\u{300}'..='\u{36f}').contains(&c)
}

fn syllable(word: &str) -> Syllable {
    let mut exact = String::with_capacity(word.len() + 1);
    let mut tone = None;
    for c in word.chars().flat_map(char::to_lowercase) {
        let (letter, t) = split_tone(c);
        tone = t.or(tone);
        match (letter, exact.chars().last()) {
            // Combining hat, breve and horn join the letter before them.
            (Some('\u{302}'), Some(l @ ('a' | 'e' | 'o'))) => {
                exact.pop();
                exact.push(if l == 'a' {
                    'â'
                } else if l == 'e' {
                    'ê'
                } else {
                    'ô'
                });
            }
            (Some('\u{306}'), Some('a')) => {
                exact.pop();
                exact.push('ă');
            }
            (Some('\u{31b}'), Some(l @ ('o' | 'u'))) => {
                exact.pop();
                exact.push(if l == 'o' { 'ơ' } else { 'ư' });
            }
            (Some(l), _) if !is_mark(l) => exact.push(l),
            _ => {}
        }
    }
    let folded = fold(&exact);
    exact.extend(tone);
    Syllable { exact, folded }
}

/// A letter without its tone, and the tone as a digit. A combining tone
/// mark has no letter.
fn split_tone(c: char) -> (Option<char>, Option<char>) {
    const TONES: [char; 5] = ['1', '2', '3', '4', '5'];
    const MARKS: [char; 5] = ['\u{300}', '\u{301}', '\u{309}', '\u{303}', '\u{323}'];
    const ROWS: [(char, &str); 12] = [
        ('a', "àáảãạ"),
        ('ă', "ằắẳẵặ"),
        ('â', "ầấẩẫậ"),
        ('e', "èéẻẽẹ"),
        ('ê', "ềếểễệ"),
        ('i', "ìíỉĩị"),
        ('o', "òóỏõọ"),
        ('ô', "ồốổỗộ"),
        ('ơ', "ờớởỡợ"),
        ('u', "ùúủũụ"),
        ('ư', "ừứửữự"),
        ('y', "ỳýỷỹỵ"),
    ];
    if c.is_ascii() {
        return (Some(c), None);
    }
    if let Some(i) = MARKS.iter().position(|&m| m == c) {
        return (None, Some(TONES[i]));
    }
    for (l, row) in ROWS {
        if let Some(i) = row.chars().position(|r| r == c) {
            return (Some(l), Some(TONES[i]));
        }
    }
    (Some(c), None)
}

fn base(c: char) -> char {
    const TABLE: [(char, &str); 7] = [
        ('a', "àáảãạăằắẳẵặâầấẩẫậ"),
        ('e', "èéẻẽẹêềếểễệ"),
        ('i', "ìíỉĩị"),
        ('o', "òóỏõọôồốổỗộơờớởỡợ"),
        ('u', "ùúủũụưừứửữự"),
        ('y', "ỳýỷỹỵ"),
        ('d', "đ"),
    ];
    if c.is_ascii() {
        return c;
    }
    for (b, variants) in TABLE {
        if variants.contains(c) {
            return b;
        }
    }
    c
}

/// A link target we allow from content: https, http, mailto, or a site path
/// or fragment. Anything else (`javascript:`, `data:`) is dropped.
pub fn safe_link(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    lower.starts_with("https://")
        || lower.starts_with("http://")
        || lower.starts_with("mailto:")
        || lower.starts_with('#')
        || (lower.starts_with('/') && !lower.starts_with("//"))
}

/// Renders Markdown to HTML. Raw HTML in the source is shown as text, links
/// with an unsafe scheme lose their target, and images become their alt text
/// (no third-party request), so a content file can never inject markup,
/// script or tracking. A heading may name its anchor: `## Bỏng {#bong}`.
/// The first mention of a legal document outside links, headings and code
/// becomes a link to QLaw.
pub fn markdown(src: &str, laws: &Laws) -> String {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_HEADING_ATTRIBUTES);
    let parser = Parser::new_ext(src, opts).filter_map(|ev| match ev {
        Event::Html(t) | Event::InlineHtml(t) => Some(Event::Text(t)),
        Event::Start(Tag::Link {
            link_type,
            dest_url,
            title,
            id,
        }) => {
            let dest_url = if safe_link(&dest_url) {
                dest_url
            } else {
                CowStr::Borrowed("#")
            };
            Some(Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }))
        }
        // Only the anchor: other attributes could carry script.
        Event::Start(Tag::Heading { level, id, .. }) => Some(Event::Start(Tag::Heading {
            level,
            id,
            classes: Vec::new(),
            attrs: Vec::new(),
        })),
        // The alt text between the two image events stays as plain text.
        Event::Start(Tag::Image { .. }) | Event::End(TagEnd::Image) => None,
        other => Some(other),
    });
    let mut plain = 0u32;
    let mut done = Vec::new();
    let parser = parser.map(|ev| match ev {
        Event::Start(Tag::Link { .. } | Tag::Heading { .. } | Tag::CodeBlock(_)) => {
            plain += 1;
            ev
        }
        Event::End(TagEnd::Link | TagEnd::Heading(_) | TagEnd::CodeBlock) => {
            plain -= 1;
            ev
        }
        Event::Text(t) if plain == 0 && !laws.mentions(&t).is_empty() => {
            Event::InlineHtml(laws.html_once(&t, &mut done).into())
        }
        ev => ev,
    });
    let mut out = String::new();
    html::push_html(&mut out, parser);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_vietnamese() {
        assert_eq!(fold("Sắt và Kẽm"), "sat va kem");
        assert_eq!(fold("ĐẬU PHỤ"), "dau phu");
        assert_eq!(fold("Người cao tuổi"), "nguoi cao tuoi");
        // Decomposed form (e + combining circumflex + combining acute).
        assert_eq!(fold("e\u{302}\u{301}"), "e");
        assert_eq!(fold("Vitamin B12"), "vitamin b12");
    }

    #[test]
    fn markdown_escapes_html() {
        let html = markdown(
            "# Tiêu đề\n\n<script>alert(1)</script>\n\nchữ <b>đậm</b>",
            &Laws::default(),
        );
        assert!(html.contains("<h1>Tiêu đề</h1>"));
        assert!(!html.contains("<script>"));
        assert!(html.contains("&lt;script&gt;"));
        assert!(!html.contains("<b>"));
    }

    #[test]
    fn markdown_links_and_images() {
        let html = markdown(
            "[a](javascript:alert(1)) [b](https://moh.gov.vn) ![ảnh](https://x.example/p.png)",
            &Laws::default(),
        );
        assert!(!html.contains("javascript:"), "{html}");
        assert!(html.contains("href=\"https://moh.gov.vn\""));
        assert!(!html.contains("<img"), "{html}");
        assert!(html.contains("ảnh"));
        assert!(!safe_link("//evil.example") && safe_link("/nguon") && !safe_link("data:x"));
    }

    #[test]
    fn headings_keep_only_their_anchor() {
        let html = markdown("## Bỏng {#bong .x onclick=alert(1)}", &Laws::default());
        assert_eq!(html, "<h2 id=\"bong\">Bỏng</h2>\n");
    }

    #[test]
    fn splits_words() {
        let w: Vec<_> = syllables("Vitamin B12, sắt!")
            .into_iter()
            .map(|w| (w.exact, w.folded))
            .collect();
        let want = [("vitamin", "vitamin"), ("b12", "b12"), ("săt2", "sat")];
        assert_eq!(w, want.map(|(a, b)| (a.to_owned(), b.to_owned())));
        // "ệ" typed as e + dot below + circumflex, in both orders.
        for s in ["bệnh", "be\u{323}\u{302}nh", "be\u{302}\u{323}nh"] {
            assert_eq!(syllables(s)[0].exact, "bênh5", "{s:?}");
        }
        assert_eq!(syllables("ƯỚC"), syllables("u\u{31b}o\u{31b}\u{301}c"));
    }
}
