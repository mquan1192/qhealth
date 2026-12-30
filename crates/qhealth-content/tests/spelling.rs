//! One spelling for one thing (`docs/brief/07-WORDS.md`).

use std::path::{Path, PathBuf};

/// Spellings the site does not use, and what it writes instead.
const AVOID: &[(&str, &str)] = &[
    ("vi rút", "virus"),
    ("vi-rút", "virus"),
    ("axit", "acid"),
    ("gout", "gút"),
    ("type 1", "típ 1"),
    ("type 2", "típ 2"),
    ("tuýp 1", "típ 1"),
    ("tuýp 2", "típ 2"),
    ("týp", "típ"),
    ("vaccine", "vắc xin"),
    ("vắc-xin", "vắc xin"),
];

/// Fields that hold search words, names of files or other people's words.
const SKIP: &[&str] = &[
    "aliases", "keywords", "refs", "ref", "slug", "kind", "url", "id", "title_en", "name_en",
];

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        if p.is_dir() {
            if name != "i18n" && name != "sources" {
                files(&p, out);
            }
        } else if matches!(
            p.extension().and_then(|e| e.to_str()),
            Some("toml" | "md" | "html")
        ) && !matches!(name.as_str(), "videos.toml" | "sources.toml" | "qlaw.toml")
        {
            out.push(p);
        }
    }
}

/// `text` without what stands between “ and ”: other people's words.
fn unquoted(text: &str) -> String {
    let mut depth = 0;
    text.chars()
        .filter(|c| {
            match c {
                '“' => depth += 1,
                '”' => depth -= 1,
                _ => {}
            }
            depth <= 0
        })
        .collect()
}

fn whole_word(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(at, _)| {
        let edge = |c: Option<char>| !c.is_some_and(|c| c.is_alphanumeric() || c == '-');
        edge(text[..at].chars().next_back()) && edge(text[at + word.len()..].chars().next())
    })
}

/// A word that ends in "oá", "uỷ"…: the mark belongs on the first vowel.
fn late_tone(text: &str) -> Option<String> {
    text.split(|c: char| !c.is_alphabetic()).find_map(|w| {
        let l: Vec<char> = w.to_lowercase().chars().collect();
        let [.., a, b] = l.as_slice() else {
            return None;
        };
        let late = (*a == 'o' && "àáảãạèéẻẽẹ".contains(*b)) || (*a == 'u' && "ỳýỷỹỵ".contains(*b));
        let q = l.len() > 2 && l[l.len() - 3] == 'q';
        (late && !q).then(|| w.to_owned())
    })
}

fn wrong(line: &str) -> Option<String> {
    let line = unquoted(line);
    if let Some(w) = late_tone(&line) {
        return Some(format!("{w:?}: put the tone mark on the first vowel"));
    }
    let lower = line.to_lowercase();
    AVOID
        .iter()
        .find(|(bad, _)| whole_word(&lower, bad))
        .map(|(bad, good)| format!("{bad:?}: write {good:?}"))
}

#[test]
fn the_rules_find_what_they_should() {
    for bad in [
        "khoá mục",
        "sức khoẻ",
        "tuỳ",
        "thuỷ đậu",
        "Axit uric",
        "vi rút cúm",
    ] {
        assert!(wrong(bad).is_some(), "{bad}");
    }
    for good in [
        "khóa",
        "quý",
        "quỳ",
        "hoàn toàn",
        "thoái hóa",
        "luýt",
        "acid",
        "một “axit” trích dẫn",
    ] {
        assert_eq!(wrong(good), None, "{good}");
    }
}

#[test]
fn one_spelling_for_one_thing() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut all = Vec::new();
    files(&root.join("content"), &mut all);
    files(&root.join("web/templates"), &mut all);
    assert!(all.len() > 30, "only {} files read", all.len());
    let mut found = Vec::new();
    for path in all {
        let text = std::fs::read_to_string(&path).unwrap();
        for (n, line) in text.lines().enumerate() {
            let field = line.split('=').next().unwrap_or("").trim();
            if SKIP.contains(&field) {
                continue;
            }
            if let Some(why) = wrong(line) {
                found.push(format!("{}:{}: {why}", path.display(), n + 1));
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}
