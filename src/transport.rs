//! Interchangeable transports. The protocol sees only "send frame to address"
//! and "fetch next frame". Internet (level 1), telephony (level 2), radio,
//! LoRa or a bus with a USB stick (level 3) attach here, without protocol changes.
//!
//! Only the in-memory transport for tests and simulation is built so far.

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

use crate::Error;

/// Transport address (e.g. "mem:3", later "quic:198.51.100.4:443", "tel:+1...", "lora:0x5A").
/// It only says how to reach the neighbor, not who it is.
pub type Address = String;

/// Properties of a route, so that protocol and prices can adapt.
#[derive(Clone, Debug)]
pub struct RouteInfo {
    pub kind: &'static str,
    /// Largest frame in bytes. A later fragmentation layer splits larger frames.
    pub mtu: usize,
    pub bits_per_s: u64,
    pub reliable: bool,
    pub ordered: bool,
    /// Proof level of the route (0 to 3, draft 1.2).
    pub proof_level: u8,
}

pub trait Transport {
    fn info(&self) -> RouteInfo;
    fn own_address(&self) -> Address;
    fn send(&mut self, to: &Address, frame: Vec<u8>) -> Result<(), Error>;
    fn receive(&mut self) -> Option<(Address, Vec<u8>)>;
}

/// Shared "ether" of all in-memory transports of a simulation. Records every
/// frame so that tests can check what an eavesdropper would see.
#[derive(Default)]
pub struct Ether {
    mailboxes: HashMap<Address, VecDeque<(Address, Vec<u8>)>>,
    pub capture: Vec<(Address, Address, Vec<u8>)>,
    pub severed: Vec<(Address, Address)>,
}

pub type EtherRef = Rc<RefCell<Ether>>;

pub fn new_ether() -> EtherRef {
    Rc::new(RefCell::new(Ether::default()))
}

impl Ether {
    pub fn sever(&mut self, a: &str, b: &str) {
        self.severed.push((a.into(), b.into()));
        self.severed.push((b.into(), a.into()));
    }
    pub fn reconnect(&mut self, a: &str, b: &str) {
        self.severed.retain(|(x, y)| !((x == a && y == b) || (x == b && y == a)));
    }
    pub fn pending(&self) -> usize {
        self.mailboxes.values().map(|q| q.len()).sum()
    }
}

pub struct MemoryTransport {
    address: Address,
    ether: EtherRef,
}

impl MemoryTransport {
    pub fn new(ether: &EtherRef, address: &str) -> Self {
        ether.borrow_mut().mailboxes.entry(address.into()).or_default();
        MemoryTransport { address: address.into(), ether: ether.clone() }
    }
}

impl Transport for MemoryTransport {
    fn info(&self) -> RouteInfo {
        RouteInfo { kind: "memory", mtu: usize::MAX, bits_per_s: u64::MAX, reliable: true, ordered: true, proof_level: 3 }
    }

    fn own_address(&self) -> Address {
        self.address.clone()
    }

    fn send(&mut self, to: &Address, frame: Vec<u8>) -> Result<(), Error> {
        let mut ae = self.ether.borrow_mut();
        if ae.severed.iter().any(|(x, y)| *x == self.address && y == to) {
            return Ok(()); // lost, as on a real route
        }
        ae.capture.push((self.address.clone(), to.clone(), frame.clone()));
        ae.mailboxes
            .get_mut(to)
            .ok_or(Error::Transport("unknown address"))?
            .push_back((self.address.clone(), frame));
        Ok(())
    }

    fn receive(&mut self) -> Option<(Address, Vec<u8>)> {
        self.ether.borrow_mut().mailboxes.get_mut(&self.address)?.pop_front()
    }
}
