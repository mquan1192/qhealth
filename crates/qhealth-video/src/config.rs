//! `qvideo.toml`, and where the tools are when it does not say.

use std::path::{Path, PathBuf};

use serde::Deserialize;

/// The file `qvideo tao` writes.
pub const TEMPLATE: &str = include_str!("../qvideo.toml");

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Config {
    /// Folder with the video files, searched with its subfolders.
    pub video: PathBuf,
    pub ket_qua: PathBuf,
    /// The channel's list: columns with a title, a length and a link.
    pub danh_sach: PathBuf,
    /// Matches made by hand: `file,id`.
    pub ghep_tay: PathBuf,
    pub ffmpeg: Option<PathBuf>,
    pub whisper: Option<PathBuf>,
    pub mo_hinh: Option<PathBuf>,
    /// Voice detection model for Whisper; optional.
    pub vad: Option<PathBuf>,
    pub ngon_ngu: String,
    /// Let an NVIDIA card, when there is one, read and compress the video.
    pub card: bool,
    /// Threads for Whisper; 0 leaves it to Whisper.
    pub so_luong: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            video: "video".into(),
            ket_qua: "ket-qua".into(),
            danh_sach: "danh-sach-video.csv".into(),
            ghep_tay: "ghep-tay.csv".into(),
            ffmpeg: None,
            whisper: None,
            mo_hinh: None,
            vad: None,
            ngon_ngu: "vi".into(),
            card: true,
            so_luong: 0,
        }
    }
}

impl Config {
    /// Reads the file. Paths in it start from its own folder.
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(format!(
                    "không thấy {}. Chạy `qvideo tao` để tạo file này.",
                    path.display()
                ));
            }
            Err(e) => return Err(format!("không đọc được {}: {e}", path.display())),
        };
        let mut c: Self =
            toml::from_str(&text).map_err(|e| format!("{} sai: {e}", path.display()))?;
        let full = std::path::absolute(path).map_err(|e| e.to_string())?;
        let base = full.parent().unwrap_or(Path::new("."));
        for p in [
            &mut c.video,
            &mut c.ket_qua,
            &mut c.danh_sach,
            &mut c.ghep_tay,
        ] {
            *p = base.join(&*p);
        }
        for p in [&mut c.ffmpeg, &mut c.whisper, &mut c.mo_hinh, &mut c.vad]
            .into_iter()
            .flatten()
        {
            *p = base.join(&*p);
        }
        // The installer puts everything in `cong-cu/`.
        let tools = files_under(&base.join("cong-cu"));
        let tool = |stem: &str| {
            find(&tools, |n| {
                n == format!("{stem}{}", std::env::consts::EXE_SUFFIX)
            })
        };
        c.ffmpeg = c.ffmpeg.or_else(|| tool("ffmpeg"));
        c.whisper = c.whisper.or_else(|| tool("whisper-cli"));
        c.mo_hinh = c.mo_hinh.or_else(|| {
            find(&tools, |n| {
                n.starts_with("ggml-") && n.ends_with(".bin") && !n.contains("silero")
            })
        });
        c.vad = c
            .vad
            .or_else(|| find(&tools, |n| n.contains("silero") && n.ends_with(".bin")));
        Ok(c)
    }

    /// `ffmpeg`, from the config or from PATH.
    pub fn ffmpeg(&self) -> PathBuf {
        self.ffmpeg.clone().unwrap_or_else(|| "ffmpeg".into())
    }

    /// `ffprobe`, which comes in the same folder.
    pub fn ffprobe(&self) -> PathBuf {
        let name = format!("ffprobe{}", std::env::consts::EXE_SUFFIX);
        self.ffmpeg
            .as_ref()
            .map_or_else(|| "ffprobe".into(), |f| f.with_file_name(name))
    }

    pub fn whisper(&self) -> PathBuf {
        self.whisper.clone().unwrap_or_else(|| "whisper-cli".into())
    }
}

fn find(files: &[PathBuf], ok: impl Fn(&str) -> bool) -> Option<PathBuf> {
    files
        .iter()
        .find(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| ok(&n.to_ascii_lowercase()))
        })
        .cloned()
}

/// Every file under a folder, sorted. Links are not followed.
pub fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            match e.file_type() {
                Ok(t) if t.is_dir() => todo.push(e.path()),
                Ok(t) if t.is_file() => out.push(e.path()),
                _ => {}
            }
        }
    }
    out.sort();
    out
}
