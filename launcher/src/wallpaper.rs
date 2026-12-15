//! A calm picture for Home, found online (`themes_page.rs`'s "Find a wallpaper").
//!
//! The player asks for one; nothing is fetched otherwise. Wallhaven's public search supplies a
//! Minecraft landscape first, and Bing's daily picture is the fallback when Wallhaven is down or
//! has nothing. The bytes are checked to be a picture before `themes::keep_background` stores
//! them, so a blocked network or an HTML error page becomes a message, not a broken Home.
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Deserialize;

/// Wallhaven's public search: SFW, landscape, at least 1080p, a random Minecraft view.
const WALLHAVEN: &str = "https://wallhaven.cc/api/v1/search?q=minecraft%20landscape&categories=100&purity=100&sorting=random&atleast=1920x1080&ratios=16x9";
/// Bing's daily picture: a calm landscape, no key needed.
const BING: &str = "https://www.bing.com/HPImageArchive.aspx?format=js&idx=0&n=8&mkt=en-US";
/// The same limit `themes::keep_background` enforces.
const MAX_BYTES: u64 = 40 * 1024 * 1024;

#[derive(Deserialize)]
struct Wallhaven {
    data: Vec<WallhavenItem>,
}

#[derive(Deserialize)]
struct WallhavenItem {
    path: String,
}

#[derive(Deserialize)]
struct Bing {
    images: Vec<BingImage>,
}

#[derive(Deserialize)]
struct BingImage {
    url: String,
}

/// Fetches one picture into `dir` and returns its path. `dir` is a scratch folder; the caller
/// hands the file to `themes::keep_background` and removes it.
pub fn fetch(dir: &Path) -> Result<PathBuf, String> {
    let url = find_url()?;
    let bytes = download(&url)?;
    let ext = extension(&bytes).ok_or_else(|| {
        "The wallpaper service sent something that isn't a picture. Try again later.".to_string()
    })?;
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let path = dir.join(format!("horizon-wallpaper-{}.{ext}", std::process::id()));
    std::fs::write(&path, &bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

/// A Minecraft landscape from Wallhaven, else Bing's daily picture.
fn find_url() -> Result<String, String> {
    match wallhaven_url() {
        Ok(url) => Ok(url),
        Err(wallhaven) => bing_url().map_err(|bing| format!("{wallhaven}; {bing}")),
    }
}

fn wallhaven_url() -> Result<String, String> {
    let body = get(WALLHAVEN)?;
    let found: Wallhaven = serde_json::from_slice(&body).map_err(|e| format!("Wallhaven: {e}"))?;
    found
        .data
        .into_iter()
        .map(|item| item.path)
        .find(|url| url.starts_with("https://"))
        .ok_or_else(|| "Wallhaven has no Minecraft landscape right now.".to_string())
}

fn bing_url() -> Result<String, String> {
    let body = get(BING)?;
    let found: Bing = serde_json::from_slice(&body).map_err(|e| format!("Bing: {e}"))?;
    let url = found
        .images
        .into_iter()
        .map(|image| image.url)
        .find(|url| !url.is_empty())
        .ok_or_else(|| "Bing has no picture right now.".to_string())?;
    Ok(if url.starts_with('/') {
        format!("https://www.bing.com{url}")
    } else {
        url
    })
}

fn get(url: &str) -> Result<Vec<u8>, String> {
    let response = ureq::get(url)
        .set(
            "User-Agent",
            concat!("Horizon-Offline-Launcher/", env!("CARGO_PKG_VERSION")),
        )
        .timeout(Duration::from_secs(20))
        .call()
        .map_err(|e| format!("{url}: {e}"))?;
    let mut bytes = Vec::new();
    response
        .into_reader()
        .take(MAX_BYTES)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("{url}: {e}"))?;
    Ok(bytes)
}

fn download(url: &str) -> Result<Vec<u8>, String> {
    let bytes = get(url)?;
    if extension(&bytes).is_none() {
        return Err(format!("{url}: not a PNG, JPEG or WebP picture."));
    }
    Ok(bytes)
}

/// The picture's extension from its first bytes; `None` for anything else.
fn extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if bytes.starts_with(b"\xff\xd8\xff") {
        Some("jpg")
    } else if bytes.len() >= 12 && bytes.starts_with(b"RIFF") && bytes[8..12].starts_with(b"WEBP") {
        Some("webp")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_wallhaven_and_bing_answers() {
        let wallhaven = br#"{"data":[{"path":"https://w.wallhaven.cc/full/ab/wallhaven-ab.jpg"}]}"#;
        let found: Wallhaven = serde_json::from_slice(wallhaven).unwrap();
        assert_eq!(
            found.data[0].path,
            "https://w.wallhaven.cc/full/ab/wallhaven-ab.jpg"
        );

        let bing = br#"{"images":[{"url":"/th?id=OHR.Somewhere_1920x1080.jpg"}]}"#;
        let found: Bing = serde_json::from_slice(bing).unwrap();
        assert_eq!(found.images[0].url, "/th?id=OHR.Somewhere_1920x1080.jpg");
    }

    #[test]
    fn tells_pictures_from_error_pages() {
        assert_eq!(extension(b"\x89PNG\r\n\x1a\nrest"), Some("png"));
        assert_eq!(extension(b"\xff\xd8\xffrest"), Some("jpg"));
        assert_eq!(extension(b"RIFF\x00\x00\x00\x00WEBPrest"), Some("webp"));
        assert_eq!(extension(b"<!doctype html>"), None);
        assert_eq!(extension(b""), None);
    }
}
