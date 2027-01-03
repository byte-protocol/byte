//! Relaying with onion layers (DATA). Each hop opens only its own
//! layer and learns: who to forward to, what its predecessor promises it per byte, and what it
//! itself pays the next one per byte. It sees neither sender, destination nor content.
//!
//! Compact binary form so the layers do not bloat (important for slow routes).

use crate::balance::Amount;
use crate::crypto::{open, random32, seal, Envelope, KeySet, NodeId, Profile};
use crate::Error;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layer {
    /// None: I am the destination, `inner` is the payload.
    pub next: Option<NodeId>,
    /// What my predecessor pays me per byte (0 = free).
    pub promised: Amount,
    /// What I pay the next one per byte.
    pub price_next: Amount,
    /// Billed bytes, the same for all hops (size at the first hop).
    /// This way a free relayer earns nothing from the onion shrinking.
    pub bytes: u64,
    pub inner: Vec<u8>,
}

impl Layer {
    pub fn encode(&self) -> Vec<u8> {
        let mut v = Vec::with_capacity(65 + self.inner.len());
        match &self.next {
            Some(id) => {
                v.push(1);
                v.extend_from_slice(&id.0);
            }
            None => v.push(0),
        }
        v.extend_from_slice(&self.promised.to_le_bytes());
        v.extend_from_slice(&self.price_next.to_le_bytes());
        v.extend_from_slice(&self.bytes.to_le_bytes());
        v.extend_from_slice(&self.inner);
        v
    }

    pub fn decode(b: &[u8]) -> Result<Self, Error> {
        let broken = Error::Format("layer");
        let (&flag, mut rest) = b.split_first().ok_or(broken.clone())?;
        let next = match flag {
            0 => None,
            1 => {
                let id: [u8; 32] = rest.get(..32).ok_or(broken.clone())?.try_into().map_err(|_| broken.clone())?;
                rest = &rest[32..];
                Some(NodeId(id))
            }
            _ => return Err(broken),
        };
        if rest.len() < 40 {
            return Err(broken);
        }
        let promised = u128::from_le_bytes(rest[..16].try_into().expect("16"));
        let price_next = u128::from_le_bytes(rest[16..32].try_into().expect("16"));
        let bytes = u64::from_le_bytes(rest[32..40].try_into().expect("8"));
        Ok(Layer { next, promised, price_next, bytes, inner: rest[40..].to_vec() })
    }
}

pub fn envelope_encode(u: &Envelope) -> Vec<u8> {
    [u.eph.as_slice(), &u.content].concat()
}

pub fn envelope_decode(b: &[u8]) -> Result<Envelope, Error> {
    if b.len() < 32 {
        return Err(Error::Format("envelope"));
    }
    Ok(Envelope { eph: b[..32].try_into().expect("32"), content: b[32..].to_vec() })
}

/// One hop of the route: profile (for encryption) and its price per byte.
#[derive(Clone, Debug)]
pub struct Hop {
    pub profile: Profile,
    pub price: Amount,
}

/// Price per byte that the sender promises the first hop: the sum of all
/// relayer prices. The destination (last hop) asks for nothing.
pub fn route_price(route: &[Hop]) -> Result<Amount, Error> {
    let n = route.len();
    route[..n.saturating_sub(1)].iter().try_fold(0u128, |s, h| s.checked_add(h.price)).ok_or(Error::Overflow)
}

/// Builds the onion from the inside out. Returns the bytes for the first hop and the
/// billed byte count (the same in every layer). It randomly lies up to three
/// layers above the true size: otherwise the first hop (billed = size) would know
/// that its predecessor is the sender (stress test S5).
pub fn build_onion(route: &[Hop], payload: &[u8]) -> Result<(Vec<u8>, u64), Error> {
    // Fixed field widths: the length does not depend on the value of `bytes`.
    let length = onion_with_bytes(route, payload, 0)?.len() as u64;
    let padding = u64::from(u16::from_le_bytes([random32()[0], random32()[1]])) % (3 * LAYER_OVERHEAD + 1);
    let bytes = length.checked_add(padding).ok_or(Error::Overflow)?;
    Ok((onion_with_bytes(route, payload, bytes)?, bytes))
}

/// Size overhead per relaying layer (one-way key, checksum, header).
pub const LAYER_OVERHEAD: u64 = 32 + 16 + 1 + 32 + 16 + 16 + 8;

fn onion_with_bytes(route: &[Hop], payload: &[u8], bytes: u64) -> Result<Vec<u8>, Error> {
    if route.is_empty() {
        return Err(Error::Rule("empty route"));
    }
    let n = route.len();
    // promised[i] = sum of the relayer prices from i on (without the destination).
    let mut promised = vec![0u128; n];
    for i in (0..n.saturating_sub(1)).rev() {
        promised[i] = route[i].price.checked_add(promised[i + 1]).ok_or(Error::Overflow)?;
    }
    let mut inner = payload.to_vec();
    let mut next: Option<NodeId> = None;
    for i in (0..n).rev() {
        let s = Layer {
            next,
            promised: promised[i],
            price_next: if i + 1 < n { promised[i + 1] } else { 0 },
            bytes,
            inner,
        };
        inner = envelope_encode(&seal(&route[i].profile.dh, &s.encode())?);
        next = Some(route[i].profile.id);
    }
    Ok(inner)
}

pub fn open_layer(me: &KeySet, onion: &[u8]) -> Result<Layer, Error> {
    Layer::decode(&open(me, &envelope_decode(onion)?)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_layer_sees_only_the_next() {
        let k: Vec<KeySet> = (0..4).map(|_| KeySet::new()).collect();
        let route: Vec<Hop> = k
            .iter()
            .enumerate()
            .map(|(i, s)| Hop { profile: s.profile(), price: [3, 0, 5, 9][i] })
            .collect();
        assert_eq!(route_price(&route).unwrap(), 8);
        let (z, bytes) = build_onion(&route, b"message").unwrap();
        let s0 = open_layer(&k[0], &z).unwrap();
        assert_eq!(s0.bytes, bytes);
        assert!(bytes >= z.len() as u64 && bytes <= z.len() as u64 + 3 * LAYER_OVERHEAD);
        assert_eq!(z.len() - s0.inner.len(), LAYER_OVERHEAD as usize);
        assert_eq!((s0.next, s0.promised, s0.price_next), (Some(k[1].id()), 8, 5));
        assert!(open_layer(&k[1], &z).is_err());
        let s1 = open_layer(&k[1], &s0.inner).unwrap();
        assert_eq!((s1.next, s1.promised, s1.price_next), (Some(k[2].id()), 5, 5));
        let s2 = open_layer(&k[2], &s1.inner).unwrap();
        assert_eq!((s2.next, s2.promised, s2.price_next), (Some(k[3].id()), 5, 0));
        let s3 = open_layer(&k[3], &s2.inner).unwrap();
        assert_eq!(s3.bytes, bytes);
        assert_eq!((s3.next, s3.inner.as_slice()), (None, b"message".as_slice()));
        // Size grows per layer only by a fixed overhead.
        assert!(z.len() < 7 + 4 * 150);
    }
}
