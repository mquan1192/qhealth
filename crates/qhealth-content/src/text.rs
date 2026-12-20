//! Text helpers: Vietnamese folding for search, safe Markdown rendering.

use pulldown_cmark::{CowStr, Event, Options, Parser, Tag, TagEnd, html};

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

/// Folded spellings that mean the same thing as a word the pages use. The
/// pages say "tiểu đường", the formal name is "đái tháo đường".
const SYNONYMS: [(&str, &str); 1] = [("dai thao duong", "tieu duong")];

/// Rewrites a folded query so a formal name finds the everyday one.
pub fn synonyms(folded: &str) -> String {
    let mut q = folded.to_owned();
    for (from, to) in SYNONYMS {
        q = q.replace(from, to);
    }
    q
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

/// Splits folded text into search words (letters and digits).
pub fn words(folded: &str) -> impl Iterator<Item = &str> {
    folded
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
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
/// script or tracking.
pub fn markdown(src: &str) -> String {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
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
        // The alt text between the two image events stays as plain text.
        Event::Start(Tag::Image { .. }) | Event::End(TagEnd::Image) => None,
        other => Some(other),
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
        let html = markdown("# Tiêu đề\n\n<script>alert(1)</script>\n\nchữ <b>đậm</b>");
        assert!(html.contains("<h1>Tiêu đề</h1>"));
        assert!(!html.contains("<script>"));
        assert!(html.contains("&lt;script&gt;"));
        assert!(!html.contains("<b>"));
    }

    #[test]
    fn markdown_links_and_images() {
        let html = markdown(
            "[a](javascript:alert(1)) [b](https://moh.gov.vn) ![ảnh](https://x.example/p.png)",
        );
        assert!(!html.contains("javascript:"), "{html}");
        assert!(html.contains("href=\"https://moh.gov.vn\""));
        assert!(!html.contains("<img"), "{html}");
        assert!(html.contains("ảnh"));
        assert!(!safe_link("//evil.example") && safe_link("/nguon") && !safe_link("data:x"));
    }

    #[test]
    fn splits_words() {
        let w: Vec<_> = words("vitamin b12, sắt").collect();
        assert_eq!(w, ["vitamin", "b12", "sắt"]);
    }
}
