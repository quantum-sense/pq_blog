//! WASM crypto layer for the blog.
//!
//! Binary post format (`XWBLOG` container):
//!
//! ```text
//! offset  size            field
//! 0       6               magic + version: b"BLOG1" + 0x01
//! 6       1120            X-Wing ciphertext (ML-KEM-768 ct || X25519 ephemeral pk)
//! 1128    24              ChaCha20 nonce
//! 1152    N               ChaCha20-BLAKE3 ciphertext + 32-byte BLAKE3 tag
//! ```
//!
//! The ChaCha20-BLAKE3 key is the 32-byte X-Wing shared secret. The AEAD
//! additional data covers the magic, the X-Wing ciphertext and the nonce, so
//! the container is authenticated as a whole.
//!
//! All logic lives in plain-Rust `*_impl` functions (unit-testable natively);
//! the `#[wasm_bindgen]` exports are thin wrappers over them.

mod xwing;

use chacha20_blake3::ChaCha20Blake3;
use wasm_bindgen::prelude::*;

const MAGIC: &[u8; 6] = b"BLOG1\x01";
const XWING_CT_BYTES: usize = xwing::XWING_CT_BYTES;
const HEADER_BYTES: usize = MAGIC.len() + XWING_CT_BYTES;
const NONCE_BYTES: usize = 24;

// ---------------------------------------------------------------- plain core

/// hex helpers (keeps the JS surface simple)
fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

fn from_hex(s: &str) -> Result<Vec<u8>, String> {
    let s = s.trim();
    if s.len() % 2 != 0 {
        return Err("hex string has odd length".into());
    }
    (0..s.len() / 2)
        .map(|i| {
            u8::from_str_radix(&s[i * 2..i * 2 + 2], 16)
                .map_err(|_| "invalid hex digit".to_string())
        })
        .collect()
}

/// Generate an X-Wing keypair, hex-encoded.
/// Returns `(secret_key_hex, public_key_hex)`.
pub fn keypair_hex() -> (String, String) {
    let (sk, pk) = xwing::generate_keypair();
    (to_hex(&sk), to_hex(&pk))
}

/// Encrypt a post (any UTF-8 payload, e.g. the JSON wrapper) against an
/// X-Wing public key. Returns the `XWBLOG` container bytes for the `url`
/// field of the index.
pub fn encrypt_post_impl(public_key_hex: &str, payload: &str) -> Result<Vec<u8>, String> {
    let pk_bytes = from_hex(public_key_hex)?;
    let pk: [u8; xwing::XWING_PK_BYTES] = pk_bytes
        .as_slice()
        .try_into()
        .map_err(|_| "public key must be 1216 bytes of hex (2432 hex chars)".to_string())?;

    let (ss, ct) = xwing::encapsulate(pk);

    // 24-byte nonce; random per message.
    let mut nonce = [0u8; NONCE_BYTES];
    getrandom::fill(&mut nonce).expect("system RNG failure");

    let cipher = ChaCha20Blake3::new(ss);
    let mut out = Vec::with_capacity(HEADER_BYTES + NONCE_BYTES + payload.len() + 32);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&ct);
    out.extend_from_slice(&nonce);

    let aad = out.clone(); // authenticate magic || ct || nonce
    let body = cipher.encrypt(&nonce, payload.as_bytes(), &aad);
    out.extend_from_slice(&body);
    Ok(out)
}

/// Decrypt an `XWBLOG` container with the X-Wing secret key.
/// Returns the UTF-8 payload on success.
pub fn decrypt_post_impl(secret_key_hex: &str, blob: &[u8]) -> Result<String, String> {
    let sk_bytes = from_hex(secret_key_hex)?;
    let sk: [u8; xwing::XWING_SK_BYTES] = sk_bytes
        .as_slice()
        .try_into()
        .map_err(|_| "secret key must be 2432 bytes of hex (4864 hex chars)".to_string())?;

    if blob.len() < HEADER_BYTES + NONCE_BYTES + 32 {
        return Err("file too short to be an XWBLOG container".into());
    }
    if &blob[..MAGIC.len()] != MAGIC {
        return Err("not an XWBLOG container (bad magic)".into());
    }

    let ct: [u8; XWING_CT_BYTES] = blob[MAGIC.len()..MAGIC.len() + XWING_CT_BYTES]
        .try_into()
        .expect("slice length checked above");
    let nonce: [u8; NONCE_BYTES] = blob[MAGIC.len() + XWING_CT_BYTES..HEADER_BYTES + NONCE_BYTES]
        .try_into()
        .expect("slice length checked above");

    let ss = xwing::decapsulate(ct, sk);
    let cipher = ChaCha20Blake3::new(ss);

    let aad = &blob[..HEADER_BYTES + NONCE_BYTES];
    let plaintext = cipher
        .decrypt(&nonce, &blob[HEADER_BYTES + NONCE_BYTES..], aad)
        .map_err(|_| "decryption failed: wrong key or corrupted file".to_string())?;

    String::from_utf8(plaintext).map_err(|_| "decrypted payload is not UTF-8".into())
}

/// The size of the fixed header (magic + X-Wing ciphertext + nonce),
/// exported so the JS side can display container details.
pub fn header_size() -> usize {
    HEADER_BYTES + NONCE_BYTES
}

// ------------------------------------------------------------- wasm exports

/// Generate an X-Wing keypair.
/// Returns `{ secret_key: "hex...", public_key: "hex..." }`.
#[wasm_bindgen]
pub fn generate_keypair() -> Result<JsValue, JsValue> {
    let (sk, pk) = keypair_hex();
    let obj = js_sys::Object::new();
    js_sys::Reflect::set(&obj, &JsValue::from_str("secret_key"), &JsValue::from_str(&sk))
        .map_err(|_| JsValue::from_str("failed to build keypair object"))?;
    js_sys::Reflect::set(&obj, &JsValue::from_str("public_key"), &JsValue::from_str(&pk))
        .map_err(|_| JsValue::from_str("failed to build keypair object"))?;
    Ok(obj.into())
}

/// Encrypt a post; see [`encrypt_post_impl`].
#[wasm_bindgen]
pub fn encrypt_post(public_key_hex: &str, payload: &str) -> Result<Vec<u8>, JsValue> {
    encrypt_post_impl(public_key_hex, payload).map_err(|e| JsValue::from_str(&e))
}

/// Decrypt a post; see [`decrypt_post_impl`].
#[wasm_bindgen]
pub fn decrypt_post(secret_key_hex: &str, blob: &[u8]) -> Result<String, JsValue> {
    decrypt_post_impl(secret_key_hex, blob).map_err(|e| JsValue::from_str(&e))
}

/// Fixed container header size (magic + X-Wing ciphertext + nonce).
#[wasm_bindgen]
pub fn container_header_size() -> usize {
    header_size()
}
