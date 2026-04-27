//! GitHub Releases: check latest version against this build (see `CARGO_PKG_REPOSITORY`).

use std::cmp::Ordering;

use anyhow::{bail, Context, Result};
use semver::Version;
use serde::Deserialize;
use ureq::Error as UreqError;

const GITHUB_API_LATEST: &str = "https://api.github.com/repos";

/// Latest published release from the GitHub API (`/releases/latest`).
#[derive(Debug, Deserialize)]
pub struct LatestRelease {
    pub tag_name: String,
    pub html_url: String,
}

/// Outcome of comparing this binary's version to GitHub's latest tag.
#[derive(Debug)]
pub enum ReleaseStatus {
    /// Same as latest published tag.
    UpToDate,
    /// GitHub has a newer semver than this build.
    NewerAvailable,
    /// This build's version is greater than the latest GitHub tag (e.g. dev build).
    AheadOfPublished,
}

#[derive(Debug)]
pub struct VersionCheck {
    pub current: Version,
    pub latest: Version,
    pub latest_tag: String,
    pub release_url: String,
    pub status: ReleaseStatus,
}

/// Parse `owner` and `repo` from a `Cargo.toml` `[package] repository` URL (GitHub only).
pub fn parse_github_owner_repo(repository: &str) -> Option<(String, String)> {
    let t = repository.trim().trim_end_matches('/');

    let path = if let Some(r) = t.strip_prefix("https://github.com/") {
        r.strip_suffix(".git").unwrap_or(r)
    } else if let Some(r) = t.strip_prefix("http://github.com/") {
        r.strip_suffix(".git").unwrap_or(r)
    } else if let Some(r) = t.strip_prefix("git@github.com:") {
        r.strip_suffix(".git").unwrap_or(r)
    } else {
        return None;
    };

    let mut parts = path.split('/').filter(|s| !s.is_empty());
    let owner = parts.next()?.to_string();
    let repo = parts.next()?.to_string();
    if owner.is_empty() || repo.is_empty() {
        return None;
    }
    Some((owner, repo))
}

fn version_from_tag(tag: &str) -> Result<Version> {
    let s = tag.strip_prefix('v').unwrap_or(tag).trim();
    Version::parse(s).with_context(|| format!("Could not parse version from tag {:?}", tag))
}

/// `repository` is typically `env!("CARGO_PKG_REPOSITORY")`.
pub fn check_latest_release(repository: &str, current_version: &str) -> Result<VersionCheck> {
    let (owner, repo) = parse_github_owner_repo(repository).with_context(|| {
        format!(
            "Could not parse GitHub owner/repo from repository URL {:?}. \
             Set [package] repository in Cargo.toml to a github.com URL.",
            repository
        )
    })?;

    let release = fetch_latest_release(&owner, &repo)?;
    let latest = version_from_tag(&release.tag_name)?;
    let current = Version::parse(current_version)
        .with_context(|| format!("Invalid current version {:?}", current_version))?;

    let status = match current.cmp(&latest) {
        Ordering::Less => ReleaseStatus::NewerAvailable,
        Ordering::Equal => ReleaseStatus::UpToDate,
        Ordering::Greater => ReleaseStatus::AheadOfPublished,
    };

    Ok(VersionCheck {
        current,
        latest,
        latest_tag: release.tag_name,
        release_url: release.html_url,
        status,
    })
}

/// GET `/repos/{owner}/{repo}/releases/latest`. Requires a `User-Agent` (GitHub returns 403 otherwise).
pub fn fetch_latest_release(owner: &str, repo: &str) -> Result<LatestRelease> {
    let url = format!("{GITHUB_API_LATEST}/{owner}/{repo}/releases/latest");
    let ua = format!(
        "locasta/{} (Rust; +{})",
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_REPOSITORY")
    );

    let resp = ureq::get(&url)
        .set("Accept", "application/vnd.github+json")
        .set("User-Agent", &ua)
        .call()
        .map_err(|e| match e {
            UreqError::Status(404, _) => anyhow::anyhow!(
                "No published GitHub Release for {owner}/{repo} (404).\n\
                 Publish one at https://github.com/{owner}/{repo}/releases \
                 or fix `[package] repository` in Cargo.toml."
            ),
            e => anyhow::anyhow!("GitHub API request failed for {}: {}", url, e),
        })?;

    let status = resp.status();
    if !(200..300).contains(&status) {
        bail!(
            "GitHub API returned HTTP {} for {}. Body may contain rate-limit or auth details.",
            status,
            url
        );
    }

    let body = resp
        .into_string()
        .context("Could not read GitHub API response body")?;

    serde_json::from_str::<LatestRelease>(&body).context("Could not parse GitHub release JSON")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_https_url() {
        assert_eq!(
            parse_github_owner_repo("https://github.com/foo/bar"),
            Some(("foo".into(), "bar".into()))
        );
        assert_eq!(
            parse_github_owner_repo("https://github.com/foo/bar.git"),
            Some(("foo".into(), "bar".into()))
        );
    }

    #[test]
    fn parse_git_ssh() {
        assert_eq!(
            parse_github_owner_repo("git@github.com:foo/bar.git"),
            Some(("foo".into(), "bar".into()))
        );
    }

    #[test]
    fn version_from_tag_strips_v() {
        assert_eq!(version_from_tag("v1.2.3").unwrap(), Version::new(1, 2, 3));
        assert_eq!(version_from_tag("0.2.0").unwrap(), Version::new(0, 2, 0));
    }
}
