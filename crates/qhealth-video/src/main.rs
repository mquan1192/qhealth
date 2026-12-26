//! `qvideo`: reads cooking videos on the owner's computer, so that writing a
//! recipe takes a page of text and one picture instead of a whole video. It
//! only reads files that are already there; it downloads nothing.

#![forbid(unsafe_code)]

mod captions;
mod catalog;
mod config;
mod csv;
mod ingredients;
mod media;
mod sheet;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use catalog::{Catalog, File, Matched, file_name};
use config::{Config, files_under};
use qhealth_content::Library;
use serde::{Deserialize, Serialize};

const HELP: &str = "\
qvideo: đọc video nấu ăn có sẵn trên máy, ra lời thoại, ảnh từng bước, nguyên liệu.

  qvideo tao                      tạo file cấu hình qvideo.toml
  qvideo kiem                     kiểm công cụ, thư mục, danh sách
  qvideo ghep                     xem file nào là video nào, file nào chưa ghép được
  qvideo chay [--chi <CSV|mã,mã>] [--lam-lai]
                                  xử lý; chạy lại thì làm tiếp phần còn thiếu
  qvideo tach-lai                 đọc lại nguyên liệu từ mô tả đã lưu, không đụng video
  qvideo xem <mã> <từ>-<đến>      ảnh ghép của một đoạn, ví dụ 60-120
  qvideo cat <mã> <slug> <tên>=<giây> ...
                                  cắt ảnh cho trang món, ví dụ xong=436 b1=46

Thêm --cau-hinh <file> nếu qvideo.toml ở chỗ khác. Giây viết 436 hay 7:16 đều được.";

/// Endings of video files.
const VIDEO: [&str; 9] = [
    "mp4", "mov", "mkv", "webm", "avi", "m4v", "mts", "wmv", "mpg",
];
/// Said when a description has no list of ingredients.
const NO_LIST: &str = "mô tả không có danh sách nguyên liệu";
/// Frames on one sheet.
const SHEET: usize = 42;
/// Fewer words a minute: the video is shown rather than told.
const FEW_WORDS: f64 = 15.0;

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("Lỗi: {e}");
            ExitCode::from(2)
        }
    }
}

/// Takes `--name value` out of the arguments.
fn option(args: &mut Vec<String>, name: &str) -> Result<Option<String>, String> {
    let Some(at) = args.iter().position(|a| a == name) else {
        return Ok(None);
    };
    args.remove(at);
    if at < args.len() {
        Ok(Some(args.remove(at)))
    } else {
        Err(format!("{name} cần một giá trị"))
    }
}

/// True when all went well.
fn run(mut args: Vec<String>) -> Result<bool, String> {
    let path = option(&mut args, "--cau-hinh")?;
    let only = option(&mut args, "--chi")?;
    let again = args.iter().position(|a| a == "--lam-lai");
    if let Some(i) = again {
        args.remove(i);
    }
    let file = PathBuf::from(path.as_deref().unwrap_or("qvideo.toml"));
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words[..] {
        ["tao"] => create(&file),
        ["kiem"] => check(&Config::load(&file)?),
        ["ghep"] => show_matches(&Config::load(&file)?),
        ["chay"] => process(&Config::load(&file)?, only.as_deref(), again.is_some()),
        ["tach-lai"] => read_again(&config_or_here(&file, path.is_some())?),
        ["xem", id, range] => look(&config_or_here(&file, path.is_some())?, id, range),
        ["cat", id, slug, ref cuts @ ..] if !cuts.is_empty() => {
            cut(&config_or_here(&file, path.is_some())?, id, slug, cuts)
        }
        ["--version" | "-V"] => {
            println!("qvideo {}", env!("CARGO_PKG_VERSION"));
            Ok(true)
        }
        [] | ["--help" | "-h" | "help"] => {
            println!("{HELP}");
            Ok(true)
        }
        _ => Err(format!("không hiểu lệnh.\n\n{HELP}")),
    }
}

/// `xem` and `cat` also work where only the results are, without the config:
/// they need FFmpeg and `ket-qua/` in the current folder.
fn config_or_here(file: &Path, named: bool) -> Result<Config, String> {
    if named || file.exists() {
        return Config::load(file);
    }
    let mut c = Config::default();
    c.ket_qua = std::path::absolute(&c.ket_qua).map_err(|e| e.to_string())?;
    Ok(c)
}

fn create(file: &Path) -> Result<bool, String> {
    if file.exists() {
        return Err(format!("{} đã có, không ghi đè", file.display()));
    }
    media::write(file, config::TEMPLATE)?;
    println!(
        "Đã tạo {}. Mở ra xem lại đường dẫn, rồi chạy `qvideo kiem`.",
        file.display()
    );
    Ok(true)
}

fn check(c: &Config) -> Result<bool, String> {
    let mut good = true;
    let mut say = |ok: bool, needed: bool, text: String| {
        let mark = match (ok, needed) {
            (true, _) => "OK   ",
            (false, true) => "THIẾU",
            (false, false) => "chú ý",
        };
        good &= ok || !needed;
        println!("{mark}  {text}");
    };
    let first = |s: String| s.lines().next().unwrap_or("").to_owned();
    for (program, need) in [(c.ffmpeg(), true), (c.ffprobe(), true)] {
        match media::version(&program, "-version") {
            Ok(v) => say(true, need, first(v)),
            Err(e) => say(false, need, e),
        }
    }
    match media::version(&c.ffmpeg(), "-encoders") {
        Ok(v) => {
            for e in ["libx264", "libwebp"] {
                let ok = v.contains(e);
                say(
                    ok,
                    true,
                    format!("FFmpeg có bộ nén {e}{}", if ok { "" } else { ": không" }),
                );
            }
        }
        Err(e) => say(false, true, e),
    }
    match media::version(&c.whisper(), "-h") {
        Ok(help) => {
            say(true, false, format!("Whisper: {}", c.whisper().display()));
            for o in ["-osrt", "-mc"] {
                if !help.contains(o) {
                    say(
                        false,
                        false,
                        format!("bản Whisper này không ghi tùy chọn {o}, nghe có thể lỗi"),
                    );
                }
            }
        }
        Err(e) => say(
            false,
            false,
            format!("{e}. Video không kèm phụ đề sẽ không có lời thoại"),
        ),
    }
    match &c.mo_hinh {
        Some(m) if m.is_file() => say(true, false, format!("mô hình: {}", m.display())),
        Some(m) => say(false, false, format!("không thấy mô hình {}", m.display())),
        None => say(
            false,
            false,
            "chưa có mô hình Whisper (file ggml-*.bin)".into(),
        ),
    }
    if c.vad.is_none() {
        say(
            false,
            false,
            "chưa có mô hình VAD: Whisper dễ bịa câu ở đoạn chỉ có nhạc".into(),
        );
    }
    match media::card() {
        // Without the serial number that follows the name.
        Some(name) => {
            say(
                true,
                false,
                name.split(" (").next().unwrap_or("").to_owned(),
            );
            if c.card {
                let ok = media::version(&c.ffmpeg(), "-encoders")
                    .is_ok_and(|v| v.contains("h264_nvenc"));
                say(
                    ok,
                    false,
                    format!(
                        "FFmpeg dùng card để nén: {}",
                        if ok { "có" } else { "không, sẽ dùng CPU" }
                    ),
                );
            }
        }
        None => say(
            false,
            false,
            "không thấy card NVIDIA, Whisper sẽ chạy bằng CPU, chậm hơn nhiều".into(),
        ),
    }
    let (cat, takeout) = catalog(c)?;
    say(
        !cat.is_empty(),
        true,
        format!("danh sách: {} video", cat.len()),
    );
    say(
        takeout > 0,
        false,
        format!(
            "{takeout} bảng CSV của Takeout (chỗ có mô tả video) trong {}",
            c.video.display()
        ),
    );
    let n = videos(c).len();
    say(
        n > 0,
        true,
        format!("{n} file video trong {}", c.video.display()),
    );
    println!(
        "{}",
        if good {
            "\nChạy được."
        } else {
            "\nChưa chạy được, xem dòng THIẾU."
        }
    );
    Ok(good)
}

/// The channel's list with the Takeout tables of the video folder, and how
/// many tables there were.
fn catalog(c: &Config) -> Result<(Catalog, usize), String> {
    let mut cat = Catalog::new();
    match std::fs::read_to_string(&c.danh_sach) {
        Ok(t) => catalog::add_list(&mut cat, &t),
        Err(e) => return Err(format!("không đọc được {}: {e}", c.danh_sach.display())),
    }
    let tables = files_under(&c.video)
        .iter()
        .filter(|p| ending(p) == "csv")
        .filter_map(|p| std::fs::read(p).ok())
        .filter(|t| catalog::add_takeout(&mut cat, &String::from_utf8_lossy(t)))
        .count();
    Ok((cat, tables))
}

fn ending(p: &Path) -> String {
    p.extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default()
}

fn videos(c: &Config) -> Vec<PathBuf> {
    let mut files = files_under(&c.video);
    files.retain(|p| VIDEO.contains(&ending(p).as_str()));
    files
}

fn matches(c: &Config, cat: &Catalog) -> Result<Matched, String> {
    let by_hand: Vec<(String, String)> = match std::fs::read_to_string(&c.ghep_tay) {
        Ok(t) => csv::parse(&t)
            .into_iter()
            .filter_map(|r| Some((r.first()?.clone(), catalog::id_of(r.get(1)?)?.to_owned())))
            .collect(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(format!("không đọc được {}: {e}", c.ghep_tay.display())),
    };
    let mut files = Vec::new();
    let mut broken = Vec::new();
    for path in videos(c) {
        match media::probe(c, &path) {
            Ok(p) => files.push(File {
                path,
                seconds: p.seconds,
            }),
            Err(e) => broken.push((path, e)),
        }
    }
    let mut m = catalog::match_files(cat, files, &by_hand);
    m.open.extend(broken);
    // For a person to complete: the right id goes in the second column of
    // `ghep-tay.csv`.
    let mut report = csv::line(&["File", "Mã video", "Tên video", "Ghi chú"]);
    for (id, f) in &m.found {
        let title = cat.get(id).and_then(|e| e.titles.first()).map_or("", |t| t);
        report += &csv::line(&[&file_name(&f.path), id, title, ""]);
    }
    for (path, why) in &m.open {
        report += &csv::line(&[&file_name(path), "", "", why]);
    }
    make_dir(&c.ket_qua)?;
    // With a BOM, Excel reads the Vietnamese.
    media::write(
        &c.ket_qua.join("ghep-file.csv"),
        &format!("\u{feff}{report}"),
    )?;
    Ok(m)
}

fn make_dir(d: &Path) -> Result<(), String> {
    std::fs::create_dir_all(d).map_err(|e| format!("không tạo được {}: {e}", d.display()))
}

fn show_open(c: &Config, m: &Matched) {
    if m.open.is_empty() {
        return;
    }
    println!("\nChưa ghép được {} file:", m.open.len());
    for (path, why) in &m.open {
        println!("  {}: {why}", file_name(path));
    }
    println!(
        "Ghi \"tên file,mã video\" vào {} rồi chạy lại.",
        c.ghep_tay.display()
    );
}

fn show_matches(c: &Config) -> Result<bool, String> {
    let (cat, _) = catalog(c)?;
    let m = matches(c, &cat)?;
    println!(
        "Đã ghép {} file, xem ghep-file.csv trong {}.",
        m.found.len(),
        c.ket_qua.display()
    );
    show_open(c, &m);
    Ok(m.open.is_empty())
}

/// `thong-tin.json` of a result: what the text files do not say.
#[derive(Debug, Serialize, Deserialize)]
struct Info {
    id: String,
    title: String,
    link: String,
    seconds: f64,
    file: PathBuf,
    bytes: u64,
    /// Where the words come from.
    speech: String,
    words: usize,
    /// Ingredients read, and how many of them have grams.
    items: usize,
    with_grams: usize,
    sheets: usize,
    /// A rough guess at what reading the folder costs.
    tokens: usize,
    notes: Vec<String>,
}

fn process(c: &Config, only: Option<&str>, again: bool) -> Result<bool, String> {
    let wanted = match only {
        None => None,
        Some(s) if Path::new(s).is_file() => Some(catalog::ids(
            &std::fs::read_to_string(s).map_err(|e| format!("không đọc được {s}: {e}"))?,
        )),
        Some(s) => Some(
            s.split(',')
                .map(|i| catalog::id_of(i).map(str::to_owned))
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| format!("{s} không phải file có sẵn, cũng không phải mã video"))?,
        ),
    };
    let mut c = c.clone();
    c.card = c.card && media::card().is_some();
    let c = &c;
    let (cat, _) = catalog(c)?;
    let lib = Library::load().map_err(|e| e.join("\n"))?;
    let m = matches(c, &cat)?;
    let todo: Vec<_> = m
        .found
        .iter()
        .filter(|(id, _)| wanted.as_ref().is_none_or(|w| w.contains(id)))
        .collect();
    let around = files_under(&c.video);
    let mut failures = Vec::new();
    for (n, (id, f)) in todo.iter().enumerate() {
        let mut entry = cat.get(*id).cloned().unwrap_or_default();
        if entry.titles.is_empty() {
            let name = file_name(&f.path);
            entry
                .titles
                .push(name.split(" [").next().unwrap_or("").to_owned());
        }
        println!(
            "[{}/{}] {id} {}",
            n + 1,
            todo.len(),
            entry.titles.first().map_or("", |t| t)
        );
        match one(c, &lib, id, f, &entry, &around, again) {
            Ok(i) => {
                println!(
                    "      {} từ lời thoại, {}/{} nguyên liệu có gam, {} ảnh ghép",
                    i.words, i.with_grams, i.items, i.sheets
                );
                for n in &i.notes {
                    println!("      chú ý: {n}");
                }
            }
            Err(e) => {
                println!("      LỖI: {e}");
                failures.push(id);
            }
        }
        summary(c)?;
    }
    println!(
        "\nXong {} video, lỗi {}.",
        todo.len() - failures.len(),
        failures.len()
    );
    let absent: Vec<&String> = wanted
        .iter()
        .flatten()
        .filter(|id| !m.found.contains_key(*id))
        .collect();
    for id in &absent {
        println!("Chưa có file cho video {id}.");
    }
    show_open(c, &m);
    Ok(failures.is_empty() && absent.is_empty())
}

/// Makes the folder of one video. The slow parts (small copy, speech) are
/// kept from the last run while the video file is the same; the rest is
/// written again, so new captions or descriptions are picked up.
fn one(
    c: &Config,
    lib: &Library,
    id: &str,
    f: &File,
    entry: &catalog::Entry,
    around: &[PathBuf],
    again: bool,
) -> Result<Info, String> {
    let dir = c.ket_qua.join(id);
    let raw = dir.join("goc");
    make_dir(&raw)?;
    let bytes = std::fs::metadata(&f.path).map_err(|e| e.to_string())?.len();
    let small = dir.join("video.mp4");
    let sound = raw.join("am-thanh.wav");
    let heard = raw.join("whisper.srt");
    // Marks which video file the kept parts come from.
    let mark = raw.join("nguon.txt");
    let source = format!("{bytes} {:.3}", f.seconds);
    if again || std::fs::read_to_string(&mark).is_ok_and(|old| old != source) {
        for p in [&mark, &small, &sound, &heard] {
            remove(p)?;
        }
    }
    media::write(&mark, &source)?;

    let mut notes = Vec::new();
    let mut captions = beside(around, id, &f.path, |n| {
        n.ends_with(".srt") || n.ends_with(".vtt") || n.ends_with("phu-de.txt")
    });
    // Vietnamese first when there are several.
    captions.sort_by_key(|p| !file_name(p).to_ascii_lowercase().contains(".vi"));
    let media::Probe { audio, turned, .. } = media::probe(c, &f.path)?;
    let can_listen = c.mo_hinh.is_some() && media::version(&c.whisper(), "-h").is_ok();
    let listen = captions.is_empty() && audio && can_listen && !heard.exists();
    if !small.exists() || (listen && !sound.exists()) {
        let clock = Instant::now();
        let way = media::split(
            c,
            &f.path,
            &small,
            listen.then_some(sound.as_path()),
            turned,
        )?;
        println!(
            "      bản nhỏ: {:.1} giây, {}",
            clock.elapsed().as_secs_f64(),
            way.label()
        );
        if c.card && way == media::Way::Processor {
            notes.push("FFmpeg không dùng được card, đã làm bằng CPU".into());
        }
    }
    if listen {
        let clock = Instant::now();
        let card = media::listen(c, &sound, &heard)?;
        println!(
            "      Whisper: {:.1} giây, {}",
            clock.elapsed().as_secs_f64(),
            if card { "card" } else { "CPU" }
        );
        if c.card && !card {
            notes.push("Whisper không dùng card, xem goc/whisper.log".into());
        }
    }
    remove(&sound)?;

    let (speech, from) = if let Some(p) = captions.first() {
        (Some(p.clone()), format!("phụ đề {}", file_name(p)))
    } else if heard.exists() {
        (
            Some(heard),
            "Whisper nghe, tên riêng và con số có thể sai".into(),
        )
    } else if !audio {
        (None, "video không có tiếng".into())
    } else {
        notes.push("chưa có lời thoại: thiếu Whisper hoặc mô hình".into());
        (None, "chưa có".into())
    };
    let lines = match &speech {
        Some(p) => captions::sentences(&captions::parse(&read(p)?)),
        None => Vec::new(),
    };
    let said = captions::render(&lines);
    let words = lines
        .iter()
        .map(|l| l.text.split_whitespace().count())
        .sum();
    media::write(&dir.join("phu-de.txt"), &format!("# Nguồn: {from}\n{said}"))?;

    let about = beside(around, id, &f.path, |n| {
        (n.ends_with(".txt") && !n.ends_with("phu-de.txt")) || n.ends_with(".description")
    });
    let description = match about.first() {
        Some(p) => read(p)?,
        None => entry.description.clone(),
    };
    if description.is_empty() {
        notes.push("chưa có mô tả video, nên không có nguyên liệu theo gam".into());
    }
    let list = ingredients::parse(&description);
    if !description.is_empty() && list.parts.is_empty() {
        notes.push(NO_LIST.into());
    }
    let short = ingredients::render_text(&description);
    let table = ingredients::render_toml(lib, &list);
    media::write(&raw.join("mo-ta-day-du.txt"), &description)?;
    media::write(&dir.join("mo-ta.txt"), &short)?;
    media::write(&dir.join("nguyen-lieu.toml"), &table)?;

    // A video without words needs twice the pictures.
    let quiet = (words as f64) < FEW_WORDS * f.seconds / 60.0;
    let sheets = 1 + usize::from(quiet);
    if quiet && speech.is_some() {
        notes.push("ít lời nói, nên có hai ảnh ghép".into());
    }
    let frames = media::frames(c, &small, 0.0, f.seconds, SHEET * sheets)?;
    let mut tokens = (short.len() + said.len() + table.len()).div_ceil(3);
    remove(&dir.join("tong-hop-2.webp"))?;
    let mut made = 0;
    for (i, half) in frames.chunks(SHEET).enumerate() {
        let name = if i == 0 {
            "tong-hop.webp"
        } else {
            "tong-hop-2.webp"
        };
        let (w, h) = media::save_sheet(c, half, &dir.join(name))?;
        tokens += w * h / 750;
        made += 1;
    }

    let info = Info {
        id: id.into(),
        title: entry.titles.first().cloned().unwrap_or_default(),
        link: format!("https://youtu.be/{id}"),
        seconds: f.seconds,
        file: f.path.clone(),
        bytes,
        speech: from,
        words,
        items: list.items().count(),
        with_grams: list.items().filter(|i| i.g.is_some()).count(),
        sheets: made,
        tokens,
        notes,
    };
    let text = serde_json::to_string_pretty(&info).map_err(|e| e.to_string())?;
    media::write(&dir.join("thong-tin.json"), &text)?;
    Ok(info)
}

fn read(p: &Path) -> Result<String, String> {
    std::fs::read(p)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .map_err(|e| format!("không đọc được {}: {e}", p.display()))
}

fn remove(p: &Path) -> Result<(), String> {
    match std::fs::remove_file(p) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(format!("không xóa được {}: {e}", p.display()))
        }
        _ => Ok(()),
    }
}

/// Files that belong to a video: the same name with another ending in the
/// same folder, or the video's id in the name.
fn beside(all: &[PathBuf], id: &str, video: &Path, ok: impl Fn(&str) -> bool) -> Vec<PathBuf> {
    let stem = video
        .file_stem()
        .map(|s| format!("{}.", s.to_string_lossy()))
        .unwrap_or_default();
    all.iter()
        .filter(|p| {
            let n = file_name(p);
            ok(&n.to_lowercase())
                && (n.contains(id) || (p.parent() == video.parent() && n.starts_with(&stem)))
        })
        .cloned()
        .collect()
}

/// `tong-ket.csv`: a row for every result, from this run or an earlier one.
fn summary(c: &Config) -> Result<(), String> {
    let mut out = String::from("\u{feff}");
    out += &csv::line(&[
        "Mã video",
        "Tên video",
        "Phút",
        "Từ lời thoại",
        "Nguyên liệu",
        "Có gam",
        "Token đọc (ước lượng)",
        "Lời thoại từ",
        "Chú ý",
    ]);
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(&c.ket_qua)
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|e| e.path().join("thong-tin.json"))
        .collect();
    dirs.sort();
    for p in dirs {
        let Some(i) = std::fs::read(p)
            .ok()
            .and_then(|b| serde_json::from_slice::<Info>(&b).ok())
        else {
            continue;
        };
        out += &csv::line(&[
            i.id,
            i.title,
            format!("{:.1}", i.seconds / 60.0),
            i.words.to_string(),
            i.items.to_string(),
            i.with_grams.to_string(),
            i.tokens.to_string(),
            i.speech,
            i.notes.join("; "),
        ]);
    }
    media::write(&c.ket_qua.join("tong-ket.csv"), &out)
}

/// Reads the ingredients again from the descriptions kept with the results,
/// after a change in how they are read.
fn read_again(c: &Config) -> Result<bool, String> {
    let libs = Library::load_all().map_err(|e| e.join("\n"))?;
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(&c.ket_qua)
        .map_err(|e| format!("không đọc được {}: {e}", c.ket_qua.display()))?
        .flatten()
        .map(|e| e.path())
        .filter(|d| d.join("goc").join("mo-ta-day-du.txt").is_file())
        .collect();
    dirs.sort();
    let mut changed = 0;
    for dir in &dirs {
        let description = read(&dir.join("goc").join("mo-ta-day-du.txt"))?;
        let list = ingredients::parse(&description);
        let table = ingredients::render_toml(&libs[0], &list);
        let old = read(&dir.join("nguyen-lieu.toml")).unwrap_or_default();
        if old == table {
            continue;
        }
        media::write(
            &dir.join("mo-ta.txt"),
            &ingredients::render_text(&description),
        )?;
        media::write(&dir.join("nguyen-lieu.toml"), &table)?;
        let path = dir.join("thong-tin.json");
        let mut before = 0;
        if let Some(mut i) = read(&path)
            .ok()
            .and_then(|t| serde_json::from_str::<Info>(&t).ok())
        {
            before = i.items;
            i.items = list.items().count();
            i.with_grams = list.items().filter(|x| x.g.is_some()).count();
            if i.items > 0 {
                i.notes.retain(|n| n != NO_LIST);
            }
            let text = serde_json::to_string_pretty(&i).map_err(|e| e.to_string())?;
            media::write(&path, &text)?;
        }
        changed += 1;
        println!(
            "{}: {before} → {} nguyên liệu",
            file_name(dir),
            list.items().count()
        );
    }
    summary(c)?;
    println!("Đọc lại {} mô tả, {changed} món có thay đổi.", dirs.len());
    Ok(true)
}

/// The folder of a video that has been processed.
fn result_dir(c: &Config, id: &str) -> Result<PathBuf, String> {
    if !catalog::is_id(id) {
        return Err(format!("{id} không phải mã video YouTube (11 ký tự)"));
    }
    let dir = c.ket_qua.join(id);
    if dir.join("video.mp4").is_file() {
        Ok(dir)
    } else {
        Err(format!(
            "chưa có kết quả của {id} trong {}",
            c.ket_qua.display()
        ))
    }
}

fn look(c: &Config, id: &str, range: &str) -> Result<bool, String> {
    let dir = result_dir(c, id)?;
    let (from, to) = range
        .split_once('-')
        .and_then(|(a, b)| Some((captions::clock(a)?, captions::clock(b)?)))
        .filter(|(a, b)| a < b)
        .ok_or("đoạn cần xem viết như 60-120 hoặc 1:00-2:00")?;
    let frames = media::frames(c, &dir.join("video.mp4"), from, to, SHEET)?;
    let path = dir.join(format!("xem-{from:.0}-{to:.0}.webp"));
    media::save_sheet(c, &frames, &path)?;
    println!("{}", path.display());
    Ok(true)
}

fn cut(c: &Config, id: &str, slug: &str, cuts: &[&str]) -> Result<bool, String> {
    let dir = result_dir(c, id)?;
    let plain = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    if !plain(slug) {
        return Err(format!(
            "slug {slug} chỉ được có chữ thường không dấu, số và gạch nối"
        ));
    }
    let cuts = cuts
        .iter()
        .map(|a| {
            a.split_once('=')
                .filter(|(n, _)| plain(n) && !["nho", "soat"].contains(n))
                .and_then(|(n, s)| Some((n, captions::clock(s)?)))
                .ok_or_else(|| format!("{a} phải viết như b1=46 (tên nho và soat dành cho máy)"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    // The video itself when it is still there, the small copy elsewhere.
    let small = dir.join("video.mp4");
    let file = read(&dir.join("thong-tin.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<Info>(&t).ok())
        .filter(|i| std::fs::metadata(&i.file).is_ok_and(|m| m.len() == i.bytes))
        .map_or(small, |i| i.file);
    let out = dir.join("anh");
    make_dir(&out)?;
    let mut frames = Vec::new();
    for (name, second) in cuts {
        let path = out.join(format!("{slug}-{name}.webp"));
        frames.push(media::picture(c, &file, second, (800, 450, 76), &path)?);
        println!("{}", path.display());
        if name == "xong" {
            let path = out.join(format!("{slug}-nho.webp"));
            media::picture(c, &file, second, (480, 270, 70), &path)?;
            println!("{}", path.display());
        }
    }
    let path = out.join(format!("{slug}-soat.webp"));
    media::save_sheet(c, &frames, &path)?;
    println!("{} (ảnh ghép để soát, không đưa lên trang)", path.display());
    Ok(true)
}
