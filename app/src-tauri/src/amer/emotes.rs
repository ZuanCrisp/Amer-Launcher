//! VI Emotes (skicarver522/VI-Emotes, MIT code): its release and its download. The package holds other people's music and
//! dances, so it is no part of Amer's release. `trainer/vi-emotes/pin.json` names the one to take from VI Emotes' own
//! GitHub page, with its SHA-256. Tequila's Mod Manager puts it in place (`library.rs`), on VISE, which Tequila has.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result};
use serde::Deserialize;
use sha2::{Digest, Sha256};

/// The pinned release (metadata only) beside the launcher.
const PIN: &str = "trainer/vi-emotes/pin.json";

#[derive(Debug, Deserialize)]
pub(crate) struct Pin {
    repo: String,
    pub(crate) version: String,
    asset: String,
    sha256: String,
    size: u64,
}

pub(crate) fn read_pin() -> Result<Pin> {
    let path = super::launcher_dir()?.join(PIN);
    let pin: Pin = serde_json::from_slice(&fs::read(&path).with_context(|| {
        format!("{} is missing. Install Amer Tequila again from its release", path.display())
    })?)?;
    anyhow::ensure!(
        pin.sha256.len() == 64
            && pin.asset.ends_with(".zip")
            && pin.asset.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
            && pin.repo.split('/').count() == 2,
        "{} is not valid",
        path.display()
    );
    Ok(pin)
}

pub(crate) fn file_sha256(path: &Path) -> Result<Option<String>> {
    let mut file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error).with_context(|| format!("Reading {}", path.display())),
    };
    let mut hasher = Sha256::new();
    std::io::copy(&mut file, &mut hasher)?;
    Ok(Some(format!("{:x}", hasher.finalize())))
}

/// GitHub release downloads only, over HTTPS, to the end of their redirects.
fn allowed_host(url: &reqwest::Url) -> bool {
    url.scheme() == "https"
        && url.port().is_none()
        && matches!(
            url.host_str(),
            Some("github.com" | "objects.githubusercontent.com" | "release-assets.githubusercontent.com")
        )
}

/// Downloads the pinned release into the data folder and checks its SHA-256.
pub(crate) fn download(pin: &Pin, dir: &Path, note: &mut impl FnMut(String)) -> Result<PathBuf> {
    let downloads = dir.join("downloads");
    fs::create_dir_all(&downloads).with_context(|| format!("Creating {}", downloads.display()))?;
    let zip = downloads.join(&pin.asset);
    if file_sha256(&zip)?.as_deref() == Some(pin.sha256.as_str()) {
        return Ok(zip);
    }
    let url = format!("https://github.com/{}/releases/download/{}/{}", pin.repo, pin.version, pin.asset);
    note(format!(
        "VI Emotes {}: downloading {} MB from github.com/{} (once).",
        pin.version,
        pin.size / 1_000_000,
        pin.repo
    ));
    let client = reqwest::blocking::Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if attempt.previous().len() < 5 && allowed_host(attempt.url()) {
                attempt.follow()
            } else {
                attempt.error("unexpected download redirect")
            }
        }))
        .connect_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(60 * 60))
        .user_agent("Amer-Launcher")
        .build()?;
    let mut response = client.get(&url).send().and_then(|r| r.error_for_status()).context("Downloading VI Emotes")?;
    let part = downloads.join(format!("{}.part", pin.asset));
    let mut out = fs::File::create(&part).with_context(|| format!("Creating {}", part.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    let (mut done, mut shown) = (0u64, 0u64);
    loop {
        let n = response.read(&mut buf).context("Downloading VI Emotes")?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n])?;
        hasher.update(&buf[..n]);
        done += n as u64;
        anyhow::ensure!(done <= pin.size, "the download is larger than the pinned release");
        if done * 20 / pin.size.max(1) > shown {
            shown = done * 20 / pin.size.max(1);
            note(format!("VI Emotes: {} of {} MB", done / 1_000_000, pin.size / 1_000_000));
        }
    }
    out.flush()?;
    drop(out);
    let sha = format!("{:x}", hasher.finalize());
    if sha != pin.sha256 {
        let _ = fs::remove_file(&part);
        anyhow::bail!("the download does not match the pinned SHA-256; nothing was installed");
    }
    fs::rename(&part, &zip).with_context(|| format!("Saving {}", zip.display()))?;
    Ok(zip)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amer_downloads_stay_on_github() {
        for good in [
            "https://github.com/a/b/releases/download/v1/x.zip",
            "https://objects.githubusercontent.com/x",
            "https://release-assets.githubusercontent.com/x",
        ] {
            assert!(allowed_host(&reqwest::Url::parse(good).unwrap()), "{good}");
        }
        for bad in ["http://github.com/x", "https://example.com/x", "https://github.com:444/x"] {
            assert!(!allowed_host(&reqwest::Url::parse(bad).unwrap()), "{bad}");
        }
    }
}
