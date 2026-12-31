//! Embedded assets: hashed CSS and JS under `/assets/`, fixed names from
//! `web/static/` at the root (`/favicon.svg`, `/robots.txt`), linked with a
//! version (`?v=`) so that no cache keeps an old icon. Recipe photos are
//! also under `/assets/`, but read from a folder: hundreds of dishes would
//! make the binary, and the memory it is mapped into, far too large.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, ETAG, IF_NONE_MATCH};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};

include!(concat!(env!("OUT_DIR"), "/assets.rs"));

pub const IMMUTABLE: &str = "public, max-age=31536000, immutable";
pub const FIXED: &str = "public, max-age=86400";

struct Asset {
    content_type: &'static str,
    bytes: &'static [u8],
    hashed: bool,
}

struct Photo {
    content_type: &'static str,
    /// Name inside [`Assets::photos_dir`].
    file: &'static str,
}

/// Lookup tables built once at start.
pub struct Assets {
    photos_dir: PathBuf,
    photos: HashMap<&'static str, Photo>,
    by_served: HashMap<&'static str, Asset>,
    url_of: HashMap<&'static str, String>,
}

impl Assets {
    /// Finds the folder of the recipe photos and checks that every photo this
    /// build knows is there, so that a half-copied release fails at start and
    /// not on a page.
    pub fn load() -> Result<Self, String> {
        let dirs = photo_dirs();
        let dir = dirs.iter().find(|d| d.is_dir()).ok_or_else(|| {
            let tried: Vec<String> = dirs.iter().map(|d| d.display().to_string()).collect();
            format!("recipe photos not found, looked in {}", tried.join(", "))
        })?;
        Self::with_photos(dir)
    }

    fn with_photos(dir: &Path) -> Result<Self, String> {
        let mut by_served = HashMap::new();
        let mut url_of = HashMap::new();
        for &(logical, served, content_type, bytes) in ASSETS {
            let hashed = !logical.starts_with("static/");
            by_served.insert(
                served,
                Asset {
                    content_type,
                    bytes,
                    hashed,
                },
            );
            let url = if hashed {
                format!("/assets/{served}")
            } else {
                format!("/{served}?v={:x}", fnv(bytes))
            };
            url_of.insert(logical, url);
        }
        let mut photos = HashMap::new();
        for &(logical, served, content_type, size) in PHOTOS {
            let file = logical.trim_start_matches("recipes/");
            let path = dir.join(file);
            match std::fs::metadata(&path) {
                Ok(m) if m.len() == size => {}
                Ok(_) => return Err(format!("{}: not the photo of this build", path.display())),
                Err(e) => return Err(format!("{}: {e}", path.display())),
            }
            photos.insert(served, Photo { content_type, file });
            url_of.insert(logical, format!("/assets/{served}"));
        }
        Ok(Self {
            photos_dir: dir.to_path_buf(),
            photos,
            by_served,
            url_of,
        })
    }

    /// URL of a logical asset (`css/app.css`). Panics on an unknown name:
    /// templates name assets statically and the page tests render them all.
    pub fn url(&self, logical: &str) -> &str {
        self.url_of
            .get(logical)
            .unwrap_or_else(|| panic!("unknown asset {logical}"))
    }

    /// Serves a hashed asset or a recipe photo by its served name.
    pub async fn hashed(&self, name: &str, req: &HeaderMap) -> Response {
        match self.by_served.get(name) {
            Some(a) if a.hashed => respond(a, IMMUTABLE, req),
            _ => match self.photos.get_key_value(name) {
                Some((served, p)) => self.photo(served, p, req).await,
                None => not_found(),
            },
        }
    }

    /// Only names of [`PHOTOS`] get here, so no path comes from the visitor.
    async fn photo(&self, served: &str, p: &Photo, req: &HeaderMap) -> Response {
        // The served name holds the content hash.
        let etag = format!("\"{served}\"");
        let headers = headers(p.content_type, IMMUTABLE, &etag);
        if unchanged(req, &etag) {
            return (StatusCode::NOT_MODIFIED, headers).into_response();
        }
        match tokio::fs::read(self.photos_dir.join(p.file)).await {
            Ok(bytes) => (headers, bytes).into_response(),
            Err(e) => {
                eprintln!("qhealth: photo {}: {e}", p.file);
                not_found()
            }
        }
    }

    /// Serves a fixed-name file from `web/static/`.
    pub fn fixed(&self, name: &str, req: &HeaderMap) -> Response {
        match self.by_served.get(name) {
            Some(a) if !a.hashed => respond(a, FIXED, req),
            _ => not_found(),
        }
    }
}

/// Where the photos may be: beside the binary (a release archive), else the
/// repository, when run from its root or by `cargo test`.
fn photo_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        dirs.push(dir.join("recipes"));
    }
    dirs.push(PathBuf::from("web/recipes"));
    #[cfg(test)]
    dirs.push(PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../web/recipes"
    )));
    dirs
}

fn respond(a: &Asset, cache: &'static str, req: &HeaderMap) -> Response {
    let etag = format!("\"{:x}\"", fnv(a.bytes));
    let headers = headers(a.content_type, cache, &etag);
    if unchanged(req, &etag) {
        return (StatusCode::NOT_MODIFIED, headers).into_response();
    }
    (headers, a.bytes).into_response()
}

fn headers(content_type: &'static str, cache: &'static str, etag: &str) -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static(content_type));
    headers.insert(CACHE_CONTROL, HeaderValue::from_static(cache));
    if let Ok(v) = HeaderValue::from_str(etag) {
        headers.insert(ETAG, v);
    }
    headers
}

fn unchanged(req: &HeaderMap, etag: &str) -> bool {
    req.get(IF_NONE_MATCH).and_then(|v| v.to_str().ok()) == Some(etag)
}

fn not_found() -> Response {
    (
        StatusCode::NOT_FOUND,
        [(CACHE_CONTROL, "no-store")],
        "not found",
    )
        .into_response()
}

/// FNV-1a, enough for an ETag and the version in the link of a file that never changes within a build.
fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_release_without_its_photos_does_not_start() {
        let dir = std::env::temp_dir().join(format!("qhealth-photos-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let missing = Assets::with_photos(&dir).err().unwrap();
        assert!(missing.contains(".webp"), "{missing}");
        // A file of another build (other size) is refused too.
        let first = PHOTOS[0].0.trim_start_matches("recipes/");
        std::fs::write(dir.join(first), b"old").unwrap();
        let other = Assets::with_photos(&dir).err().unwrap();
        assert!(other.contains("not the photo of this build"), "{other}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The manifest is a plain file, so its versions are written by hand.
    #[test]
    fn the_manifest_links_the_icons_of_this_build() {
        let assets = Assets::load().unwrap();
        let manifest = include_str!("../../../web/static/site.webmanifest");
        for name in ["icon-192.png", "icon-512.png", "icon-maskable-512.png"] {
            let url = assets.url(&format!("static/{name}"));
            assert!(
                manifest.contains(&format!("\"src\": \"{url}\"")),
                "site.webmanifest should link {url}"
            );
        }
        let url = assets.url("static/favicon.svg");
        assert!(manifest.contains(url), "site.webmanifest should link {url}");
    }

    #[tokio::test]
    async fn photos_come_from_the_folder() {
        let assets = Assets::load().unwrap();
        let (logical, served, _, size) = PHOTOS[0];
        assert_eq!(assets.url(logical), format!("/assets/{served}"));
        let res = assets.hashed(served, &HeaderMap::new()).await;
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(res.headers()[CONTENT_TYPE], "image/webp");
        assert_eq!(res.headers()[CACHE_CONTROL], IMMUTABLE);
        let etag = res.headers()[ETAG].clone();
        let body = axum::body::to_bytes(res.into_body(), usize::MAX).await;
        assert_eq!(body.unwrap().len() as u64, size);
        let mut again = HeaderMap::new();
        again.insert(IF_NONE_MATCH, etag);
        let res = assets.hashed(served, &again).await;
        assert_eq!(res.status(), StatusCode::NOT_MODIFIED);
        for bad in ["../Cargo.toml", "goi.webp", "..%2f..%2fCargo.toml"] {
            let res = assets.hashed(bad, &HeaderMap::new()).await;
            assert_eq!(res.status(), StatusCode::NOT_FOUND);
        }
    }
}
