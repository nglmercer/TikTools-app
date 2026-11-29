//! GitHub Releases as an ephemeral catalog source.
//!
//! The adapter intentionally reuses normal catalog/registry models. A GitHub
//! repository is encoded in the registry field so search results, details and
//! installation can use the existing product flow without extra UI components.

use url::Url;

pub const GITHUB_REGISTRY_PREFIX: &str = "gh-";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitHubRepo {
    pub owner: String,
    pub repo: String,
}

impl GitHubRepo {
    pub fn slug(&self) -> String {
        format!("{}/{}", self.owner, self.repo)
    }

    pub fn html_url(&self) -> String {
        format!("https://github.com/{}", self.slug())
    }
}

pub fn encode_registry(repo: &GitHubRepo) -> String {
    format!(
        "{}{}",
        GITHUB_REGISTRY_PREFIX,
        hex_encode(repo.slug().as_bytes())
    )
}

pub fn decode_registry(value: &str) -> Option<GitHubRepo> {
    let hex = value.strip_prefix(GITHUB_REGISTRY_PREFIX)?;
    let bytes = hex_decode(hex)?;
    let slug = String::from_utf8(bytes).ok()?;
    parse_owner_repo(&slug)
}

pub fn is_github_registry(value: &str) -> bool {
    decode_registry(value).is_some()
}

pub fn parse_query(value: &str) -> Option<GitHubRepo> {
    let value = value.trim();
    if value.is_empty() || value.len() > 512 || value.split_whitespace().count() != 1 {
        return None;
    }
    if let Some(rest) = value.strip_prefix("github:") {
        return parse_owner_repo(rest);
    }
    if let Ok(url) = Url::parse(value) {
        if matches!(url.scheme(), "https" | "http")
            && matches!(url.host_str(), Some("github.com" | "www.github.com"))
        {
            let path = url.path().trim_matches('/');
            return parse_owner_repo(path);
        }
        return None;
    }
    parse_owner_repo(value.strip_prefix("github.com/").unwrap_or(value))
}

fn parse_owner_repo(value: &str) -> Option<GitHubRepo> {
    let mut parts = value.trim_matches('/').split('/');
    let owner = parts.next()?;
    let repo = parts.next()?;
    if owner.is_empty() || repo.is_empty() || !valid_owner(owner) || !valid_repo(repo) {
        return None;
    }
    Some(GitHubRepo {
        owner: owner.to_ascii_lowercase(),
        repo: repo.to_ascii_lowercase(),
    })
}

fn valid_owner(value: &str) -> bool {
    value.len() <= 100
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

fn valid_repo(value: &str) -> bool {
    value.len() <= 100
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 0x0f) as usize] as char);
    }
    output
}

fn hex_decode(value: &str) -> Option<Vec<u8>> {
    if !value.len().is_multiple_of(2) || value.len() > 512 {
        return None;
    }
    let nibble = |byte: u8| -> Option<u8> {
        match byte {
            b'0'..=b'9' => Some(byte - b'0'),
            b'a'..=b'f' => Some(byte - b'a' + 10),
            _ => None,
        }
    };
    value
        .as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| Some((nibble(pair[0])? << 4) | nibble(pair[1])?))
        .collect()
}

/// Parse artifact names emitted by the plugin packager:
/// `<id>-<version>-<target>.plugin` or `<id>-<version>.plugin`.
pub fn parse_artifact_name(name: &str) -> Option<(String, String, String)> {
    const TARGETS: &[&str] = &[
        "win32-x64-msvc",
        "win32-arm64-msvc",
        "linux-x64-gnu",
        "linux-arm64-gnu",
    ];
    let base = name.strip_suffix(".plugin")?;
    let (base, target) = TARGETS
        .iter()
        .find_map(|target| {
            base.strip_suffix(&format!("-{target}"))
                .map(|base| (base, (*target).to_owned()))
        })
        .unwrap_or((base, "any".to_owned()));
    for (index, _) in base
        .match_indices('-')
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
    {
        let version = &base[index + 1..];
        if version.as_bytes().first().is_some_and(u8::is_ascii_digit)
            && semver::Version::parse(version).is_ok()
        {
            let id = &base[..index];
            if tiktools_plugin_api::manifest::is_valid_plugin_id(id) {
                return Some((id.to_owned(), version.to_owned(), target));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_supported_repository_inputs() {
        for input in [
            "nglmercer/plugins-example-tiktools",
            "github:nglmercer/plugins-example-tiktools",
            "github.com/nglmercer/plugins-example-tiktools",
            "https://github.com/nglmercer/plugins-example-tiktools",
            "https://github.com/nglmercer/plugins-example-tiktools/releases/tag/v0.2.0",
        ] {
            assert_eq!(
                parse_query(input).unwrap().slug(),
                "nglmercer/plugins-example-tiktools"
            );
        }
        assert!(parse_query("not a repo").is_none());
        assert!(parse_query("https://example.com/a/b").is_none());
    }

    #[test]
    fn registry_encoding_round_trips_without_slashes() {
        let repo = parse_query("nglmercer/plugins-example-tiktools").unwrap();
        let encoded = encode_registry(&repo);
        assert!(!encoded.contains('/'));
        assert_eq!(decode_registry(&encoded).unwrap(), repo);
    }

    #[test]
    fn parses_packager_artifact_names() {
        assert_eq!(
            parse_artifact_name("tts-0.2.0-linux-x64-gnu.plugin"),
            Some(("tts".into(), "0.2.0".into(), "linux-x64-gnu".into()))
        );
        assert_eq!(
            parse_artifact_name("acme.tools-1.0.0.plugin"),
            Some(("acme.tools".into(), "1.0.0".into(), "any".into()))
        );
        assert!(parse_artifact_name("README.md").is_none());
    }
}
