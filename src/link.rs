//! Encrypted neighbor connection (CONNECT), independent of the transport.
//!
//! Handshake in three messages following the SIGMA pattern (like Noise XX):
//! 1. Initiator -> responder: one-way key e_i.
//! 2. Responder -> initiator: e_r, encrypted: profile_r + signature over the protocol.
//! 3. Initiator -> responder: encrypted: profile_i + signature over the protocol.
//! After that each direction has its own key, every frame carries a counter against replay.
//! Identities never travel in the clear; an eavesdropper sees only random data.
//!
//! Network separation: the network ID (`Genesis::network_id`) and the protocol version go into the
//! handshake hash from which all keys and signatures follow. Whoever speaks another network
//! (or another version) fails cryptographically at Hello2 already, not only at a field comparison.
//! The version is additionally sent in the clear in Hello1 so the app can tell "old version"
//! clearly from "different network".

use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use x25519_dalek::{PublicKey as XPublic, StaticSecret};

use crate::crypto::{aead_open, aead_seal, hkdf, sha256, verify, Hash32, KeySet, NodeId, Profile, Signature};
use crate::Error;

/// Protocol version of the handshake. 2 = network ID in the handshake (1 knew no network).
/// 3 = receipt format v2 (chip credential inside the signature, review F4): a node of version 2
/// would reject every chip receipt as "signature wrong", so it is told "old version" at Hello1.
pub const PROTOCOL_VERSION: u16 = 3;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum LinkFrame {
    /// `v` is missing in version 1 and is then read as 0.
    Hello1 { e: [u8; 32], #[serde(default)] v: u16 },
    Hello2 { e: [u8; 32], ciphertext: Vec<u8> },
    Hello3 { ciphertext: Vec<u8> },
    Data { counter: u64, ciphertext: Vec<u8> },
}

impl LinkFrame {
    pub fn encode(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("serializable")
    }
    pub fn decode(b: &[u8]) -> Result<Self, Error> {
        serde_json::from_slice(b).map_err(|_| Error::Format("link frame"))
    }
}

#[derive(Serialize, Deserialize)]
struct Identity {
    profile: Profile,
    sig: Signature,
}

enum State {
    AwaitHello2 { e: StaticSecret, e_pub: [u8; 32], network: Hash32 },
    AwaitHello3 { th: Hash32, k_hs: [u8; 32], shared: [u8; 32] },
    Open { peer: Profile, k_out: [u8; 32], k_in: [u8; 32], counter_out: u64, counter_in: u64 },
    Broken,
}

pub struct Link {
    state: State,
}

fn nonce(counter: u64) -> [u8; 12] {
    let mut n = [0u8; 12];
    n[..8].copy_from_slice(&counter.to_le_bytes());
    n
}

fn to_sign(th: &Hash32, role: &[u8]) -> Vec<u8> {
    [b"BYTE-link-v2".as_slice(), th, role].concat()
}

/// Handshake hash: binds version and network ID to both one-way keys.
fn handshake_hash(network: &Hash32, e_i: &[u8; 32], e_r: &[u8; 32]) -> Hash32 {
    sha256(&[b"BYTE-link-th", &PROTOCOL_VERSION.to_le_bytes(), network, e_i, e_r])
}

/// A credential that does not decrypt under this network: different network or different version.
fn network_error(e: Error) -> Error {
    match e {
        Error::Crypto(_) => Error::Network("handshake fails: different network or old version"),
        other => other,
    }
}

fn session_keys(shared: &[u8; 32], th: &Hash32) -> ([u8; 32], [u8; 32]) {
    (hkdf(shared, th, b"BYTE-i2r"), hkdf(shared, th, b"BYTE-r2i"))
}

impl Link {
    /// Starts as initiator; returns the first frame.
    pub fn start(network: &Hash32) -> (Link, LinkFrame) {
        let e = StaticSecret::random_from_rng(OsRng);
        let e_pub = XPublic::from(&e).to_bytes();
        (Link { state: State::AwaitHello2 { e, e_pub, network: *network } }, LinkFrame::Hello1 { e: e_pub, v: PROTOCOL_VERSION })
    }

    /// Answers Hello1 as responder.
    pub fn accept(me: &KeySet, network: &Hash32, hello1: &LinkFrame) -> Result<(Link, LinkFrame), Error> {
        let LinkFrame::Hello1 { e: e_i, v } = hello1 else { return Err(Error::Format("Hello1 expected")) };
        if *v != PROTOCOL_VERSION {
            return Err(Error::Network("different protocol version: old version or different network"));
        }
        let e = StaticSecret::random_from_rng(OsRng);
        let e_r = XPublic::from(&e).to_bytes();
        let shared = e.diffie_hellman(&XPublic::from(*e_i));
        if !shared.was_contributory() {
            return Err(Error::Crypto("weak one-way key"));
        }
        let shared = shared.to_bytes();
        let th = handshake_hash(network, e_i, &e_r);
        let k_hs = hkdf(&shared, &th, b"BYTE-handshake");
        let identity = Identity { profile: me.profile(), sig: me.sign(&to_sign(&th, b"r")) };
        let ciphertext = aead_seal(&k_hs, nonce(1), &serde_json::to_vec(&identity).expect("ok"), &th);
        Ok((
            Link { state: State::AwaitHello3 { th, k_hs, shared } },
            LinkFrame::Hello2 { e: e_r, ciphertext },
        ))
    }

    /// Initiator processes Hello2 and sends Hello3. After that the connection is open.
    pub fn hello2(&mut self, me: &KeySet, r: &LinkFrame) -> Result<LinkFrame, Error> {
        let State::AwaitHello2 { e, e_pub, network } = &self.state else { return Err(Error::Format("no Hello2 expected")) };
        let LinkFrame::Hello2 { e: e_r, ciphertext } = r else { return Err(Error::Format("Hello2 expected")) };
        let shared = e.diffie_hellman(&XPublic::from(*e_r));
        if !shared.was_contributory() {
            return Err(Error::Crypto("weak one-way key"));
        }
        let shared = shared.to_bytes();
        let th = handshake_hash(network, e_pub, e_r);
        let k_hs = hkdf(&shared, &th, b"BYTE-handshake");
        let identity: Identity = serde_json::from_slice(&aead_open(&k_hs, nonce(1), ciphertext, &th).map_err(network_error)?)
            .map_err(|_| Error::Format("identity"))?;
        if !identity.profile.valid() || !verify(&identity.profile.id, &to_sign(&th, b"r"), &identity.sig) {
            self.state = State::Broken;
            return Err(Error::Crypto("peer not genuine"));
        }
        let own = Identity { profile: me.profile(), sig: me.sign(&to_sign(&th, b"i")) };
        let ciphertext = aead_seal(&k_hs, nonce(2), &serde_json::to_vec(&own).expect("ok"), &th);
        let (i2r, r2i) = session_keys(&shared, &th);
        self.state = State::Open { peer: identity.profile, k_out: i2r, k_in: r2i, counter_out: 0, counter_in: 0 };
        Ok(LinkFrame::Hello3 { ciphertext })
    }

    /// Responder processes Hello3. After that the connection is open.
    pub fn hello3(&mut self, r: &LinkFrame) -> Result<(), Error> {
        let State::AwaitHello3 { th, k_hs, shared, .. } = &self.state else {
            return Err(Error::Format("no Hello3 expected"));
        };
        let LinkFrame::Hello3 { ciphertext } = r else { return Err(Error::Format("Hello3 expected")) };
        let identity: Identity = serde_json::from_slice(&aead_open(k_hs, nonce(2), ciphertext, th).map_err(network_error)?)
            .map_err(|_| Error::Format("identity"))?;
        if !identity.profile.valid() || !verify(&identity.profile.id, &to_sign(th, b"i"), &identity.sig) {
            self.state = State::Broken;
            return Err(Error::Crypto("peer not genuine"));
        }
        let (i2r, r2i) = session_keys(shared, th);
        self.state = State::Open { peer: identity.profile, k_out: r2i, k_in: i2r, counter_out: 0, counter_in: 0 };
        Ok(())
    }

    /// Own one-way key while the initiator waits for Hello2.
    pub fn own_e(&self) -> Option<[u8; 32]> {
        match &self.state {
            State::AwaitHello2 { e_pub, .. } => Some(*e_pub),
            _ => None,
        }
    }

    pub fn peer(&self) -> Option<&Profile> {
        match &self.state {
            State::Open { peer, .. } => Some(peer),
            _ => None,
        }
    }

    pub fn peer_id(&self) -> Option<NodeId> {
        self.peer().map(|s| s.id)
    }

    pub fn encrypt(&mut self, plaintext: &[u8]) -> Result<LinkFrame, Error> {
        let State::Open { k_out, counter_out, .. } = &mut self.state else {
            return Err(Error::Format("connection not open"));
        };
        *counter_out += 1;
        Ok(LinkFrame::Data { counter: *counter_out, ciphertext: aead_seal(k_out, nonce(*counter_out), plaintext, b"BYTE-data") })
    }

    /// Decrypts; a frame with an old counter (replay) is rejected.
    pub fn decrypt(&mut self, r: &LinkFrame) -> Result<Vec<u8>, Error> {
        let State::Open { k_in, counter_in, .. } = &mut self.state else {
            return Err(Error::Format("connection not open"));
        };
        let LinkFrame::Data { counter, ciphertext } = r else { return Err(Error::Format("Data expected")) };
        if *counter <= *counter_in {
            return Err(Error::Replay("old frame"));
        }
        let plain = aead_open(k_in, nonce(*counter), ciphertext, b"BYTE-data")?;
        *counter_in = *counter;
        Ok(plain)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NETWORK_A: Hash32 = [1; 32];
    const NETWORK_B: Hash32 = [2; 32];

    fn connect() -> (KeySet, KeySet, Link, Link) {
        let a = KeySet::new();
        let b = KeySet::new();
        let (mut la, h1) = Link::start(&NETWORK_A);
        let (mut lb, h2) = Link::accept(&b, &NETWORK_A, &h1).unwrap();
        let h3 = la.hello2(&a, &h2).unwrap();
        lb.hello3(&h3).unwrap();
        (a, b, la, lb)
    }

    #[test]
    fn handshake_and_data() {
        let (a, b, mut la, mut lb) = connect();
        assert_eq!(la.peer_id(), Some(b.id()));
        assert_eq!(lb.peer_id(), Some(a.id()));
        let r = la.encrypt(b"hello b").unwrap();
        assert_eq!(lb.decrypt(&r).unwrap(), b"hello b");
        let r2 = lb.encrypt(b"hello a").unwrap();
        assert_eq!(la.decrypt(&r2).unwrap(), b"hello a");
        // Replay of the same frame is rejected.
        assert!(matches!(lb.decrypt(&r), Err(Error::Replay(_))));
    }

    #[test]
    fn modified_frame_is_detected() {
        let (_, _, mut la, mut lb) = connect();
        let LinkFrame::Data { counter, mut ciphertext } = la.encrypt(b"x").unwrap() else { panic!() };
        ciphertext[0] ^= 1;
        assert!(lb.decrypt(&LinkFrame::Data { counter, ciphertext }).is_err());
    }

    #[test]
    fn identity_not_in_the_clear() {
        let a = KeySet::new();
        let b = KeySet::new();
        let (mut la, h1) = Link::start(&NETWORK_A);
        let (_, h2) = Link::accept(&b, &NETWORK_A, &h1).unwrap();
        let h3 = la.hello2(&a, &h2).unwrap();
        for r in [h1, h2, h3] {
            let raw = String::from_utf8(r.encode()).unwrap();
            for id in [a.id(), b.id()] {
                let json = serde_json::to_string(&id).unwrap();
                assert!(!raw.contains(&json[1..json.len() - 1]));
            }
        }
    }

    #[test]
    fn handshake_with_foreign_network_fails() {
        let a = KeySet::new();
        let b = KeySet::new();
        // Initiator network A, responder network B: Hello2 is not readable under A.
        let (mut la, h1) = Link::start(&NETWORK_A);
        let (_, h2) = Link::accept(&b, &NETWORK_B, &h1).unwrap();
        assert!(matches!(la.hello2(&a, &h2), Err(Error::Network(_))));
        assert!(la.peer().is_none());
        // The other way round: initiator network B, responder network A.
        let (mut lc, h1) = Link::start(&NETWORK_B);
        let (_, h2) = Link::accept(&b, &NETWORK_A, &h1).unwrap();
        assert!(matches!(lc.hello2(&a, &h2), Err(Error::Network(_))));
        // With the same network it works.
        let (mut ld, h1) = Link::start(&NETWORK_B);
        let (mut le, h2) = Link::accept(&b, &NETWORK_B, &h1).unwrap();
        let h3 = ld.hello2(&a, &h2).unwrap();
        le.hello3(&h3).unwrap();
    }

    #[test]
    fn hello3_from_foreign_handshake_fails() {
        let a = KeySet::new();
        let b = KeySet::new();
        let (mut la, h1) = Link::start(&NETWORK_A);
        let (mut lb, h2) = Link::accept(&b, &NETWORK_A, &h1).unwrap();
        let h3 = la.hello2(&a, &h2).unwrap();
        // A Hello3 from the handshake of another network is not valid.
        let (mut lx, h1x) = Link::start(&NETWORK_B);
        let (_, h2x) = Link::accept(&b, &NETWORK_B, &h1x).unwrap();
        let h3x = lx.hello2(&a, &h2x).unwrap();
        assert!(lb.hello3(&h3x).is_err());
        // The own, matching Hello3 still goes on afterwards.
        lb.hello3(&h3).unwrap();
    }

    #[test]
    fn old_version_is_reported_clearly() {
        let b = KeySet::new();
        let (_, h1) = Link::start(&NETWORK_A);
        let LinkFrame::Hello1 { e, .. } = h1 else { panic!() };
        // Version 1 knew no `v`: it is read as 0.
        let old = LinkFrame::decode(format!("{{\"Hello1\":{{\"e\":{:?}}}}}", e.to_vec()).as_bytes()).unwrap();
        let Err(Error::Network(m)) = Link::accept(&b, &NETWORK_A, &old).map(|_| ()) else { panic!("old version must fail") };
        assert!(m.contains("old version"));
    }

    /// Version 2 signed receipts without the credential (F4); such a node is refused at Hello1.
    #[test]
    fn version_2_node_is_refused_after_receipt_v2() {
        let b = KeySet::new();
        let (_, h1) = Link::start(&NETWORK_A);
        let LinkFrame::Hello1 { e, v } = h1 else { panic!() };
        assert_eq!(v, 3);
        let v2 = LinkFrame::Hello1 { e, v: 2 };
        assert!(matches!(Link::accept(&b, &NETWORK_A, &v2).map(|_| ()), Err(Error::Network(_))));
    }
}
