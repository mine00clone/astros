//! Sui Ed25519 signature support for Astros API Key generation
//!
//! This module implements Sui's personal message signing specification:
//! - Intent: PersonalMessage (IntentScope = 3)
//! - Encoding: BCS ULEB128 for message length
//! - Hash: Blake2b-256
//! - Signature format: flag(1) + signature(64) + pubkey(32) → Base64

use anyhow::{anyhow, bail, Context, Result};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use blake2::digest::{Update, VariableOutput};
use blake2::Blake2bVar;
use ed25519_dalek::{Signer, SigningKey};

const ED25519_SCHEME_FLAG: u8 = 0x00;

/// Sui personal message intent (documented as [3,0,0])
/// PersonalMessage = 3 in IntentScope enum
const INTENT_PERSONAL_MESSAGE: [u8; 3] = [3, 0, 0];

pub struct SuiEd25519 {
    signing: SigningKey,
    pub address: String,
}

impl SuiEd25519 {
    /// Create from Sui private key (suiprivkey1... bech32 or Base64 format)
    pub fn from_private_key_str(private_key: &str) -> Result<Self> {
        let (scheme, seed32) = decode_sui_private_key(private_key)?;
        if scheme != ED25519_SCHEME_FLAG {
            bail!("unsupported key scheme flag: {scheme} (only ed25519=0 supported)");
        }
        let signing = SigningKey::from_bytes(&seed32);
        let pubkey = signing.verifying_key().to_bytes();
        let address = derive_sui_address_ed25519(&pubkey);
        Ok(Self { signing, address })
    }

    /// Sign personal message compatible with Sui SDK's signPersonalMessage
    /// Returns base64(flag(0x00) + signature(64) + pubkey(32))
    pub fn sign_personal_message_base64(&self, message: &str) -> Result<String> {
        let msg_bytes = message.as_bytes();

        // Build intent message: intent(3) || BCS_len(msg) || msg
        let mut to_hash = Vec::with_capacity(3 + 10 + msg_bytes.len());
        to_hash.extend_from_slice(&INTENT_PERSONAL_MESSAGE);
        to_hash.extend_from_slice(&bcs_uleb128_len(msg_bytes.len()));
        to_hash.extend_from_slice(msg_bytes);

        // Blake2b-256 hash
        let digest32 = blake2b256(&to_hash);

        // Ed25519 sign the digest
        let sig = self.signing.sign(&digest32);
        let sig_bytes = sig.to_bytes();
        let pubkey = self.signing.verifying_key().to_bytes();

        // Construct: flag || signature || pubkey
        let mut out = Vec::with_capacity(1 + 64 + 32);
        out.push(ED25519_SCHEME_FLAG);
        out.extend_from_slice(&sig_bytes);
        out.extend_from_slice(&pubkey);

        Ok(B64.encode(out))
    }
}

/// Create API Key message (exact format from Astros documentation)
pub fn msg_create_api_key(label: &str, timestamp_ms: i64) -> String {
    format!("Create API Key\nLabel: {label}\nTimestamp: {timestamp_ms}")
}

/// List API Keys message
pub fn msg_list_api_keys(timestamp_ms: i64) -> String {
    format!("List API Keys\nTimestamp: {timestamp_ms}")
}

/// Delete API Key message
pub fn msg_delete_api_key(api_key: &str, timestamp_ms: i64) -> String {
    format!("Delete API Key\nAPI Key: {api_key}\nTimestamp: {timestamp_ms}")
}

/// Derive Sui address from Ed25519 public key
/// Address = 0x + blake2b256(flag(0x00) + pubkey(32))
pub fn derive_sui_address_ed25519(pubkey_32: &[u8; 32]) -> String {
    let mut data = [0u8; 33];
    data[0] = ED25519_SCHEME_FLAG;
    data[1..].copy_from_slice(pubkey_32);
    let h = blake2b256(&data);
    format!("0x{}", hex::encode(h))
}

fn blake2b256(data: &[u8]) -> [u8; 32] {
    let mut hasher = Blake2bVar::new(32).expect("blake2b init");
    hasher.update(data);
    let mut out = [0u8; 32];
    hasher.finalize_variable(&mut out).expect("blake2b finalize");
    out
}

/// BCS ULEB128 encoding for length
fn bcs_uleb128_len(len: usize) -> Vec<u8> {
    let mut x = len as u64;
    let mut out = vec![];
    loop {
        let mut byte = (x & 0x7f) as u8;
        x >>= 7;
        if x != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if x == 0 {
            break;
        }
    }
    out
}

/// Decode Sui private key from bech32 (suiprivkey1...) or base64 format
fn decode_sui_private_key(s: &str) -> Result<(u8, [u8; 32])> {
    let s = s.trim();

    if s.starts_with("suiprivkey1") {
        // bech32 decode (bech32 v0.11 API)
        let (hrp, data) = bech32::decode(s).context("bech32 decode failed")?;
        if hrp.as_str() != "suiprivkey" {
            bail!("unexpected bech32 hrp: {}", hrp);
        }
        // In bech32 v0.11, decode() already returns Vec<u8>
        return parse_key_bytes(&data);
    }

    // base64 decode
    let raw = B64
        .decode(s)
        .with_context(|| "base64 decode failed (is it a valid Sui private key?)")?;
    parse_key_bytes(&raw)
}

/// Parse key bytes to extract scheme flag and 32-byte seed
fn parse_key_bytes(raw: &[u8]) -> Result<(u8, [u8; 32])> {
    match raw.len() {
        33 => {
            let scheme = raw[0];
            let mut seed = [0u8; 32];
            seed.copy_from_slice(&raw[1..33]);
            Ok((scheme, seed))
        }
        32 => {
            // Assume Ed25519 if no scheme flag
            let scheme = ED25519_SCHEME_FLAG;
            let mut seed = [0u8; 32];
            seed.copy_from_slice(raw);
            Ok((scheme, seed))
        }
        64 => {
            // Handle extended key format (use first 32 bytes)
            let scheme = ED25519_SCHEME_FLAG;
            let mut seed = [0u8; 32];
            seed.copy_from_slice(&raw[0..32]);
            Ok((scheme, seed))
        }
        n => Err(anyhow!("unexpected private key byte length: {n}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bcs_uleb128() {
        assert_eq!(bcs_uleb128_len(0), vec![0]);
        assert_eq!(bcs_uleb128_len(127), vec![127]);
        assert_eq!(bcs_uleb128_len(128), vec![128, 1]);
        assert_eq!(bcs_uleb128_len(255), vec![255, 1]);
    }

    #[test]
    fn test_message_format() {
        let msg = msg_create_api_key("test-bot", 1234567890);
        assert_eq!(msg, "Create API Key\nLabel: test-bot\nTimestamp: 1234567890");

        let msg2 = msg_list_api_keys(9876543210);
        assert_eq!(msg2, "List API Keys\nTimestamp: 9876543210");

        let msg3 = msg_delete_api_key("UK_test123", 1111111111);
        assert_eq!(msg3, "Delete API Key\nAPI Key: UK_test123\nTimestamp: 1111111111");
    }

    #[test]
    fn test_intent_constant() {
        // Verify PersonalMessage intent is [3,0,0]
        assert_eq!(INTENT_PERSONAL_MESSAGE, [3, 0, 0]);
    }
}
