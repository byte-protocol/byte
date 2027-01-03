//! Identity and crypto building blocks. Only proven schemes (Ed25519, X25519,
//! HKDF-SHA256, ChaCha20-Poly1305), no home-made cryptography.
//!
//! A node has exactly one key (rule 2 in the draft). Its identity
//! is the public Ed25519 key, without name, number or address.

use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
use hkdf::Hkdf;
use rand::rngs::OsRng;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use x25519_dalek::{PublicKey as XPublic, StaticSecret};

use crate::Error;

/// Public identity of a node (Ed25519, 32 bytes).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct NodeId(pub [u8; 32]);

impl std::fmt::Debug for NodeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.short())
    }
}

impl NodeId {
    pub fn short(&self) -> String {
        hex::encode(&self.0[..4])
    }
}

/// Ed25519 signature (64 bytes), stored as a Vec because of serde.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Signature(pub Vec<u8>);

impl std::fmt::Debug for Signature {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "sig:{}", hex::encode(&self.0[..4.min(self.0.len())]))
    }
}

pub type Hash32 = [u8; 32];

pub fn sha256(parts: &[&[u8]]) -> Hash32 {
    let mut h = Sha256::new();
    for t in parts {
        h.update((t.len() as u64).to_le_bytes());
        h.update(t);
    }
    h.finalize().into()
}

pub fn random32() -> [u8; 32] {
    let mut b = [0u8; 32];
    OsRng.fill_bytes(&mut b);
    b
}

/// Secret key set of a node: signature (Ed25519) and
/// encryption (X25519). Never leaves the device.
pub struct KeySet {
    sign: SigningKey,
    dh: StaticSecret,
}

impl KeySet {
    pub fn new() -> Self {
        KeySet { sign: SigningKey::generate(&mut OsRng), dh: StaticSecret::random_from_rng(OsRng) }
    }

    /// Only for the "key on two devices" test: creates a copy.
    pub fn clone_for_test(&self) -> Self {
        KeySet { sign: self.sign.clone(), dh: self.dh.clone() }
    }

    pub fn id(&self) -> NodeId {
        NodeId(self.sign.verifying_key().to_bytes())
    }

    pub fn dh_public(&self) -> [u8; 32] {
        XPublic::from(&self.dh).to_bytes()
    }

    pub fn sign(&self, data: &[u8]) -> Signature {
        Signature(self.sign.sign(data).to_bytes().to_vec())
    }

    pub fn dh(&self, peer: &[u8; 32]) -> Result<[u8; 32], Error> {
        let g = self.dh.diffie_hellman(&XPublic::from(*peer));
        if !g.was_contributory() {
            return Err(Error::Crypto("weak key"));
        }
        Ok(g.to_bytes())
    }

    /// The public profile: identity plus encryption key,
    /// signed with the identity.
    pub fn profile(&self) -> Profile {
        let dh = self.dh_public();
        let sig = self.sign(&Profile::to_sign(&self.id(), &dh));
        Profile { id: self.id(), dh, sig }
    }
}

pub fn verify(id: &NodeId, data: &[u8], sig: &Signature) -> bool {
    let Ok(vk) = VerifyingKey::from_bytes(&id.0) else { return false };
    let Ok(arr) = <[u8; 64]>::try_from(sig.0.as_slice()) else { return false };
    // Strict: rejects small-order keys, under which a fixed signature would be valid for
    // every message (stress test S1).
    vk.verify_strict(data, &ed25519_dalek::Signature::from_bytes(&arr)).is_ok()
}

/// Public profile of a node.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub id: NodeId,
    pub dh: [u8; 32],
    pub sig: Signature,
}

impl Profile {
    fn to_sign(id: &NodeId, dh: &[u8; 32]) -> Vec<u8> {
        [b"BYTE-profile".as_slice(), &id.0, dh].concat()
    }
    pub fn valid(&self) -> bool {
        verify(&self.id, &Self::to_sign(&self.id, &self.dh), &self.sig)
    }
}

pub fn hkdf(ikm: &[u8], salt: &[u8], info: &[u8]) -> [u8; 32] {
    let hk = Hkdf::<Sha256>::new(Some(salt), ikm);
    let mut out = [0u8; 32];
    hk.expand(info, &mut out).expect("32 bytes always fit");
    out
}

pub fn aead_seal(key: &[u8; 32], nonce12: [u8; 12], plaintext: &[u8], aad: &[u8]) -> Vec<u8> {
    ChaCha20Poly1305::new(Key::from_slice(key))
        .encrypt(Nonce::from_slice(&nonce12), Payload { msg: plaintext, aad })
        .expect("encryption does not fail")
}

pub fn aead_open(key: &[u8; 32], nonce12: [u8; 12], ciphertext: &[u8], aad: &[u8]) -> Result<Vec<u8>, Error> {
    ChaCha20Poly1305::new(Key::from_slice(key))
        .decrypt(Nonce::from_slice(&nonce12), Payload { msg: ciphertext, aad })
        .map_err(|_| Error::Crypto("decryption failed"))
}

/// Sealed envelope for one recipient only (one-way X25519 + AEAD).
/// Whoever passes it on sees only its size, never content or sender.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Envelope {
    pub eph: [u8; 32],
    pub content: Vec<u8>,
}

pub fn seal(recipient_dh: &[u8; 32], plaintext: &[u8]) -> Result<Envelope, Error> {
    let eph = StaticSecret::random_from_rng(OsRng);
    let eph_pub = XPublic::from(&eph).to_bytes();
    let shared = eph.diffie_hellman(&XPublic::from(*recipient_dh));
    if !shared.was_contributory() {
        return Err(Error::Crypto("weak recipient key"));
    }
    let k = hkdf(&shared.to_bytes(), &[eph_pub, *recipient_dh].concat(), b"BYTE-envelope");
    Ok(Envelope { eph: eph_pub, content: aead_seal(&k, [0u8; 12], plaintext, &eph_pub) })
}

pub fn open(keys: &KeySet, u: &Envelope) -> Result<Vec<u8>, Error> {
    let shared = keys.dh(&u.eph)?;
    let k = hkdf(&shared, &[u.eph, keys.dh_public()].concat(), b"BYTE-envelope");
    aead_open(&k, [0u8; 12], &u.content, &u.eph)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signature_and_profile() {
        let k = KeySet::new();
        let s = k.sign(b"hello");
        assert!(verify(&k.id(), b"hello", &s));
        assert!(!verify(&k.id(), b"hellx", &s));
        assert!(k.profile().valid());
        let mut wrong = k.profile();
        wrong.dh[0] ^= 1;
        assert!(!wrong.valid());
    }

    #[test]
    fn envelope_only_for_recipient() {
        let z = KeySet::new();
        let other = KeySet::new();
        let u = seal(&z.dh_public(), b"secret").unwrap();
        assert!(seal(&[0u8; 32], b"x").is_err());
        assert_eq!(open(&z, &u).unwrap(), b"secret");
        assert!(open(&other, &u).is_err());
        let mut broken = u.clone();
        broken.content[0] ^= 1;
        assert!(open(&z, &broken).is_err());
    }
}
