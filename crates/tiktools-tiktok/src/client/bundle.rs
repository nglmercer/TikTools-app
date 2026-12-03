//! Signer source overrides, bounded downloads and cache replacement.
use super::{
    bundle_validation::{validate_bundle, MAX_BUNDLE_BYTES, WEBMSSDK_1_0_0_388_SHA256},
    config::{default_preset, DEFAULT_BUNDLE_URL},
};
use crate::{retry, NativeTikTokConfig, TikTokError};
use std::{path::Path, time::Duration};

pub(in super::super) async fn load_signing_bundle(
    config: &NativeTikTokConfig,
) -> Result<String, TikTokError> {
    if let Some(path) = config.bundle_path.as_deref() {
        let source = read_bundle(path).await?;
        validate_source(source.as_bytes(), config, false)?;
        return Ok(source);
    }
    if let Some(path) = config.bundle_cache_path.as_deref() {
        if path.is_file() {
            match read_bundle(path).await {
                Ok(source) => match validate_source(source.as_bytes(), config, true) {
                    Ok(()) => return Ok(source),
                    Err(error) => {
                        tracing::warn!(%error, path=%path.display(), "cached signing bundle failed validation; downloading a replacement")
                    }
                },
                Err(error) => {
                    tracing::warn!(%error, path=%path.display(), "cached signing bundle could not be read; downloading a replacement")
                }
            }
        }
    }
    let client = tiktools_plugin_sdk::http::client_builder()
        .map_err(TikTokError::Bundle)?
        .user_agent(default_preset().user_agent())
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|error| TikTokError::Bundle(error.to_string()))?;
    let response = client
        .get(&config.bundle_url)
        .send()
        .await
        .map_err(|error| TikTokError::Bundle(error.to_string()))?;
    if response.status().as_u16() == 429 {
        return Err(TikTokError::RateLimited {
            retry_after: retry::retry_after(
                response.headers().get(reqwest::header::RETRY_AFTER),
                std::time::SystemTime::now(),
            ),
        });
    }
    if response.status().is_server_error() {
        return Err(TikTokError::RetryableTransport(format!(
            "bundle endpoint returned HTTP {}",
            response.status().as_u16()
        )));
    }
    if !response.status().is_success() {
        return Err(TikTokError::Bundle(format!(
            "bundle download returned HTTP {}",
            response.status().as_u16()
        )));
    }
    let bytes = read_limited_response(response, MAX_BUNDLE_BYTES).await?;
    validate_source(&bytes, config, true)?;
    let source = String::from_utf8(bytes.to_vec())
        .map_err(|_| TikTokError::Bundle("downloaded bundle is not UTF-8".to_owned()))?;
    if let Some(path) = config.bundle_cache_path.as_deref() {
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|error| TikTokError::Bundle(error.to_string()))?;
        }
        let temporary = path.with_extension("download");
        let written = match tokio::fs::write(&temporary, source.as_bytes()).await {
            Ok(()) => tokio::fs::rename(&temporary, path).await,
            Err(error) => Err(error),
        };
        if let Err(error) = written {
            // Never leave a partial `*.download` file behind the cache.
            let _ = tokio::fs::remove_file(&temporary).await;
            return Err(TikTokError::Bundle(error.to_string()));
        }
    }
    Ok(source)
}

fn expected_bundle_hash(config: &NativeTikTokConfig, pin_official: bool) -> Option<String> {
    if let Ok(hash) = std::env::var("TIKTOOLS_TIKTOK_BUNDLE_SHA256") {
        let hash = hash.trim();
        if !hash.is_empty() {
            return Some(hash.to_owned());
        }
    }
    (pin_official && config.bundle_url == DEFAULT_BUNDLE_URL)
        .then(|| WEBMSSDK_1_0_0_388_SHA256.to_owned())
}

fn validate_source(
    bytes: &[u8],
    config: &NativeTikTokConfig,
    pin_official: bool,
) -> Result<(), TikTokError> {
    let identity = validate_bundle(bytes, expected_bundle_hash(config, pin_official).as_deref())
        .map_err(|error| TikTokError::Bundle(error.to_string()))?;
    tracing::debug!(
        sha256 = %identity.sha256,
        bytes = identity.bytes,
        compressed_bytecode_bytes = identity.compressed_bytecode_bytes,
        bytecode_bytes = identity.bytecode_bytes,
        frontier_sign_offset = identity.frontier_sign_offset,
        register_ws_signer_offset = identity.register_ws_signer_offset,
        "validated TikTok signing bundle"
    );
    Ok(())
}

pub(in super::super) async fn read_limited_response(
    mut response: reqwest::Response,
    max_bytes: usize,
) -> Result<Vec<u8>, TikTokError> {
    if response
        .content_length()
        .is_some_and(|length| length > max_bytes as u64)
    {
        return Err(TikTokError::Bundle(format!(
            "downloaded response exceeds the {max_bytes} byte limit"
        )));
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| TikTokError::Bundle(error.to_string()))?
    {
        if bytes.len().saturating_add(chunk.len()) > max_bytes {
            return Err(TikTokError::Bundle(format!(
                "downloaded response exceeds the {max_bytes} byte limit"
            )));
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

pub(in super::super) async fn read_bundle(path: &Path) -> Result<String, TikTokError> {
    let display = path.display().to_string();
    let path = path.to_owned();
    tokio::task::spawn_blocking(move || {
        let metadata = std::fs::metadata(&path)
            .map_err(|error| TikTokError::Bundle(format!("{display}: {error}")))?;
        if metadata.len() == 0 || metadata.len() > MAX_BUNDLE_BYTES as u64 {
            return Err(TikTokError::Bundle(format!(
                "{display}: bundle size {} is outside the 1..={MAX_BUNDLE_BYTES} byte limit",
                metadata.len()
            )));
        }
        let bytes = std::fs::read(&path)
            .map_err(|error| TikTokError::Bundle(format!("{display}: {error}")))?;
        String::from_utf8(bytes)
            .map_err(|_| TikTokError::Bundle(format!("{display}: bundle is not UTF-8")))
    })
    .await
    .map_err(|error| TikTokError::Task(error.to_string()))?
}
