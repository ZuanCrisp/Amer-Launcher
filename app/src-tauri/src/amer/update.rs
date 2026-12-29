//! Amer Tequila's update channel. All of Amer's editions are releases of one GitHub repository, whose "Latest" is
//! another edition, so this one reads the list and takes only its own tags: `tequila-v0.8.1`.
//! A child of `updater.rs`: the download, the SHA-256 check and the installation stay Tequila's.

use super::*;

/// The tags of this edition. Never another's: `v…` is Amer on Vodka Continued, `larp-v…` Amer LARP.
const TAG: &str = "tequila-v";
/// The build number of this launcher, 0 for one built by hand. A release that was built again has a higher one.
const BUILD: Option<&str> = option_env!("AMER_BUILD");

#[derive(Deserialize)]
struct Listed {
    #[serde(flatten)]
    release: GitHubRelease,
    #[serde(default)]
    prerelease: bool,
}

fn version(tag: &str) -> Option<&str> {
    let version = tag.strip_prefix(TAG)?;
    let plain = version.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-'));
    (plain && parse_semver(version).is_some()).then_some(version)
}

/// The build number in the release notes, `<!-- amer-build: 1798000000 -->`.
fn build(notes: &str) -> u64 {
    let number = notes.split_once("<!-- amer-build:").and_then(|(_, rest)| rest.split_once("-->"));
    number.and_then(|(number, _)| number.trim().parse().ok()).unwrap_or(0)
}

/// The newest finished release of this edition; its previews too where the player ticked **Pre-releases**.
fn newest(list: Vec<Listed>, previews: bool) -> Option<GitHubRelease> {
    list.into_iter()
        .filter(|listed| !listed.release.draft && (previews || !listed.prerelease))
        .map(|listed| listed.release)
        .filter(|release| version(&release.tag_name).is_some())
        .filter(|release| [ASSET_NAME, CHECKSUMS_NAME].iter().all(|name| release.assets.iter().any(|a| a.name == *name)))
        .max_by_key(|release| version(&release.tag_name).and_then(parse_semver))
}

fn info(release: GitHubRelease, current: &str, own_build: u64) -> UpdateInfo {
    let latest = version(&release.tag_name).unwrap_or(current).to_owned();
    let rebuilt = latest == current && own_build > 0 && build(&release.body) > own_build;
    let asset = |name: &str| release.assets.iter().find(|a| a.name == name);
    UpdateInfo {
        current_version: current.to_owned(),
        update_available: is_newer(current, &latest) || rebuilt,
        latest_version: latest,
        release_name: if release.name.trim().is_empty() { release.tag_name.clone() } else { release.name.clone() },
        release_url: format!("https://github.com/{REPO}/releases/tag/{}", release.tag_name),
        notes: release.body.split("<!-- amer-build:").next().unwrap_or_default().trim_end().to_owned(),
        asset_url: asset(ASSET_NAME).map(|a| a.browser_download_url.clone()),
        asset_size: asset(ASSET_NAME).map(|a| a.size),
        checksums_url: asset(CHECKSUMS_NAME).map(|a| a.browser_download_url.clone()),
        source: MAIN.name.to_owned(),
    }
}

/// GitHub answers a busy address without its API: the feed of the same page names the newest tags. It does not say
/// which are previews, so only plain versions count.
fn from_feed(feed: &str) -> Option<GitHubRelease> {
    let page = format!("https://github.com/{REPO}/releases/tag/");
    let tag = feed
        .split(&page)
        .skip(1)
        .filter_map(|rest| rest.split(['"', '<', '&']).next())
        .filter(|tag| version(tag).is_some_and(|v| !v.contains('-')))
        .max_by_key(|tag| version(tag).and_then(parse_semver))?;
    let file = |name: &str| GitHubAsset {
        name: name.to_owned(),
        browser_download_url: format!("https://github.com/{REPO}/releases/download/{tag}/{name}"),
        size: 0,
    };
    Some(GitHubRelease {
        tag_name: tag.to_owned(),
        name: format!("Amer Tequila {}", &tag["tequila-".len()..]),
        body: String::new(),
        html_url: format!("{page}{tag}"),
        assets: vec![file(ASSET_NAME), file(CHECKSUMS_NAME)],
        draft: false,
    })
}

pub(super) fn check(previews: bool) -> Result<UpdateInfo> {
    let client = http_client(Duration::from_secs(20))?;
    let answer = client
        .get(format!("https://api.github.com/repos/{REPO}/releases?per_page=100"))
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send()
        .and_then(Response::error_for_status)
        .and_then(Response::text)
        .context("Checking GitHub for Amer Tequila updates");
    let release = match answer {
        Ok(body) => newest(serde_json::from_str(&body).context("Reading GitHub's list of releases")?, previews),
        Err(error) => {
            let feed = client
                .get(format!("https://github.com/{REPO}/releases.atom"))
                .send()
                .and_then(Response::error_for_status)
                .and_then(Response::text);
            let found = feed.ok().and_then(|feed| from_feed(&feed));
            Some(found.ok_or(error)?)
        }
    };
    let release = release.context("GitHub lists no release of Amer Tequila")?;
    Ok(info(release, CURRENT_VERSION, BUILD.and_then(|b| b.parse().ok()).unwrap_or(0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed(tag: &str, extra: &str) -> String {
        let files = [ASSET_NAME, CHECKSUMS_NAME]
            .map(|name| format!(r#"{{"name":"{name}","browser_download_url":"https://github.com/{REPO}/releases/download/{tag}/{name}","size":5}}"#))
            .join(",");
        format!(r#"{{"tag_name":"{tag}","name":"","body":"New.\n<!-- amer-build: 20 -->","assets":[{files}]{extra}}}"#)
    }

    fn found(list: &[String]) -> Option<GitHubRelease> {
        newest(serde_json::from_str(&format!("[{}]", list.join(","))).unwrap(), false)
    }

    #[test]
    fn amer_updates_take_only_this_edition() {
        assert_eq!((REPO, ASSET_NAME), ("ZuanCrisp/Amer-Launcher", "Amer-Tequila-win64.zip"));
        let list = [
            listed("v9.9.9", ""),
            listed("larp-v9.9.9", ""),
            listed("tequila-v0.8.1", ""),
            listed("tequila-v0.10.0", ""),
            listed("tequila-v0.9.0", ""),
            listed("tequila-v1.0.0", r#","draft":true"#),
            listed("tequila-v1.0.0-beta.1", r#","prerelease":true"#),
            listed("tequila-v1.0/../x", ""),
        ];
        assert_eq!(found(&list).unwrap().tag_name, "tequila-v0.10.0");
        assert!(found(&list[..2]).is_none());
        let half = r#"{"tag_name":"tequila-v2.0.0","assets":[]}"#.to_owned();
        assert_eq!(found(&[half, listed("tequila-v0.8.1", "")]).unwrap().tag_name, "tequila-v0.8.1");
    }

    #[test]
    fn amer_offers_its_previews_only_when_asked_for() {
        let list = [listed("tequila-v1.0.0-beta.1", r#","prerelease":true"#), listed("tequila-v0.9.0", ""), listed("v2.0.0-beta.1", r#","prerelease":true"#)];
        let all = || serde_json::from_str(&format!("[{}]", list.join(","))).unwrap();
        assert_eq!(newest(all(), false).unwrap().tag_name, "tequila-v0.9.0");
        assert_eq!(newest(all(), true).unwrap().tag_name, "tequila-v1.0.0-beta.1");
        assert!(!crate::LaunchOptions::default().allow_dev_updates, "off until it is ticked");
    }

    #[test]
    fn amer_offers_a_newer_version_or_a_newer_build() {
        let of = |tag: &str, own| info(found(&[listed(tag, "")]).unwrap(), "0.8.1", own);
        assert!(of("tequila-v0.8.2", 0).update_available);
        assert!(of("tequila-v0.8.1", 19).update_available);
        assert!(!of("tequila-v0.8.1", 20).update_available);
        assert!(!of("tequila-v0.8.1", 0).update_available, "built by hand");
        assert!(!of("tequila-v0.8.0", 1).update_available);
        let update = of("tequila-v0.8.2", 0);
        assert_eq!(update.notes, "New.");
        assert!(allowed_update_url(update.asset_url.as_deref().unwrap()));
        assert!(update.checksums_url.unwrap().ends_with("/tequila-v0.8.2/SHA256SUMS.txt"));
    }

    #[test]
    fn amer_reads_the_feed_when_the_api_is_busy() {
        let link = |tag: &str| format!(r#"<link href="https://github.com/{REPO}/releases/tag/{tag}"/>"#);
        let feed = ["larp-v3.0.0", "v2.0.0", "tequila-v0.8.1", "tequila-v0.8.2", "tequila-v0.9.0-beta.1"].map(link).concat();
        let release = from_feed(&feed).unwrap();
        assert_eq!(release.tag_name, "tequila-v0.8.2");
        assert!(info(release, "0.8.1", 5).update_available);
        assert!(from_feed(&link("v2.0.0")).is_none());
    }
}
