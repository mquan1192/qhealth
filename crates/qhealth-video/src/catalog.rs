//! Which video of the channel a file is. The files come with the owner's own
//! names, or with the cut-off titles of a Google Takeout.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use qhealth_content::text::{fold, syllables};

use crate::{captions, csv};

#[derive(Debug, Clone, Default)]
pub struct Entry {
    /// The channel's list and the Takeout may have different titles.
    pub titles: Vec<String>,
    pub seconds: Option<f64>,
    pub description: String,
}

/// Videos by their YouTube id.
pub type Catalog = BTreeMap<String, Entry>;

/// Lengths are rounded by YouTube, and differ a little from the file's.
const SAME_LENGTH: f64 = 3.0;
/// Share of the file name's words found in the title.
const ENOUGH: f64 = 0.6;
/// How far the best title must be ahead of the next.
const AHEAD: f64 = 0.15;

pub fn is_id(s: &str) -> bool {
    s.len() == 11
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// The id in a link, or the text itself when it is one.
pub fn id_of(s: &str) -> Option<&str> {
    let s = s.trim();
    if is_id(s) {
        return Some(s);
    }
    ["youtu.be/", "v=", "/shorts/", "/embed/"]
        .iter()
        .find_map(|mark| s.split_once(mark)?.1.get(..11))
        .filter(|id| is_id(id))
}

/// The first id of each row: enough for a list of videos to run.
pub fn ids(text: &str) -> Vec<String> {
    csv::parse(text)
        .iter()
        .filter_map(|r| r.iter().find_map(|f| id_of(f)))
        .map(str::to_owned)
        .collect()
}

/// Adds the channel's list: any order of columns, with a title (`Tên video`),
/// a length (`10:19`) and a link.
pub fn add_list(cat: &mut Catalog, text: &str) {
    let rows = csv::parse(text);
    let Some(head) = rows.first() else { return };
    let col = |words: &[&str]| {
        head.iter()
            .position(|h| words.iter().any(|w| fold(h).starts_with(w)))
    };
    let (title, length) = (col(&["ten", "title", "mon"]), col(&["do dai", "length"]));
    for r in &rows {
        let Some(id) = r.iter().find_map(|f| id_of(f)) else {
            continue;
        };
        let e = cat.entry(id.to_owned()).or_default();
        if let Some(t) = title.and_then(|i| r.get(i)) {
            e.titles.push(t.trim().to_owned());
        }
        if let Some(s) = length
            .and_then(|i| r.get(i))
            .and_then(|s| captions::clock(s))
        {
            e.seconds = Some(s);
        }
    }
}

/// Adds a Takeout's table of videos; false when the text is another table.
pub fn add_takeout(cat: &mut Catalog, text: &str) -> bool {
    let rows = csv::parse(text);
    let Some(head) = rows.first() else {
        return false;
    };
    let head: Vec<String> = head.iter().map(|h| fold(h)).collect();
    let col = |word: &str| {
        head.iter()
            .position(|h| h.contains(word) && !h.contains("language"))
    };
    let (Some(id), Some(title)) = (col("video id"), col("title")) else {
        return false;
    };
    let (length, about) = (col("duration"), col("description"));
    for r in &rows[1..] {
        let Some(id) = r.get(id).and_then(|s| id_of(s)) else {
            continue;
        };
        let get = |i: Option<usize>| i.and_then(|i| r.get(i)).map_or("", |s| s.trim());
        let e = cat.entry(id.to_owned()).or_default();
        if !get(Some(title)).is_empty() {
            e.titles.push(get(Some(title)).to_owned());
        }
        if let Ok(ms) = get(length).parse::<f64>() {
            e.seconds = Some(ms / 1000.0);
        }
        if !get(about).is_empty() {
            e.description = get(about).to_owned();
        }
    }
    true
}

/// A video file and its length.
#[derive(Debug, Clone)]
pub struct File {
    pub path: PathBuf,
    pub seconds: f64,
}

#[derive(Debug, Default)]
pub struct Matched {
    pub found: BTreeMap<String, File>,
    /// Files without an answer, and why.
    pub open: Vec<(PathBuf, String)>,
}

/// Gives every file its video. `by_hand` has file names and ids.
pub fn match_files(cat: &Catalog, files: Vec<File>, by_hand: &[(String, String)]) -> Matched {
    let mut hand = BTreeMap::new();
    let mut claims: BTreeMap<String, Vec<File>> = BTreeMap::new();
    let mut out = Matched::default();
    for f in files {
        let name = file_name(&f.path);
        let manual = by_hand
            .iter()
            .find(|(n, _)| fold(n.trim()) == fold(&name) || Path::new(n.trim()) == f.path);
        if let Some((_, id)) = manual {
            hand.insert(id.clone(), f);
            continue;
        }
        match guess(cat, &f) {
            Ok(id) => claims.entry(id).or_default().push(f),
            Err(why) => out.open.push((f.path, why)),
        }
    }
    for (id, mut files) in claims {
        if hand.contains_key(&id) {
            let why = format!("video {id} đã ghép bằng tay với file khác");
            out.open
                .extend(files.into_iter().map(|f| (f.path, why.clone())));
        } else if files.len() == 1 {
            out.found.extend(files.pop().map(|f| (id, f)));
        } else {
            let why = format!(
                "{} file cùng khớp video {id}, hãy ghép tay một file",
                files.len()
            );
            out.open
                .extend(files.into_iter().map(|f| (f.path, why.clone())));
        }
    }
    out.found.extend(hand);
    out.open.sort();
    out
}

pub fn file_name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn guess(cat: &Catalog, f: &File) -> Result<String, String> {
    let stem = f
        .path
        .file_stem()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    if let Some(id) = cat.keys().find(|id| stem.contains(id.as_str())) {
        return Ok(id.clone());
    }
    // `Tên món [2Z03XJ3ezzI].webm`, also when the list does not have it.
    if let Some(id) = stem
        .rsplit_once('[')
        .and_then(|(_, r)| r.split_once(']'))
        .map(|(id, _)| id)
        .filter(|id| is_id(id))
    {
        return Ok(id.to_owned());
    }
    let words = words(&stem);
    let mut scored: Vec<(f64, bool, &String, &Entry)> = cat
        .iter()
        .map(|(id, e)| {
            let score = e
                .titles
                .iter()
                .map(|t| share(&words, &self::words(t)))
                .fold(0.0, f64::max);
            let near = e
                .seconds
                .is_some_and(|s| (s - f.seconds).abs() <= SAME_LENGTH);
            (score, near, id, e)
        })
        .collect();
    // Same length first, then the closest title.
    scored.sort_by(|a, b| b.1.cmp(&a.1).then(b.0.total_cmp(&a.0)));
    let second = scored.get(1).filter(|s| s.1).map_or(0.0, |s| s.0);
    if let Some(&(score, true, id, _)) = scored.first()
        && score >= ENOUGH
        && score - second >= AHEAD
    {
        return Ok(id.clone());
    }
    let mut hints: Vec<_> = scored.iter().filter(|s| s.1 || s.0 >= ENOUGH).collect();
    hints.sort_by(|a, b| b.0.total_cmp(&a.0));
    let hints: Vec<String> = hints
        .iter()
        .take(3)
        .map(|(_, near, id, e)| {
            let off = if *near { "" } else { ", độ dài lệch" };
            format!("{id} ({}{off})", e.titles.first().map_or("", |t| t))
        })
        .collect();
    Err(if hints.is_empty() {
        "không có video nào cùng độ dài hay giống tên".into()
    } else {
        format!("chưa chắc, có thể là: {}", hints.join("; "))
    })
}

fn words(s: &str) -> Vec<String> {
    // An underscore stands for a letter that file names cannot have.
    syllables(&s.replace('_', " "))
        .into_iter()
        .map(|w| w.folded)
        .collect()
}

/// Share of the file's words that the title has, in the same order; the last
/// one may be cut off.
fn share(file: &[String], title: &[String]) -> f64 {
    if file.is_empty() {
        return 0.0;
    }
    let mut from = 0;
    let mut same = 0;
    for (i, w) in file.iter().enumerate() {
        let last = i + 1 == file.len();
        if let Some(at) = title[from..]
            .iter()
            .position(|t| t == w || (last && t.starts_with(w.as_str())))
        {
            from += at + 1;
            same += 1;
        }
    }
    same as f64 / file.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog() -> Catalog {
        let mut c = Catalog::new();
        add_list(
            &mut c,
            "\u{feff}Nhóm,Tên video,Độ dài,Link\nx,\"Bò tái chanh, món khai vị\",7:39,https://youtu.be/2Z03XJ3ezzI\nx,Cá kho tộ,10:09,https://youtu.be/yNqTNqbo8VU\nx,Cá kho thơm,10:10,https://www.youtube.com/watch?v=yNqTNqbo8VV\n",
        );
        c
    }

    fn file(name: &str, seconds: f64) -> File {
        File {
            path: name.into(),
            seconds,
        }
    }

    #[test]
    fn takeout_table() {
        let mut c = catalog();
        let t = "Video ID,Approx Duration (ms),Video Description (Original),Video Description (Original) Language,Video Title (Original),Video Title (Original) Language\n2Z03XJ3ezzI,459500,\"Nguyên liệu:\n400ml nước\",vi,Bò tái chanh mới,vi\n";
        assert!(add_takeout(&mut c, t));
        let e = &c["2Z03XJ3ezzI"];
        assert_eq!(e.seconds, Some(459.5));
        assert_eq!(e.description, "Nguyên liệu:\n400ml nước");
        assert_eq!(e.titles.len(), 2);
        assert!(!add_takeout(&mut c, "Tên video,Link\n"));
    }

    #[test]
    fn files_find_their_video() {
        let m = match_files(
            &catalog(),
            vec![
                file("Bo tai chanh_ mon kh.mp4", 460.0),
                file("quay [yNqTNqbo8VU].mov", 1.0),
                file("Cá kho.mp4", 609.0),
                file("IMG_1234.mov", 50.0),
            ],
            &[("img_1234.MOV".into(), "yNqTNqbo8VV".into())],
        );
        assert_eq!(m.found.len(), 3);
        assert_eq!(m.found["2Z03XJ3ezzI"].seconds, 460.0);
        assert_eq!(m.found["yNqTNqbo8VV"].seconds, 50.0);
        // Two videos named "cá kho…" with the same length: ask.
        assert_eq!(m.open.len(), 1);
        assert!(m.open[0].1.contains("yNqTNqbo8VU"), "{}", m.open[0].1);
    }

    #[test]
    fn a_name_alone_or_two_files_are_not_enough() {
        let m = match_files(
            &catalog(),
            vec![
                file("Bò tái chanh.mp4", 300.0),
                file("a/Bò tái chanh.mp4", 459.0),
                file("b/Bò tái chanh.mp4", 459.0),
            ],
            &[],
        );
        assert!(m.found.is_empty());
        assert_eq!(m.open.len(), 3);
    }

    #[test]
    fn an_id_in_brackets_needs_no_list() {
        let f = file("Gỏi tôm [keVr9TrwY1Q].f398.mp4", 548.0);
        let m = match_files(&Catalog::new(), vec![f], &[]);
        assert!(m.found.contains_key("keVr9TrwY1Q"));
        let m = match_files(&Catalog::new(), vec![file("Gỏi [2026].mp4", 5.0)], &[]);
        assert_eq!(m.open.len(), 1);
    }

    #[test]
    fn ids_of_links() {
        assert_eq!(
            id_of("https://youtu.be/AE8Wrx-16BY?t=3"),
            Some("AE8Wrx-16BY")
        );
        assert_eq!(id_of("Cháo sườn"), None);
        assert_eq!(
            ids("Món,Link\nLẩu,https://youtu.be/e-10wzYcI-I\n"),
            ["e-10wzYcI-I"]
        );
    }
}
