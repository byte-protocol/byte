//! BYTE core (ETP, Economic Transport Protocol), prototype.
//!
//! Core (minimal): `crypto`, `balance`, `vault` (receipt accepted exactly once),
//! the list of redeemed receipts in `node` (gossip on DISCOVER/OFFER/CONNECT),
//! plus the interfaces `transport` and `link`. Single rule: offline, a
//! receipt counts only with a chip credential, without a chip only after the online check.
//! Optional modules: `relay` (+ prices/invoices in `node`), collector,
//! `stats`. See docs/ARCHITECTURE.md, section 0.
//!
//! Layers from bottom to top:
//! - `transport`: interchangeable routes (for now only the in-memory transport for tests)
//! - `link`: encrypted neighbor connection (CONNECT)
//! - `crypto`: identity = key, envelopes only for the recipient
//! - `balance`, `vault`: fixed supply, no negative balance, receipts exactly once
//! - `relay`: onion relaying with prices per byte, also 0 (DATA)
//! - `node`: ties everything together into one node program
//! - `stats`: voluntary, anonymous hook for a later explorer

pub mod balance;
pub mod coins;
pub mod crypto;
pub mod link;
pub mod node;
pub mod relay;
pub mod sim;
pub mod stats;
pub mod transport;
pub mod vault;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("Rule violated: {0}")]
    Rule(&'static str),
    #[error("Double spend: {0}")]
    DoubleSpend(&'static str),
    #[error("Invalid proof: {0}")]
    Proof(&'static str),
    #[error("Replay: {0}")]
    Replay(&'static str),
    #[error("Numeric overflow")]
    Overflow,
    #[error("Crypto: {0}")]
    Crypto(&'static str),
    #[error("Format: {0}")]
    Format(&'static str),
    #[error("Transport: {0}")]
    Transport(&'static str),
    /// Foreign network or other protocol version (handshake, receipt, credential); the app shows
    /// "different network / old version" for it.
    #[error("Different network or old version: {0}")]
    Network(&'static str),
    /// Without a confirmed chip: counts only after the online check, waits until then.
    #[error("Waiting for online check: {0}")]
    Offline(&'static str),
    #[error("Storage: {0}")]
    Storage(String),
}
