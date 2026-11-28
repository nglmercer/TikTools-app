use std::collections::BTreeMap;

use tiktools_plugin_package::Sha256Digest;

use super::*;
use crate::github::{GitHubRepo, encode_registry, parse_artifact_name};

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
}

impl RegistryClient {
    pub(super) async fn github_entries(
        &self,
        repo: &GitHubRepo,
    ) -> Result<Vec<CatalogEntry>, RegistryError> {
        let documents = self.github_documents(repo, None).await?;
        Ok(documents
            .into_iter()
            .filter_map(|document| {
                let release = document
                    .releases
                    .iter()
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
}
