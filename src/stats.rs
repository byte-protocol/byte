//! Voluntary, anonymous statistics for a later explorer (growth, data and
//! BYTE flow, rough distribution on a map). Only the hook is built.
//!
//! Rules: off by default; no key, no address, no neighbor in the report;
//! counters only as powers-of-two levels; location only as a coarse grid cell (1 degree,
//! about 100 km) and only if the node explicitly allows it.

use serde::{Deserialize, Serialize};

/// Coarse grid cell: whole degrees of latitude and longitude.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridCell {
    pub lat: i16,
    pub lon: i16,
}

impl GridCell {
    pub fn from_degrees(lat: f64, lon: f64) -> Self {
        GridCell { lat: lat.floor().clamp(-90.0, 89.0) as i16, lon: lon.floor().clamp(-180.0, 179.0) as i16 }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Consent {
    pub active: bool,
    pub location: Option<GridCell>,
}

/// Internal counters of the node (they never leave the node directly).
#[derive(Clone, Debug, Default)]
pub struct Counters {
    pub neighbors: u64,
    pub bytes_relayed: u64,
    pub bytes_received: u64,
    pub transfers: u64,
    pub byte_moved: u128,
}

/// What an explorer may query.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub version: u8,
    pub location: Option<GridCell>,
    /// Each as a level: 0 = 0, n = value lies in [2^(n-1), 2^n).
    pub neighbors_level: u8,
    pub relayed_level: u8,
    pub received_level: u8,
    pub transfers_level: u8,
    pub byte_moved_level: u8,
}

pub fn level(x: u128) -> u8 {
    (128 - x.leading_zeros()) as u8
}

pub fn report(c: &Consent, z: &Counters) -> Option<Report> {
    if !c.active {
        return None;
    }
    Some(Report {
        version: 1,
        location: c.location,
        neighbors_level: level(z.neighbors as u128),
        relayed_level: level(z.bytes_relayed as u128),
        received_level: level(z.bytes_received as u128),
        transfers_level: level(z.transfers as u128),
        byte_moved_level: level(z.byte_moved),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_without_consent_and_coarse_with() {
        let z = Counters { neighbors: 3, bytes_relayed: 1000, ..Default::default() };
        assert!(report(&Consent::default(), &z).is_none());
        let c = Consent { active: true, location: Some(GridCell::from_degrees(40.7128, -74.0060)) };
        let b = report(&c, &z).unwrap();
        assert_eq!(b.location, Some(GridCell { lat: 40, lon: -75 }));
        assert_eq!(b.neighbors_level, 2);
        assert_eq!(b.relayed_level, 10);
        assert_eq!(level(0), 0);
        let text = serde_json::to_string(&b).unwrap();
        assert!(!text.contains("1000") && !text.contains("40.71"));
    }
}
