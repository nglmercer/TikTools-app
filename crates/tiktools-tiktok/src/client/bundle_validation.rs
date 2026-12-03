//! Structural and integrity validation for the remote signing bundle.
//!
//! The bundle is executable JavaScript. A successful download is therefore not enough evidence
//! to run it: the bytes must either match a pinned digest or at least expose the exact obfuscated
//! VM entry points the embedded signer knows how to call.
use base64::{engine::general_purpose::STANDARD, Engine};
use flate2::read::DeflateDecoder;
use regex::Regex;
use sha2::{Digest, Sha256};
use std::{collections::HashMap, io::Read};

pub(in super::super) const MAX_BUNDLE_BYTES: usize = 8 * 1024 * 1024;
const MAX_VM_BYTECODE_BYTES: usize = 16 * 1024 * 1024;
/// Digest measured from the immutable upstream `webmssdk/1.0.0.388/webmssdk.js` artifact.
pub(in super::super) const WEBMSSDK_1_0_0_388_SHA256: &str =
    "dee22566273d398e074df6db40f39cfd827f6b8efd6fc382de03c44c501299ac";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in super::super) struct BundleIdentity {
    pub(in super::super) sha256: String,
    pub(in super::super) bytes: usize,
    pub(in super::super) compressed_bytecode_bytes: usize,
    pub(in super::super) bytecode_bytes: usize,
    pub(in super::super) frontier_sign_offset: usize,
    pub(in super::super) register_ws_signer_offset: usize,
}

#[derive(Debug, thiserror::Error)]
pub(in super::super) enum BundleValidationError {
    #[error("bundle size {0} is outside the 1..={MAX_BUNDLE_BYTES} byte limit")]
    InvalidSize(usize),
    #[error("expected bundle sha256 must be 64 lowercase hexadecimal characters")]
    InvalidExpectedHash,
    #[error("bundle sha256 mismatch: expected {expected}, got {actual}")]
    HashMismatch { expected: String, actual: String },
    #[error("bundle is not valid UTF-8")]
    InvalidUtf8,
    #[error("unsupported bundle: compressed VM bytecode was not found")]
    MissingVmPayload,
    #[error("unsupported bundle: compressed VM payload is not valid base64/raw-deflate")]
    InvalidVmPayload,
    #[error("unsupported bundle: compressed VM payload exceeds the safety limit")]
    VmPayloadTooLarge,
    #[error("unsupported bundle: missing required {0} VM entry point")]
    MissingEntryPoint(&'static str),
}

pub(in super::super) fn validate_bundle(
    bytes: &[u8],
    expected_sha256: Option<&str>,
) -> Result<BundleIdentity, BundleValidationError> {
    if bytes.is_empty() || bytes.len() > MAX_BUNDLE_BYTES {
        return Err(BundleValidationError::InvalidSize(bytes.len()));
    }
    let sha256 = hex_lower(&Sha256::digest(bytes));
    if let Some(expected) = expected_sha256 {
        if expected.len() != 64
            || !expected
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(BundleValidationError::InvalidExpectedHash);
        }
        if expected != sha256 {
            return Err(BundleValidationError::HashMismatch {
                expected: expected.to_owned(),
                actual: sha256,
            });
        }
    }

    let text = std::str::from_utf8(bytes).map_err(|_| BundleValidationError::InvalidUtf8)?;
    let payload = Regex::new(r#"var C=\{\},I=dwInfl\.dwAbA\(D\("([A-Za-z0-9+/=]+)"\)\)"#)
        .expect("bundle VM payload regex")
        .captures(text)
        .and_then(|captures| captures.get(1))
        .ok_or(BundleValidationError::MissingVmPayload)?
        .as_str();
    let compressed = STANDARD
        .decode(payload)
        .map_err(|_| BundleValidationError::InvalidVmPayload)?;
    let mut bytecode = Vec::new();
    DeflateDecoder::new(&compressed[..])
        .take((MAX_VM_BYTECODE_BYTES + 1) as u64)
        .read_to_end(&mut bytecode)
        .map_err(|_| BundleValidationError::InvalidVmPayload)?;
    if bytecode.len() > MAX_VM_BYTECODE_BYTES {
        return Err(BundleValidationError::VmPayloadTooLarge);
    }

    let functions = Regex::new(
        r#"function ([A-Za-z_$][\w$]*)\([^)]*\)\{return L\((\d+),t,this,arguments,0,(\d+)\)\}"#,
    )
    .expect("bundle VM function regex")
    .captures_iter(text)
    .filter_map(|captures| {
        let name = captures.get(1)?.as_str();
        let offset = captures.get(2)?.as_str().parse::<usize>().ok()?;
        Some((name.to_owned(), offset))
    })
    .collect::<HashMap<_, _>>();
    let assignments =
        Regex::new(r#"prototype\.(frontierSign|registerWsSigner)=([A-Za-z_$][\w$]*)"#)
            .expect("bundle VM assignment regex")
            .captures_iter(text)
            .filter_map(|captures| {
                let entry = captures.get(1)?.as_str();
                let function = captures.get(2)?.as_str();
                Some((entry, function))
            })
            .collect::<HashMap<_, _>>();
    let offset = |entry: &'static str| {
        assignments
            .get(entry)
            .and_then(|function| functions.get(*function))
            .copied()
            .ok_or(BundleValidationError::MissingEntryPoint(entry))
    };

    Ok(BundleIdentity {
        sha256,
        bytes: bytes.len(),
        compressed_bytecode_bytes: compressed.len(),
        bytecode_bytes: bytecode.len(),
        frontier_sign_offset: offset("frontierSign")?,
        register_ws_signer_offset: offset("registerWsSigner")?,
    })
}

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(HEX[usize::from(byte >> 4)] as char);
        output.push(HEX[usize::from(byte & 0x0f)] as char);
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{write::DeflateEncoder, Compression};
    use std::io::Write;

    fn valid_bundle() -> Vec<u8> {
        let mut encoder = DeflateEncoder::new(Vec::new(), Compression::fast());
        encoder.write_all(b"vm bytecode").unwrap();
        let compressed = encoder.finish().unwrap();
        let encoded = STANDARD.encode(compressed);
        format!(
            "var C={{}},I=dwInfl.dwAbA(D(\"{encoded}\"));\
             function fa(){{return L(123,t,this,arguments,0,25)}}\
             function fb(){{return L(456,t,this,arguments,0,31)}}\
             a.prototype.frontierSign=fa;b.prototype.registerWsSigner=fb;"
        )
        .into_bytes()
    }

    #[test]
    fn validates_integrity_and_required_entry_points() {
        let bundle = valid_bundle();
        let sha256 = hex_lower(&Sha256::digest(&bundle));
        let identity = validate_bundle(&bundle, Some(&sha256)).unwrap();
        assert_eq!(identity.sha256, sha256);
        assert_eq!(identity.bytes, bundle.len());
        assert_eq!(identity.bytecode_bytes, 11);
        assert_eq!(identity.frontier_sign_offset, 123);
        assert_eq!(identity.register_ws_signer_offset, 456);
    }

    #[test]
    fn rejects_hash_mismatch_and_missing_entry_points() {
        let bundle = valid_bundle();
        assert!(matches!(
            validate_bundle(&bundle, Some(&"0".repeat(64))),
            Err(BundleValidationError::HashMismatch { .. })
        ));
        let incomplete = String::from_utf8(valid_bundle())
            .unwrap()
            .replace("b.prototype.registerWsSigner=fb;", "");
        assert!(matches!(
            validate_bundle(incomplete.as_bytes(), None),
            Err(BundleValidationError::MissingEntryPoint("registerWsSigner"))
        ));
    }
}
