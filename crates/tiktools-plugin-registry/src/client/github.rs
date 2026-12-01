use std::collections::BTreeMap;

use tiktools_plugin_package::Sha256Digest;

use super::{
    header, CatalogEntry, Deserialize, PackageDocument, RegistryClient, RegistryError,
    RegistrySource,
};
use crate::github::{encode_registry, parse_artifact_name, GitHubRepo};

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    published_at: Option<String>,
    assets: Vec<GitHubAsset>,
}

#[derive(Debug, Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
    size: u64,
    #[serde(default)]
    digest: Option<String>,
    #[serde(skip)]
    html_published_at: Option<String>,
}

impl RegistryClient {
    pub(super) async fn github_entries(
        &self,
        repo: &GitHubRepo,
    ) -> Result<Vec<CatalogEntry>, RegistryError> {
        let host_target = tiktools_plugin_api::manifest::current_target();
        let documents = self.github_documents(repo, None).await?;
        Ok(documents
            .into_iter()
            .filter_map(|document| {
                // Repositories often publish a subset of platforms. Offer the
                // newest release this host can actually install, so a plugin
                // whose latest version lacks a compatible artifact still
                // surfaces its older compatible versions instead of vanishing.
                let compatible = |release: &&crate::Release| {
                    release.artifacts.iter().any(|artifact| {
                        artifact.target == host_target || artifact.target == crate::ANY_TARGET
                    })
                };
                let release = document
                    .releases
                    .iter()
                    .filter(compatible)
                    .max_by_key(|release| release.semver())?;
                Some(CatalogEntry {
                    id: document.id.clone(),
                    name: document.name.clone(),
                    publisher: document.publisher.clone(),
                    description: document.description.clone(),
                    icon: None,
                    categories: Vec::new(),
                    tags: vec!["github".to_owned()],
                    latest: release.version.clone(),
                    runtime: release.runtime.clone(),
                    channel: release.channel.clone(),
                    updated_at: release.published_at,
                })
            })
            .collect())
    }

    pub(super) async fn github_package(
        &self,
        repo: &GitHubRepo,
        id: &str,
    ) -> Result<(RegistrySource, PackageDocument), RegistryError> {
        let mut documents = self.github_documents(repo, Some(id)).await?;
        let Some(document) = documents.pop() else {
            return Err(RegistryError::NotFound(id.to_owned()));
        };
        Ok((github_source(repo), document))
    }

    async fn github_documents(
        &self,
        repo: &GitHubRepo,
        wanted_id: Option<&str>,
    ) -> Result<Vec<PackageDocument>, RegistryError> {
        let releases = match self.github_api_releases(repo).await {
            Ok(releases) => releases,
            Err(api_error)
                if matches!(
                    api_error,
                    RegistryError::Status {
                        status: 401 | 403 | 429,
                        ..
                    }
                ) =>
            {
                match self.github_html_releases(repo).await {
                    Ok(releases) if !releases.is_empty() => releases,
                    _ => return Err(api_error),
                }
            }
            Err(error) => return Err(error),
        };
        let mut packages: BTreeMap<String, PackageDocument> = BTreeMap::new();
        for release in releases.into_iter().filter(|release| !release.draft) {
            let checksums = self.github_checksums(&release).await.unwrap_or_default();
            let mut by_plugin_version: BTreeMap<(String, String), crate::Release> = BTreeMap::new();
            for asset in &release.assets {
                let Some((id, version, target)) = parse_artifact_name(&asset.name) else {
                    continue;
                };
                if wanted_id.is_some_and(|wanted| wanted != id) {
                    continue;
                }
                let Some(digest) = asset_digest(asset).or_else(|| {
                    checksums
                        .get(&asset.name)
                        .and_then(|value| Sha256Digest::parse(value))
                }) else {
                    continue;
                };
                let runtime = if target == crate::ANY_TARGET {
                    "declarative"
                } else {
                    "process"
                };
                let entry = by_plugin_version
                    .entry((id.clone(), version.clone()))
                    .or_insert_with(|| crate::Release {
                        version: version.clone(),
                        channel: if release.prerelease {
                            crate::CHANNEL_BETA.to_owned()
                        } else {
                            crate::CHANNEL_STABLE.to_owned()
                        },
                        published_at: release
                            .published_at
                            .as_deref()
                            .or(asset.html_published_at.as_deref())
                            .and_then(parse_github_time)
                            .unwrap_or_default(),
                        yanked: false,
                        advisory: None,
                        runtime: runtime.to_owned(),
                        engines: BTreeMap::new(),
                        schema_version: 3,
                        protocol_version: crate::REGISTRY_PROTOCOL_VERSION,
                        abi_version: None,
                        permissions: Vec::new(),
                        capabilities: Vec::new(),
                        dependencies: BTreeMap::new(),
                        changelog: release.body.clone(),
                        artifacts: Vec::new(),
                    });
                entry.artifacts.push(crate::Artifact {
                    target,
                    url: asset.browser_download_url.clone(),
                    size: asset.size,
                    sha256: digest,
                    key_id: None,
                });
            }
            for ((id, version), release) in by_plugin_version {
                let document = packages
                    .entry(id.clone())
                    .or_insert_with(|| PackageDocument {
                        id: id.clone(),
                        name: id.clone(),
                        publisher: Some(repo.owner.clone()),
                        description: Some(format!(
                            "Plugin distributed through GitHub Releases at {}.",
                            repo.html_url()
                        )),
                        icon: None,
                        categories: Vec::new(),
                        tags: vec!["github".to_owned()],
                        homepage: Some(repo.html_url()),
                        repository: Some(repo.html_url()),
                        license: None,
                        screenshots: Vec::new(),
                        dist_tags: BTreeMap::new(),
                        releases: Vec::new(),
                    });
                document.releases.push(release);
                let _ = version;
            }
        }
        for document in packages.values_mut() {
            document.releases.sort_by_key(|release| release.semver());
            if let Some(latest) = document
                .releases
                .iter()
                .rev()
                .find(|release| release.channel == crate::CHANNEL_STABLE)
            {
                document
                    .dist_tags
                    .insert(crate::CHANNEL_STABLE.to_owned(), latest.version.clone());
            }
            if let Some(latest) = document.releases.last() {
                document
                    .dist_tags
                    .insert("latest".to_owned(), latest.version.clone());
            }
        }
        Ok(packages.into_values().collect())
    }

    async fn github_api_releases(
        &self,
        repo: &GitHubRepo,
    ) -> Result<Vec<GitHubRelease>, RegistryError> {
        let mut releases = Vec::new();
        for page in 1..=5 {
            let api = format!(
                "https://api.github.com/repos/{}/{}/releases?per_page=100&page={page}",
                repo.owner, repo.repo
            );
            let Some((bytes, _)) = self.get(&api, None).await? else {
                return Err(RegistryError::document(&api, "unexpected empty response"));
            };
            let page_releases: Vec<GitHubRelease> = serde_json::from_slice(&bytes)
                .map_err(|error| RegistryError::document("github releases", error))?;
            let complete = page_releases.len() < 100;
            releases.extend(page_releases);
            if complete {
                break;
            }
        }
        Ok(releases)
    }

    // Public GitHub HTML exposes the same asset digest metadata. This fallback
    // keeps public repositories usable when the unauthenticated API rate limit
    // is exhausted; authenticated/API responses remain the primary path.
    async fn github_html_releases(
        &self,
        repo: &GitHubRepo,
    ) -> Result<Vec<GitHubRelease>, RegistryError> {
        let index_url = format!("{}/releases", repo.html_url());
        let Some((bytes, _)) = self.get(&index_url, None).await? else {
            return Err(RegistryError::document(
                &index_url,
                "unexpected empty response",
            ));
        };
        let html = String::from_utf8_lossy(&bytes);
        let tags = parse_release_tags(&html, &repo.slug());
        let mut releases = Vec::new();
        for (tag, prerelease) in tags.into_iter().take(10) {
            let assets_url = format!(
                "{}/releases/expanded_assets/{}",
                repo.html_url(),
                path_segment(&tag)
            );
            let Ok(Some((bytes, _))) = self.get(&assets_url, None).await else {
                continue;
            };
            let html = String::from_utf8_lossy(&bytes);
            let mut assets = parse_expanded_assets(&html, repo, &tag);
            if assets.is_empty() {
                continue;
            }
            for asset in &mut assets {
                if let Some(size) = self.github_asset_size(&asset.browser_download_url).await {
                    asset.size = size;
                }
            }
            assets.retain(|asset| asset.size > 0);
            if assets.is_empty() {
                continue;
            }
            let published_at = assets
                .iter()
                .find_map(|asset| asset.html_published_at.clone());
            releases.push(GitHubRelease {
                body: None,
                draft: false,
                prerelease,
                published_at,
                assets,
            });
        }
        Ok(releases)
    }

    async fn github_asset_size(&self, url: &str) -> Option<u64> {
        let response = self
            .http
            .get(url)
            .header(header::RANGE, "bytes=0-0")
            .send()
            .await
            .ok()?;
        if !response.status().is_success() {
            return None;
        }
        response
            .headers()
            .get(header::CONTENT_RANGE)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.rsplit('/').next())
            .and_then(|value| value.parse().ok())
            .or_else(|| response.content_length())
    }

    async fn github_checksums(
        &self,
        release: &GitHubRelease,
    ) -> Result<BTreeMap<String, String>, RegistryError> {
        let needs_checksum = release
            .assets
            .iter()
            .any(|asset| asset.name.ends_with(".plugin") && asset_digest(asset).is_none());
        let mut output = BTreeMap::new();
        if !needs_checksum {
            return Ok(output);
        }
        let Some(asset) = release
            .assets
            .iter()
            .find(|asset| asset.name.eq_ignore_ascii_case("SHA256SUMS.txt"))
        else {
            return Ok(output);
        };
        let Some((bytes, _)) = self.get(&asset.browser_download_url, None).await? else {
            return Ok(output);
        };
        for line in String::from_utf8_lossy(&bytes).lines() {
            let mut parts = line.split_whitespace();
            let Some(hash) = parts.next() else { continue };
            let Some(name) = parts.next() else { continue };
            if Sha256Digest::parse(hash).is_some() {
                output.insert(name.trim_start_matches('*').to_owned(), hash.to_owned());
            }
        }
        Ok(output)
    }
}

fn parse_release_tags(html: &str, slug: &str) -> Vec<(String, bool)> {
    let prefix = format!("href=\"/{}/releases/tag/", slug.to_ascii_lowercase());
    let mut tags: Vec<(String, bool)> = Vec::new();
    let mut search = 0;
    while let Some(link_start) = find_ascii_case_insensitive(html, &prefix, search) {
        let start = link_start + prefix.len();
        let Some(end) = html[start..].find('"') else {
            break;
        };
        let tag = percent_decode(&html[start..start + end]);
        let section_end = find_ascii_case_insensitive(html, "<section id=\"release-", start + end)
            .unwrap_or(html.len());
        let prerelease = has_prerelease_label(&html[link_start..section_end]);
        if !tag.is_empty() && !tags.iter().any(|(existing, _)| existing == &tag) {
            tags.push((tag, prerelease));
        }
        search = start + end;
    }
    tags
}

fn parse_expanded_assets(html: &str, repo: &GitHubRepo, tag: &str) -> Vec<GitHubAsset> {
    let prefix = format!(
        "href=\"/{}/releases/download/{}/",
        repo.slug().to_ascii_lowercase(),
        path_segment(tag)
    );
    let mut assets = Vec::new();
    let mut search = 0;
    while let Some(link_start) = find_ascii_case_insensitive(html, &prefix, search) {
        let href_start = link_start + "href=\"".len();
        let Some(end) = html[href_start..].find('"') else {
            break;
        };
        let href = &html[href_start..href_start + end];
        search = href_start + end;
        let Some(name) = href.rsplit('/').next() else {
            continue;
        };
        if !name.ends_with(".plugin") && !name.eq_ignore_ascii_case("SHA256SUMS.txt") {
            continue;
        }
        let row_end = html[href_start..]
            .find("</li>")
            .map(|index| href_start + index)
            .unwrap_or(html.len());
        let row = &html[href_start..row_end];
        let digest = row.find("sha256:").and_then(|index| {
            let start = index + "sha256:".len();
            row.get(start..start + 64)
                .map(|hex| format!("sha256:{hex}"))
        });
        let html_published_at = row.find("datetime=\"").and_then(|index| {
            let start = index + "datetime=\"".len();
            row[start..]
                .find('"')
                .map(|end| row[start..start + end].to_owned())
        });
        assets.push(GitHubAsset {
            name: name.to_owned(),
            browser_download_url: format!("https://github.com{href}"),
            size: 0,
            digest,
            html_published_at,
        });
    }
    assets
}

fn has_prerelease_label(section: &str) -> bool {
    let mut search = 0;
    while let Some(index) = find_ascii_case_insensitive(section, "pre-release", search) {
        let before = &section[index.saturating_sub(512)..index];
        if find_ascii_case_insensitive(before, "label--warning", 0).is_some() {
            return true;
        }
        search = index + "pre-release".len();
    }
    false
}

fn find_ascii_case_insensitive(haystack: &str, needle: &str, from: usize) -> Option<usize> {
    let haystack = haystack.as_bytes();
    let needle = needle.as_bytes();
    if needle.is_empty() || from > haystack.len() || needle.len() > haystack.len() - from {
        return None;
    }
    let last = haystack.len() - needle.len();
    (from..=last).find(|index| haystack[*index..*index + needle.len()].eq_ignore_ascii_case(needle))
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let (Some(high), Some(low)) =
                (hex_value(bytes[index + 1]), hex_value(bytes[index + 2]))
            {
                output.push((high << 4) | low);
                index += 3;
                continue;
            }
        }
        output.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&output).into_owned()
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn path_segment(value: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut output = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            output.push(byte as char);
        } else {
            output.push('%');
            output.push(HEX[(byte >> 4) as usize] as char);
            output.push(HEX[(byte & 0x0f) as usize] as char);
        }
    }
    output
}

fn github_source(repo: &GitHubRepo) -> RegistrySource {
    RegistrySource {
        name: encode_registry(repo),
        url: "https://github.com".to_owned(),
        enabled: true,
        priority: -100,
        scopes: Vec::new(),
        root_keys: Vec::new(),
        builtin: false,
        cloud_origin: None,
    }
}

fn asset_digest(asset: &GitHubAsset) -> Option<Sha256Digest> {
    let digest = asset.digest.as_deref()?.strip_prefix("sha256:")?;
    Sha256Digest::parse(digest)
}

fn parse_github_time(value: &str) -> Option<u64> {
    // GitHub uses RFC3339 UTC (`2026-01-02T03:04:05Z`). Keep this small
    // parser dependency-free; catalog dates are informational metadata.
    let date = value.get(..10)?;
    let time = value.get(11..19)?;
    let mut date_parts = date.split('-');
    let year: i64 = date_parts.next()?.parse().ok()?;
    let month: i64 = date_parts.next()?.parse().ok()?;
    let day: i64 = date_parts.next()?.parse().ok()?;
    let mut time_parts = time.split(':');
    let hour: u64 = time_parts.next()?.parse().ok()?;
    let minute: u64 = time_parts.next()?.parse().ok()?;
    let second: u64 = time_parts.next()?.parse().ok()?;
    let days = days_from_civil(year, month as u32, day as u32);
    Some((days as u64) * 86_400 + hour * 3_600 + minute * 60 + second)
}

fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let yoe = year - era * 400;
    let mp = (month as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_github_timestamps() {
        assert_eq!(parse_github_time("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_github_time("1970-01-02T00:00:00Z"), Some(86_400));
    }

    #[test]
    fn parses_mixed_case_encoded_prerelease_tags() {
        let html = concat!(
            "<section id=\"release-v1-beta\">",
            "<a href=\"/Owner/Repo/releases/tag/v1%2Fbeta\">v1/beta</a>",
            "<span class=\"Label Label--warning Label--large\">Pre-release</span>",
            "</section>"
        );
        assert_eq!(
            parse_release_tags(html, "owner/repo"),
            vec![("v1/beta".to_owned(), true)]
        );
    }

    #[test]
    fn stable_release_notes_mentioning_prerelease_stay_stable() {
        let html = concat!(
            "<section id=\"release-v1\">",
            "<a href=\"/Owner/Repo/releases/tag/v1\">v1</a>",
            "<article>This no longer requires the pre-release channel.</article>",
            "</section>"
        );
        assert_eq!(
            parse_release_tags(html, "owner/repo"),
            vec![("v1".to_owned(), false)]
        );
    }

    #[test]
    fn parses_plugin_and_checksum_assets_from_expanded_html() {
        let repo = GitHubRepo {
            owner: "owner".to_owned(),
            repo: "repo".to_owned(),
        };
        let digest = "a".repeat(64);
        let html = format!(
            concat!(
                "<li><a href=\"/Owner/Repo/releases/download/v1%2Fbeta/test-1.0.0.plugin\">x</a>",
                "<span>sha256:{digest}</span><relative-time datetime=\"2026-01-02T00:00:00Z\"></relative-time></li>",
                "<li><a href=\"/Owner/Repo/releases/download/v1%2Fbeta/SHA256SUMS.txt\">sums</a></li>"
            ),
            digest = digest,
        );
        let assets = parse_expanded_assets(&html, &repo, "v1/beta");
        assert_eq!(assets.len(), 2);
        assert_eq!(assets[0].name, "test-1.0.0.plugin");
        assert_eq!(assets[0].digest, Some(format!("sha256:{}", "a".repeat(64))));
        assert_eq!(assets[1].name, "SHA256SUMS.txt");
    }
}
