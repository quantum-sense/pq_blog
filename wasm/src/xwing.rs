//! X-Wing hybrid KEM (ML-KEM-768 + X25519), pure Rust.
//!
//! Implements the same construction as the `xwing-kem` crate (based on
//! draft-connolly-cfrg-xwing-kem): an ML-KEM-768 KEM combined with X25519
//! through a SHA3-256 combiner. Written against pure-Rust building blocks
//! (`ml-kem`, `x25519-dalek`) so it compiles to wasm32-unknown-unknown
//! without a C toolchain.

use ml_kem::kem::{
    Ciphertext, Decapsulate, Encapsulate, EncapsulationKey, DecapsulationKey, Kem, KeyExport,
    TryKeyInit,
};
// `ExpandedKeyEncoding` is the legacy 2400-byte expanded secret-key format
// that the X-Wing spec (and the reference crate) uses for the combined SK.
#[allow(deprecated)]
use ml_kem::ExpandedKeyEncoding;
use ml_kem::MlKem768;
use sha3::{Digest, Sha3_256};
use x25519_dalek::{
    EphemeralSecret, PublicKey as X25519PublicKey, StaticSecret as X25519SecretKey,
};

/// The X-Wing domain separator, ASCII `\ . / / ^ \` — identical to the
/// reference `xwing-kem` crate.
const XWING_LABEL: &[u8] = b"\\.//^\\";

pub const KYBER_PK_BYTES: usize = 1184;
pub const KYBER_SK_BYTES: usize = 2400;
pub const KYBER_CT_BYTES: usize = 1088;
pub const KYBER_SS_BYTES: usize = 32;

pub const X25519_SK_BYTES: usize = 32;
pub const X25519_PK_BYTES: usize = 32;
pub const X25519_CT_BYTES: usize = 32;
pub const X25519_SS_BYTES: usize = 32;

pub const XWING_SK_BYTES: usize = KYBER_SK_BYTES + X25519_SK_BYTES; // 2432
pub const XWING_PK_BYTES: usize = KYBER_PK_BYTES + X25519_PK_BYTES; // 1216
pub const XWING_CT_BYTES: usize = KYBER_CT_BYTES + X25519_CT_BYTES; // 1120
pub const XWING_SS_BYTES: usize = 32;

type MlKemCiphertext = Ciphertext<MlKem768>;
type MlKemEncKey = EncapsulationKey<MlKem768>;
type MlKemDecKey = DecapsulationKey<MlKem768>;
type MlKemSharedKey = ml_kem::kem::SharedKey<MlKem768>;

fn combiner(
    ss_mlkem: &[u8; KYBER_SS_BYTES],
    ss_x25519: &[u8; X25519_SS_BYTES],
    ct_x25519: &[u8; X25519_CT_BYTES],
    pk_x25519: &[u8; X25519_PK_BYTES],
) -> [u8; 32] {
    let mut hasher = Sha3_256::new();
    hasher.update(XWING_LABEL);
    hasher.update(ss_mlkem);
    hasher.update(ss_x25519);
    hasher.update(ct_x25519);
    hasher.update(pk_x25519);
    hasher.finalize().into()
}

fn shared_to_array(sk: &MlKemSharedKey) -> [u8; KYBER_SS_BYTES] {
    let mut out = [0u8; KYBER_SS_BYTES];
    out.copy_from_slice(&sk[..]);
    out
}

/// Generate an X-Wing keypair.
/// Returns `(secret_key, public_key)` as raw byte arrays:
/// secret = ML-KEM-768 sk (2400) || X25519 sk (32),
/// public = ML-KEM-768 pk (1184) || X25519 pk (32).
pub fn generate_keypair() -> ([u8; XWING_SK_BYTES], [u8; XWING_PK_BYTES]) {
    let (sk_mlkem, pk_mlkem) = MlKem768::generate_keypair_from_rng(&mut crypto_rng());

    let sk_x25519 = X25519SecretKey::random_from_rng(&mut crypto_rng());
    let pk_x25519 = X25519PublicKey::from(&sk_x25519);

    let mut xwing_sk = [0u8; XWING_SK_BYTES];
    let mut xwing_pk = [0u8; XWING_PK_BYTES];

    xwing_sk[..KYBER_SK_BYTES].copy_from_slice(&sk_mlkem.to_expanded_bytes()[..KYBER_SK_BYTES]);
    xwing_sk[KYBER_SK_BYTES..].copy_from_slice(sk_x25519.as_bytes());

    xwing_pk[..KYBER_PK_BYTES].copy_from_slice(&pk_mlkem.to_bytes()[..KYBER_PK_BYTES]);
    xwing_pk[KYBER_PK_BYTES..].copy_from_slice(pk_x25519.as_bytes());

    (xwing_sk, xwing_pk)
}

/// Encapsulate against `pk`. Returns `(shared_secret, ciphertext)`:
/// ciphertext = ML-KEM-768 ct (1088) || X25519 ephemeral pk (32).
pub fn encapsulate(pk: [u8; XWING_PK_BYTES]) -> ([u8; XWING_SS_BYTES], [u8; XWING_CT_BYTES]) {
    let pk_mlkem = MlKemEncKey::new_from_slice(&pk[..KYBER_PK_BYTES])
        .expect("caller guarantees a 1184-byte ML-KEM key");
    let pk_x25519: [u8; X25519_PK_BYTES] =
        pk[KYBER_PK_BYTES..].try_into().expect("bad X25519 pk length");

    let (ct_mlkem, ss_mlkem) = pk_mlkem.encapsulate_with_rng(&mut crypto_rng());
    let ss_mlkem = shared_to_array(&ss_mlkem);

    let tmp_x25519 = EphemeralSecret::random_from_rng(&mut crypto_rng());
    let ct_x25519 = X25519PublicKey::from(&tmp_x25519).to_bytes();
    let ss_x25519 = *tmp_x25519
        .diffie_hellman(&X25519PublicKey::from(pk_x25519))
        .as_bytes();

    let xwing_ss = combiner(&ss_mlkem, &ss_x25519, &ct_x25519, &pk_x25519);

    let mut xwing_ct = [0u8; XWING_CT_BYTES];
    xwing_ct[..KYBER_CT_BYTES].copy_from_slice(&ct_mlkem[..KYBER_CT_BYTES]);
    xwing_ct[KYBER_CT_BYTES..].copy_from_slice(&ct_x25519);

    (xwing_ss, xwing_ct)
}

/// Decapsulate `ct` with `sk`. Returns the 32-byte shared secret.
pub fn decapsulate(ct: [u8; XWING_CT_BYTES], sk: [u8; XWING_SK_BYTES]) -> [u8; 32] {
    let ct_mlkem = MlKemCiphertext::try_from(&ct[..KYBER_CT_BYTES])
        .expect("caller guarantees a 1088-byte ML-KEM ciphertext");
    let ct_x25519: [u8; X25519_CT_BYTES] =
        ct[KYBER_CT_BYTES..].try_into().expect("bad X25519 ct length");

    let sk_arr = ml_kem::array::Array::<u8, _>::try_from(&sk[..KYBER_SK_BYTES])
        .expect("caller guarantees a 2400-byte ML-KEM key");
    let sk_mlkem = MlKemDecKey::from_expanded_bytes(&sk_arr)
        .expect("X-Wing secret keys hold expanded ML-KEM keys");
    let sk_x25519: [u8; X25519_SK_BYTES] =
        sk[KYBER_SK_BYTES..].try_into().expect("bad X25519 sk length");

    let ss_mlkem = sk_mlkem.decapsulate(&ct_mlkem);
    let ss_mlkem = shared_to_array(&ss_mlkem);

    let sk_x25519 = X25519SecretKey::from(sk_x25519);
    let pk_x25519 = X25519PublicKey::from(&sk_x25519);
    let ss_x25519 = *sk_x25519
        .diffie_hellman(&X25519PublicKey::from(ct_x25519))
        .as_bytes();

    combiner(&ss_mlkem, &ss_x25519, &ct_x25519, pk_x25519.as_bytes())
}

/// System RNG (OS entropy natively, `crypto.getRandomValues` on wasm through
/// the getrandom `wasm_js` feature). `SysRng` is fallible (`TryCryptoRng`),
/// so it is wrapped in `UnwrapErr` to obtain the infallible `CryptoRng`
/// bound required by both ml-kem and x25519-dalek.
fn crypto_rng() -> x25519_dalek::rand_core::UnwrapErr<getrandom::SysRng> {
    x25519_dalek::rand_core::UnwrapErr(getrandom::SysRng)
}
