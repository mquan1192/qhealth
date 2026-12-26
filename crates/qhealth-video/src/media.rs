//! The programs outside: FFmpeg for pictures and sound, whisper.cpp for
//! speech. Each output is written beside its place and moved there when it
//! is whole, so a stopped run never leaves half a file that looks done.

use std::ffi::{OsStr, OsString};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::config::Config;
use crate::sheet::{self, FRAME_BYTES, FRAME_H, FRAME_W, Frame, Picker};

/// Frames a second of the small copy.
const FPS: u32 = 30;

pub struct Probe {
    pub seconds: f64,
    pub audio: bool,
    /// Stored on its side with a note to turn it, as phones do.
    pub turned: bool,
}

/// Runs a program; the error has the end of what it said.
fn run(program: &Path, args: &[OsString], dir: Option<&Path>) -> Result<Vec<u8>, String> {
    let mut c = Command::new(program);
    c.args(args).stdin(Stdio::null());
    if let Some(d) = dir {
        c.current_dir(d);
    }
    let out = c.output().map_err(|e| missing(program, &e))?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(failed(program, &out.stderr))
    }
}

fn missing(program: &Path, e: &std::io::Error) -> String {
    format!("không chạy được {}: {e}", program.display())
}

fn failed(program: &Path, stderr: &[u8]) -> String {
    let text = String::from_utf8_lossy(stderr);
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    let tail = lines[lines.len().saturating_sub(3)..].join(" | ");
    format!("{} báo lỗi: {tail}", program.display())
}

/// Arguments from texts and paths.
macro_rules! args {
    ($($a:expr),* $(,)?) => { vec![$(OsString::from($a)),*] };
}

fn part_of(path: &Path) -> PathBuf {
    let mut name = OsString::from("dang-lam-");
    name.push(path.file_name().unwrap_or(OsStr::new("x")));
    path.with_file_name(name)
}

/// Puts a finished file in its place.
fn settle(part: &Path, path: &Path) -> Result<(), String> {
    if std::fs::metadata(part).map_or(0, |m| m.len()) == 0 {
        return Err(format!("{} không có nội dung", path.display()));
    }
    std::fs::rename(part, path).map_err(|e| format!("không ghi được {}: {e}", path.display()))
}

/// Writes a text file whole.
pub fn write(path: &Path, text: &str) -> Result<(), String> {
    let part = part_of(path);
    std::fs::write(&part, text)
        .and_then(|()| std::fs::rename(&part, path))
        .map_err(|e| format!("không ghi được {}: {e}", path.display()))
}

pub fn version(program: &Path, arg: &str) -> Result<String, String> {
    let out = Command::new(program)
        .arg(arg)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| missing(program, &e))?;
    // whisper-cli prints its help to either stream.
    let mut all = out.stdout;
    all.extend(out.stderr);
    Ok(String::from_utf8_lossy(&all).into_owned())
}

/// The first NVIDIA card, by name.
pub fn card() -> Option<String> {
    let list = version(Path::new("nvidia-smi"), "-L").ok()?;
    list.lines()
        .find(|l| l.starts_with("GPU"))
        .map(str::to_owned)
}

pub fn probe(c: &Config, file: &Path) -> Result<Probe, String> {
    let a = args![
        "-v",
        "error",
        "-of",
        "json",
        "-show_entries",
        "format=duration:stream=codec_type:stream_side_data=rotation",
        file,
    ];
    let out = run(&c.ffprobe(), &a, None)?;
    let v: serde_json::Value = serde_json::from_slice(&out).map_err(|e| e.to_string())?;
    let has = |kind: &str| {
        v["streams"]
            .as_array()
            .is_some_and(|s| s.iter().any(|s| s["codec_type"] == kind))
    };
    let seconds = v["format"]["duration"]
        .as_str()
        .and_then(|s| s.parse::<f64>().ok())
        .filter(|s| s.is_finite() && *s > 0.0);
    match seconds {
        Some(seconds) if has("video") => Ok(Probe {
            seconds,
            audio: has("audio"),
            turned: v["streams"].as_array().is_some_and(|s| {
                s.iter()
                    .flat_map(|s| s["side_data_list"].as_array().into_iter().flatten())
                    .filter_map(|d| d["rotation"].as_f64())
                    .any(|r| r % 180.0 != 0.0)
            }),
        }),
        _ => Err("không phải file video, hoặc file hỏng".into()),
    }
}

/// Who made the small copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// The card reads, scales and compresses.
    Card,
    /// The card reads and compresses, the processor scales.
    Shared,
    Processor,
}

impl Way {
    pub fn label(self) -> &'static str {
        match self {
            Self::Card => "card đọc, thu nhỏ và nén",
            Self::Shared => "card đọc và nén, CPU thu nhỏ",
            Self::Processor => "CPU",
        }
    }
}

/// One reading of the big file makes both the small copy (800 × 450, 30
/// frames a second, no sound) and the sound for Whisper.
pub fn split(
    c: &Config,
    file: &Path,
    small: &Path,
    sound: Option<&Path>,
    turned: bool,
) -> Result<Way, String> {
    let small_part = part_of(small);
    let sound_part = sound.map(part_of);
    let make = |way: Way| {
        // Only the scaling differs: on the card, or in memory.
        let scale = if way == Way::Card {
            "scale_cuda"
        } else {
            "scale"
        };
        let format = if way == Way::Card {
            ":format=yuv420p,setsar=1"
        } else {
            ",setsar=1,format=yuv420p"
        };
        let filter = format!(
            "fps={FPS}:start_time=0,{scale}=800:450:force_original_aspect_ratio=increase:\
             force_divisible_by=2{format}"
        );
        let mut a = args!["-nostdin", "-v", "error", "-y"];
        if way != Way::Processor {
            a.extend(args!["-hwaccel", "cuda"]);
        }
        if way == Way::Card {
            a.extend(args!["-hwaccel_output_format", "cuda"]);
        }
        a.extend(args!["-i", file, "-map", "0:v:0", "-an", "-vf", filter]);
        a.extend(if way == Way::Processor {
            args!["-c:v", "libx264", "-preset", "veryfast", "-crf", "23"]
        } else {
            args![
                "-c:v",
                "h264_nvenc",
                "-preset",
                "p5",
                "-rc",
                "vbr",
                "-cq",
                "27",
                "-b:v",
                "0"
            ]
        });
        a.extend(args!["-movflags", "+faststart", &small_part]);
        if let Some(p) = &sound_part {
            a.extend(args![
                "-map",
                "0:a:0",
                "-vn",
                "-ac",
                "1",
                "-ar",
                "16000",
                "-c:a",
                "pcm_s16le",
                p
            ]);
        }
        run(&c.ffmpeg(), &a, None)
    };
    // The card may lack the codec or the memory: each way gives in to the
    // next. It scales before the turn of a video filmed upright, so that one
    // would come out too small.
    let ways: &[Way] = if c.card && turned {
        &[Way::Shared, Way::Processor]
    } else if c.card {
        &[Way::Card, Way::Shared, Way::Processor]
    } else {
        &[Way::Processor]
    };
    let mut used = Err(String::new());
    for &way in ways {
        used = make(way).map(|_| way);
        if used.is_ok() {
            break;
        }
    }
    let used = used?;
    if let (Some(part), Some(sound)) = (&sound_part, sound) {
        settle(part, sound)?;
    }
    settle(&small_part, small)?;
    Ok(used)
}

/// The sharpest frames of a stretch of the small copy.
pub fn frames(
    c: &Config,
    small: &Path,
    from: f64,
    to: f64,
    count: usize,
) -> Result<Vec<Frame>, String> {
    let length = to - from;
    // About ten to choose from in each stretch, at most one a second.
    let step = (length * f64::from(FPS) / (count as f64 * 10.0)).clamp(1.0, f64::from(FPS)) as u32;
    let filter = format!(
        "select='not(mod(n,{step}))',setpts=N/{FPS}/TB,\
         scale={FRAME_W}:{FRAME_H}:force_original_aspect_ratio=decrease,\
         pad={FRAME_W}:{FRAME_H}:-1:-1"
    );
    let program = c.ffmpeg();
    let mut child = Command::new(&program)
        .args(args![
            "-nostdin",
            "-v",
            "error",
            "-ss",
            format!("{from:.3}"),
            "-t",
            format!("{length:.3}"),
            "-i",
            small,
            "-vf",
            filter,
            "-r",
            FPS.to_string(),
            "-pix_fmt",
            "rgb24",
            "-f",
            "rawvideo",
            "-",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| missing(&program, &e))?;
    let mut err = child.stderr.take();
    // Read apart, or a long complaint would fill the pipe and stop FFmpeg.
    let complaint = std::thread::spawn(move || {
        let mut text = Vec::new();
        if let Some(e) = &mut err {
            let _ = e.read_to_end(&mut text);
        }
        text
    });
    let mut picker = Picker::new(from, to, count);
    let mut frame = vec![0; FRAME_BYTES];
    if let Some(mut out) = child.stdout.take() {
        let mut n = 0u32;
        while out.read_exact(&mut frame).is_ok() {
            picker.add(from + f64::from(n * step) / f64::from(FPS), &frame);
            n += 1;
        }
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    let said = complaint.join().unwrap_or_default();
    if !status.success() {
        return Err(failed(&program, &said));
    }
    let got = picker.frames();
    if got.is_empty() {
        return Err(format!("không có hình nào từ giây {from} đến {to}"));
    }
    Ok(got)
}

/// Writes a sheet as WebP and gives its size.
pub fn save_sheet(c: &Config, frames: &[Frame], path: &Path) -> Result<(usize, usize), String> {
    let (w, h, rgb) = sheet::compose(frames);
    let part = part_of(path);
    let program = c.ffmpeg();
    let mut child = Command::new(&program)
        .args(args![
            "-v",
            "error",
            "-y",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgb24",
            "-s",
            format!("{w}x{h}"),
            "-i",
            "-",
            "-frames:v",
            "1",
            "-c:v",
            "libwebp",
            "-quality",
            "76",
            &part,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| missing(&program, &e))?;
    if let Some(mut stdin) = child.stdin.take() {
        // When FFmpeg stops early, its own message below says why.
        let _ = stdin.write_all(&rgb);
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(failed(&program, &out.stderr));
    }
    settle(&part, path)?;
    Ok((w, h))
}

/// One frame as a WebP that fills `w` × `h`; also the frame for a sheet.
pub fn picture(
    c: &Config,
    file: &Path,
    second: f64,
    (w, h, quality): (u32, u32, u32),
    path: &Path,
) -> Result<Frame, String> {
    let part = part_of(path);
    let fill = |w, h| {
        format!(
            "scale={w}:{h}:force_original_aspect_ratio=increase:flags=lanczos,crop={w}:{h},setsar=1"
        )
    };
    let seek = || {
        args![
            "-ss",
            format!("{second:.3}"),
            "-i",
            file,
            "-map",
            "0:v:0",
            "-frames:v",
            "1"
        ]
    };
    // This one first: past the end of the video it comes back empty, while
    // a WebP file would still get its header.
    let mut a = args!["-nostdin", "-v", "error"];
    a.extend(seek());
    a.extend(args![
        "-vf",
        fill(FRAME_W as u32, FRAME_H as u32),
        "-pix_fmt",
        "rgb24",
        "-f",
        "rawvideo",
        "-",
    ]);
    let rgb = run(&c.ffmpeg(), &a, None)?;
    if rgb.len() != FRAME_BYTES {
        return Err(format!("video không có hình ở giây {second}"));
    }
    let mut a = args!["-nostdin", "-v", "error", "-y"];
    a.extend(seek());
    a.extend(args![
        "-vf",
        fill(w, h),
        "-c:v",
        "libwebp",
        "-quality",
        quality.to_string(),
        &part,
    ]);
    run(&c.ffmpeg(), &a, None)?;
    settle(&part, path)?;
    Ok(Frame { second, rgb })
}

/// Speech to `out` (SRT). Whisper runs in the folder of the sound, with bare
/// file names: its Windows build may not take a path with Vietnamese letters.
/// True when its log, kept in `whisper.log`, names the card.
pub fn listen(c: &Config, sound: &Path, out: &Path) -> Result<bool, String> {
    let model = c.mo_hinh.as_ref().ok_or("chưa có mô hình Whisper")?;
    let (Some(dir), Some(name)) = (sound.parent(), sound.file_name()) else {
        return Err("đường dẫn âm thanh sai".into());
    };
    let mut a = args![
        "-m",
        model,
        "-l",
        &c.ngon_ngu,
        "-f",
        name,
        "-osrt",
        "-of",
        "dang-nghe",
        // Without the text before, one wrong sentence does not repeat for
        // minutes.
        "-mc",
        "0",
    ];
    if c.so_luong > 0 {
        a.extend(args!["-t", c.so_luong.to_string()]);
    }
    if let Some(v) = &c.vad {
        a.extend(args!["--vad", "--vad-model", v]);
    }
    let part = dir.join("dang-nghe.srt");
    let _ = std::fs::remove_file(&part);
    let program = c.whisper();
    let done = Command::new(&program)
        .args(&a)
        .current_dir(dir)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| missing(&program, &e))?;
    let log = String::from_utf8_lossy(&done.stderr);
    write(&dir.join("whisper.log"), &log)?;
    if !done.status.success() {
        return Err(failed(&program, &done.stderr));
    }
    if !part.exists() {
        return Err("Whisper chạy xong nhưng không ghi file phụ đề".into());
    }
    // Empty is an answer too: nobody speaks.
    std::fs::rename(&part, out).map_err(|e| e.to_string())?;
    Ok(log.lines().any(|l| l.contains("using CUDA")))
}
