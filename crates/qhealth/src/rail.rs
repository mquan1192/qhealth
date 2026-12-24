//! The rail beside a page on wide screens: the parts of the page and links to
//! its neighbours. On a phone the neighbours come after the page and the list
//! of parts is not shown.

/// Where `partials/rail.html` wants the list of parts.
const SLOT: &str = "<!--toc-->";
/// Below this many headings a list of parts only repeats the page.
const MIN_PARTS: usize = 3;

/// A link to a page of the same group.
pub struct Near {
    /// Path without the language.
    pub href: String,
    pub label: String,
    pub current: bool,
}

/// Fills the slot with links to every `<h2>` of the `<article>`, and gives an
/// id to the headings without one. `html` comes from our own templates. A
/// heading for one sex keeps `data-sex`, so the filter hides its link too.
pub fn with_toc(html: String, title: &str) -> String {
    let (Some(start), Some(end), Some(slot)) = (
        html.find("<article"),
        html.find("</article>"),
        html.find(SLOT),
    ) else {
        return html;
    };
    if !(start < end && end < slot) {
        return html;
    }
    let mut article = String::with_capacity(end - start + 512);
    let mut items = String::new();
    let mut count = 0;
    let mut rest = &html[start..end];
    while let Some(i) = rest.find("<h2") {
        let Some(open) = rest[i..].find('>').map(|n| i + n) else {
            break;
        };
        let Some(close) = rest[open..].find("</h2>").map(|n| open + n) else {
            break;
        };
        count += 1;
        let tag = &rest[i..open];
        let own = tag
            .split_once(" id=\"")
            .and_then(|(_, t)| t.split_once('"'))
            .map(|(id, _)| id.to_owned());
        article.push_str(&rest[..i]);
        article.push_str(tag);
        let id = own.unwrap_or_else(|| {
            let id = format!("p{count}");
            article.push_str(&format!(" id=\"{id}\""));
            id
        });
        article.push_str(&rest[open..close]);
        let text = &rest[open + 1..close];
        let sex = ["nu", "nam"]
            .iter()
            .find(|s| text.contains(&format!("sex-mark sex-{s}\"")))
            .map(|s| format!(" data-sex=\"{s}\""))
            .unwrap_or_default();
        items.push_str(&format!("<li{sex}><a href=\"#{id}\">{text}</a></li>"));
        rest = &rest[close..];
    }
    let toc = if count < MIN_PARTS {
        String::new()
    } else {
        format!(
            "<nav class=\"toc\" aria-labelledby=\"toc-h\"><p class=\"rail-title\" id=\"toc-h\">{title}</p><ol>{items}</ol></nav>"
        )
    };
    [
        &html[..start],
        &article,
        rest,
        &html[end..slot],
        &toc,
        &html[slot + SLOT.len()..],
    ]
    .concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_the_parts_of_the_article_only() {
        let html = "<h2>Ngoài</h2><article><h2 id=\"co\">Một</h2><p>a</p><h2>Hai</h2>\
            <h2><span class=\"sex-mark sex-nu\">♀</span>Ba</h2><p>cuối</p></article><h2>Nguồn</h2><!--toc-->.";
        let out = with_toc(html.into(), "Trong trang này");
        assert!(out.contains("<a href=\"#co\">Một</a>"));
        assert!(out.contains("<h2 id=\"p2\">Hai</h2>") && out.contains("<a href=\"#p2\">Hai</a>"));
        assert!(out.contains("<li data-sex=\"nu\"><a href=\"#p3\">"));
        assert!(out.contains("<p>cuối</p></article>") && out.ends_with("</nav>."));
        assert!(!out.contains(">Ngoài</a>") && !out.contains(">Nguồn</a>"));
    }

    #[test]
    fn short_pages_have_no_list() {
        let out = with_toc("<article><h2>A</h2></article><!--toc-->".into(), "T");
        assert_eq!(out, "<article><h2 id=\"p1\">A</h2></article>");
    }
}
