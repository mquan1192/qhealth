//! Embeds `web/css`, `web/js` and `web/static` into the binary with
//! content-hashed names (`app.3f2a9c0d1e2b4a5c.css`), so assets can be cached
//! for a year and a new release never serves a stale file. The photos in
//! `web/recipes` get the same names but stay files: the binary only lists them.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let web = manifest
        .join("../../web")
        .canonicalize()
        .expect("web/ exists at the repository root");
    let mut out = String::from(
        "/// (logical name, served name, content type, bytes). Hashed names for css and js;\n\
         /// fixed names for files in web/static.\n\
         pub static ASSETS: &[(&str, &str, &str, &[u8])] = &[\n",
    );
    let mut photos = String::from(
        "/// Recipe photos, files beside the binary: (logical name, served name, content type, size).\n\
         pub static PHOTOS: &[(&str, &str, &str, u64)] = &[\n",
    );
    for dir in ["css", "js", "recipes", "static"] {
        let base = web.join(dir);
        println!("cargo:rerun-if-changed={}", base.display());
        let Ok(read) = std::fs::read_dir(&base) else {
            continue;
        };
        let mut files: Vec<PathBuf> = read
            .map(|e| e.expect("entry").path())
            .filter(|p| p.is_file())
            .collect();
        files.sort();
        for path in files {
            println!("cargo:rerun-if-changed={}", path.display());
            let name = path
                .file_name()
                .expect("name")
                .to_string_lossy()
                .into_owned();
            let logical = format!("{dir}/{name}");
            let served = if dir == "static" {
                name.clone()
            } else {
                hashed(&path, &name)
            };
            if dir == "recipes" {
                let size = std::fs::metadata(&path).expect("photo size").len();
                writeln!(
                    photos,
                    "    ({logical:?}, {served:?}, {:?}, {size}),",
                    content_type(&name)
                )
                .expect("write");
                continue;
            }
            writeln!(
                out,
                "    ({logical:?}, {served:?}, {:?}, include_bytes!({:?})),",
                content_type(&name),
                path.display().to_string()
            )
            .expect("write");
        }
    }
    out.push_str("];\n");
    photos.push_str("];\n");
    out.push_str(&photos);
    let dest = PathBuf::from(std::env::var("OUT_DIR").expect("out dir")).join("assets.rs");
    std::fs::write(dest, out).expect("write assets.rs");
}

fn hashed(path: &Path, name: &str) -> String {
    let bytes = std::fs::read(path).expect("read asset");
    let digest = Sha256::digest(&bytes);
    let hex: String = digest[..8].iter().map(|b| format!("{b:02x}")).collect();
    match name.rsplit_once('.') {
        Some((stem, ext)) => format!("{stem}.{hex}.{ext}"),
        None => format!("{name}.{hex}"),
    }
}

fn content_type(name: &str) -> &'static str {
    match name.rsplit_once('.').map(|(_, e)| e) {
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("webp") => "image/webp",
        Some("png") => "image/png",
        Some("ico") => "image/x-icon",
        Some("webmanifest") => "application/manifest+json",
        Some("txt") => "text/plain; charset=utf-8",
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    }
}
