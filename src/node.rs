//! Node program: ties together transport, encrypted neighbor connections, the wallet
//! (vault or collector) and relaying with prices.
//!
//! The five basic operations (B70): DISCOVER and OFFER = `Offer`, CONNECT = `link`,
//! DATA = `Data`, TRANSFER = `Receipt` (plus `Invoice` as a helper).
//!
//! Single acceptance rule: a receipt with a chip credential counts immediately, even offline. Without a
//! chip it waits until the node is online and can check it against the list of redeemed
//! receipts. Devices exchange this list on every DISCOVER/OFFER/CONNECT
//! (gossip, `Redeemed`), without servers of their own and without confirmers.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

use serde::{Deserialize, Serialize};

use crate::balance::{AccountId, Amount, Genesis, Receipt};
use crate::crypto::{random32, sha256, verify, Hash32, KeySet, NodeId, Profile, Signature};
use crate::link::{Link, LinkFrame};
use crate::relay::{build_onion, open_layer, route_price, Hop};
use crate::stats::{report, Consent, Counters, Report};
use crate::transport::{Address, Transport};
use crate::vault::Vault;
use crate::Error;

/// Signed offer of a node: profile and price per relayed byte.
/// Passed on for free up to `range` hops (free control channel).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Offer {
    pub profile: Profile,
    pub price_per_byte: Amount,
    pub nr: u64,
    /// Not signed (decreases per hop); every node caps it to its own.
    pub range: u8,
    pub sig: Signature,
}

impl Offer {
    fn bytes(network: &Hash32, s: &Profile, price: Amount, nr: u64) -> Vec<u8> {
        [b"BYTE-offer".as_slice(), network, &s.id.0, &price.to_le_bytes(), &nr.to_le_bytes()].concat()
    }
    /// Signs an offer (own offer; in tests also fake nodes).
    pub fn sign(k: &KeySet, network: &Hash32, price_per_byte: Amount, nr: u64, range: u8) -> Offer {
        let profile = k.profile();
        let sig = k.sign(&Self::bytes(network, &profile, price_per_byte, nr));
        Offer { profile, price_per_byte, nr, range, sig }
    }
    pub fn valid(&self, network: &Hash32) -> bool {
        self.profile.valid()
            && verify(&self.profile.id, &Self::bytes(network, &self.profile, self.price_per_byte, self.nr), &self.sig)
    }
}

/// What arrives at the destination in the innermost onion layer (end-to-end encrypted).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Content {
    Text(String),
    Receipt(Receipt),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Message {
    Offer(Offer),
    /// Onion plus the payment promise of the sender of this hop (price per byte and
    /// billed bytes). It must match the recipient's layer.
    Data { onion: String, price_per_byte: Amount, bytes: u64 },
    Receipt(Receipt),
    /// Invoice for relaying, with a unique number (`reference`). It counts as paid only
    /// when a receipt with exactly this reference and amount arrives.
    Invoice { amount: Amount, account: AccountId, reference: Hash32 },
    /// Gossip: redeemed receipts that the recipient does not yet have from me.
    Redeemed(Vec<Receipt>),
}

/// At most this many receipts without a chip wait for the online check (against flooding).
pub const MAX_WAITING: usize = 1000;
/// At most this many entries per gossip message; longer ones are rejected entirely.
pub const MAX_LIST: usize = 4096;
/// A node remembers at most this many foreign offers (against Sybil flooding); offers
/// from its own neighbors and updates of already known nodes always count.
pub const MAX_KNOWN: usize = 4096;
/// Memory for already checked signatures of foreign list entries (against replay).
const MAX_CHECKED: usize = 65_536;
/// At most this many unfinished handshakes; beyond that the oldest is dropped (review F6/a6:
/// a flood of unauthenticated Hello1 from many addresses must not grow memory without bound).
pub const MAX_HANDSHAKES: usize = 1024;

/// Device without a chip: collects receipts for its owner's vault.
#[derive(Default)]
pub struct CollectorBox {
    pub receipts: Vec<Receipt>,
    /// All keys ever accepted, even after handover (against replay).
    seen: BTreeMap<(AccountId, u64), Hash32>,
}

/// Where a node holds its balance.
pub enum Wallet {
    /// Own vault (security chip; software for now).
    Vault(Box<dyn Vault>),
    /// Device without a chip (e.g. router, ESP32): collects receipts for its owner's
    /// vault and hands them over later. It cannot spend anything itself.
    Collector { owner: AccountId, box_: CollectorBox },
}

impl Wallet {
    pub fn collector(owner: AccountId) -> Wallet {
        Wallet::Collector { owner, box_: CollectorBox::default() }
    }
}

/// How a receipt reaches the recipient.
#[derive(Clone, Debug)]
pub enum Delivery {
    /// Directly to a neighbor.
    Neighbor { id: NodeId },
    /// Over several hops (onion route, last entry = destination node).
    Route { route: Vec<NodeId>, budget_per_byte: Amount },
    /// Not automatically at all: the sender passes the receipt on themselves (cash path).
    Manual,
}

pub struct Settings {
    /// Own price per relayed byte, free, also 0.
    pub price_per_byte: Amount,
    /// From this open amount on, the node sends an invoice.
    pub invoice_from: Amount,
    /// How much a node relays unpaid at most, per predecessor and in total
    /// (its service risk, not credit in the balance ledger).
    pub max_unpaid: Amount,
    pub max_unpaid_total: Amount,
    /// How far the own offer is passed on for free (draft: 3 hops).
    pub range: u8,
}

impl Default for Settings {
    fn default() -> Self {
        // amounts in units of 0.01 BYTE since 14.12.2026: 10,000 / 50,000 BYTE as before
        Settings { price_per_byte: 0, invoice_from: 1, max_unpaid: 1_000_000, max_unpaid_total: 5_000_000, range: 3 }
    }
}

pub struct Node {
    keys: KeySet,
    pub wallet: Wallet,
    genesis: Genesis,
    transport: Box<dyn Transport>,
    /// Open, verified connections and running handshakes (kept apart: a new
    /// handshake replaces an open connection only when it has finished itself).
    links: HashMap<Address, Link>,
    handshakes: HashMap<Address, Link>,
    /// Insertion order of `handshakes` (may hold stale addresses, cleaned lazily).
    handshake_order: VecDeque<Address>,
    address_of: HashMap<NodeId, Address>,
    pub settings: Settings,
    offer_nr: u64,
    pub known: HashMap<NodeId, Offer>,
    /// Relaying: what neighbors owe me (no invoice yet).
    pub to_receive: HashMap<NodeId, Amount>,
    /// Issued, still unpaid invoices: reference -> (debtor, amount).
    pub open_invoices: HashMap<Hash32, (NodeId, Amount)>,
    /// What I owe neighbors according to my own count.
    pub to_pay: HashMap<NodeId, Amount>,
    /// Invoices already paid (against paying twice).
    paid: HashSet<Hash32>,
    /// Neighbors that have already paid an invoice: the total limit does not apply to them,
    /// so that fake senders cannot lock out honest customers.
    payers_known: HashSet<NodeId>,
    /// Onions already delivered (against duplicate delivery at the destination).
    delivered: HashSet<Hash32>,
    pub inbox: Vec<String>,
    /// Receipts for handover by hand (cash path, e.g. by bus into the village)
    /// or those whose delivery failed. They are not lost.
    pub to_carry: Vec<Receipt>,
    /// Sent receipts, until they show up in a list of redeemed receipts (there
    /// is no proof of delivery; if a hop or the neighbor refuses, they can be
    /// resubmitted, stress test S8).
    in_transit: Vec<Receipt>,
    /// Whether the node can check online (internet or network reachable; set by the app).
    online: bool,
    /// Receipts without a chip, waiting for the online check.
    pub waiting: Vec<Receipt>,
    /// List of redeemed receipts (own and learned by gossip), append only.
    redeemed: Vec<Receipt>,
    redeemed_nr: BTreeMap<(AccountId, u64), Hash32>,
    /// Per account according to the list: (spent, redeemed received). Coverage in O(1).
    ledger: HashMap<AccountId, (Amount, Amount)>,
    /// How many entries of the list each neighbor already has from me.
    sent: HashMap<NodeId, usize>,
    /// Fingerprint (content, signature, credential) -> with chip. Each signature of a
    /// list entry is checked only once, even if it keeps coming.
    checked: HashMap<Hash32, bool>,
    pub journal: Vec<String>,
    pub consent: Consent,
    pub counters: Counters,
}

fn plus(m: &mut HashMap<NodeId, Amount>, k: NodeId, b: Amount) -> Result<(), Error> {
    let e = m.entry(k).or_insert(0);
    *e = e.checked_add(b).ok_or(Error::Overflow)?;
    Ok(())
}

fn sum<'a>(it: impl Iterator<Item = &'a Amount>) -> Amount {
    it.fold(0u128, |s, b| s.saturating_add(*b))
}

impl Node {
    pub fn new(keys: KeySet, wallet: Wallet, genesis: Genesis, transport: Box<dyn Transport>) -> Self {
        Node {
            keys,
            wallet,
            genesis,
            transport,
            links: HashMap::new(),
            handshakes: HashMap::new(),
            handshake_order: VecDeque::new(),
            address_of: HashMap::new(),
            settings: Settings::default(),
            offer_nr: 0,
            known: HashMap::new(),
            to_receive: HashMap::new(),
            open_invoices: HashMap::new(),
            to_pay: HashMap::new(),
            paid: HashSet::new(),
            payers_known: HashSet::new(),
            delivered: HashSet::new(),
            inbox: vec![],
            to_carry: vec![],
            in_transit: vec![],
            online: false,
            waiting: vec![],
            redeemed: vec![],
            redeemed_nr: BTreeMap::new(),
            ledger: HashMap::new(),
            sent: HashMap::new(),
            checked: HashMap::new(),
            journal: vec![],
            consent: Consent::default(),
            counters: Counters::default(),
        }
    }

    pub fn id(&self) -> NodeId {
        self.keys.id()
    }

    pub fn address(&self) -> Address {
        self.transport.own_address()
    }

    pub fn neighbors(&self) -> Vec<NodeId> {
        self.address_of.keys().copied().collect()
    }

    pub fn statistics(&self) -> Option<Report> {
        report(&self.consent, &self.counters)
    }

    fn log(&mut self, t: String) {
        self.journal.push(t);
    }

    /// Unpaid services rendered for a predecessor (without and with invoice).
    pub fn unpaid_from(&self, id: &NodeId) -> Amount {
        let open = sum(self.open_invoices.values().filter(|(k, _)| k == id).map(|(_, b)| b));
        self.to_receive.get(id).copied().unwrap_or(0).saturating_add(open)
    }

    pub fn unpaid_total(&self) -> Amount {
        sum(self.to_receive.values()).saturating_add(sum(self.open_invoices.values().map(|(_, b)| b)))
    }

    // ---------- CONNECT ----------

    pub fn connect(&mut self, to: &Address) -> Result<(), Error> {
        let (link, h1) = Link::start(&self.genesis.network_id());
        self.insert_handshake(to.clone(), link);
        self.transport.send(to, h1.encode())
    }

    /// Number of unfinished handshakes (bounded by `MAX_HANDSHAKES`).
    pub fn pending_handshakes(&self) -> usize {
        self.handshakes.len()
    }

    /// Remembers an unfinished handshake; drops the oldest one when the table is full.
    fn insert_handshake(&mut self, adr: Address, link: Link) {
        if self.handshakes.contains_key(&adr) {
            // Same address again (repeated Hello1): it moves to the back, not counted twice.
            self.handshake_order.retain(|a| a != &adr);
        } else {
            while self.handshakes.len() >= MAX_HANDSHAKES {
                let Some(old) = self.handshake_order.pop_front() else { break };
                self.handshakes.remove(&old);
            }
        }
        self.handshakes.insert(adr.clone(), link);
        self.handshake_order.push_back(adr);
        if self.handshake_order.len() > 4 * MAX_HANDSHAKES {
            let live = &self.handshakes;
            self.handshake_order.retain(|a| live.contains_key(a));
        }
    }

    fn link_ready(&mut self, adr: &Address, link: Link) {
        let Some(id) = link.peer_id() else { return };
        // Clean up old mappings of this address or this identity.
        self.address_of.retain(|k, a| a != adr && *k != id);
        self.links.insert(adr.clone(), link);
        self.address_of.insert(id, adr.clone());
        self.counters.neighbors = self.address_of.len() as u64;
        let a = self.own_offer();
        let _ = self.send_to_address(adr, &Message::Offer(a));
        // CONNECT: the whole list of redeemed receipts (the neighbor may be new).
        self.sent.remove(&id);
        self.send_list(id);
    }

    fn send_to_address(&mut self, adr: &Address, n: &Message) -> Result<(), Error> {
        let link = self.links.get_mut(adr).ok_or(Error::Transport("no connection"))?;
        let r = link.encrypt(&serde_json::to_vec(n).expect("serializable"))?;
        self.transport.send(adr, r.encode())
    }

    pub fn send_to(&mut self, id: &NodeId, n: &Message) -> Result<(), Error> {
        let adr = self.address_of.get(id).cloned().ok_or(Error::Transport("not a neighbor"))?;
        self.send_to_address(&adr, n)
    }

    // ---------- DISCOVER / OFFER ----------

    fn own_offer(&self) -> Offer {
        Offer::sign(&self.keys, &self.genesis.network_id(), self.settings.price_per_byte, self.offer_nr, self.settings.range)
    }

    /// Sets the own price (free, also 0) and announces it. Applies only to new
    /// relaying; running promises are in the onion layers and stay.
    pub fn set_price(&mut self, price: Amount) {
        self.settings.price_per_byte = price;
        self.offer_nr += 1;
        self.announce();
    }

    pub fn announce(&mut self) {
        let a = self.own_offer();
        for id in self.neighbors() {
            let _ = self.send_to(&id, &Message::Offer(a.clone()));
            self.send_list(id);
        }
    }

    fn receive_offer(&mut self, from: &Address, from_id: NodeId, a: Offer) {
        // DISCOVER/OFFER: give the neighbor what it does not yet have of my list.
        self.send_list(from_id);
        if !a.valid(&self.genesis.network_id()) || a.profile.id == self.id() {
            return;
        }
        if self.known.get(&a.profile.id).is_some_and(|old| old.nr >= a.nr) {
            return;
        }
        // Full table: only neighbors themselves and already known nodes, pass nothing on.
        if self.known.len() >= MAX_KNOWN && !self.known.contains_key(&a.profile.id) && a.profile.id != from_id {
            return;
        }
        self.known.insert(a.profile.id, a.clone());
        let range = a.range.min(self.settings.range);
        if range > 1 {
            let mut onward = a;
            onward.range = range - 1;
            let targets: Vec<Address> = self.address_of.values().filter(|x| *x != from).cloned().collect();
            for adr in targets {
                let _ = self.send_to_address(&adr, &Message::Offer(onward.clone()));
            }
        }
    }

    // ---------- DATA ----------

    fn resolve_route(&self, route: &[NodeId]) -> Result<Vec<Hop>, Error> {
        route
            .iter()
            .map(|id| {
                self.known
                    .get(id)
                    .map(|a| Hop { profile: a.profile.clone(), price: a.price_per_byte })
                    .ok_or(Error::Rule("node of the route unknown"))
            })
            .collect()
    }

    /// Price per byte that this route costs (visible before sending).
    pub fn route_price(&self, route: &[NodeId]) -> Result<Amount, Error> {
        route_price(&self.resolve_route(route)?)
    }

    /// What this node can still pay from its own balance (no credit).
    fn payable(&self) -> Amount {
        let can = match &self.wallet {
            Wallet::Vault(t) => t.balance(),
            Wallet::Collector { .. } => 0,
        };
        can.saturating_sub(sum(self.to_pay.values()))
    }

    /// Sends data over a route. If the price is above the budget, the sender refuses.
    pub fn send_data(&mut self, route: &[NodeId], content: &Content, budget_per_byte: Amount) -> Result<Amount, Error> {
        let first = *route.first().ok_or(Error::Rule("empty route"))?;
        if !self.address_of.contains_key(&first) {
            return Err(Error::Rule("first hop is not a neighbor"));
        }
        let hops = self.resolve_route(route)?;
        let price = route_price(&hops)?;
        if price > budget_per_byte {
            return Err(Error::Rule("route price above the budget, refused"));
        }
        let (onion, bytes) = build_onion(&hops, &serde_json::to_vec(content).expect("serializable"))?;
        let cost = (bytes as u128).checked_mul(price).ok_or(Error::Overflow)?;
        // No credit: only send what can be paid with one's own balance.
        if cost > self.payable() {
            return Err(Error::Rule("balance too low for relaying (there is no negative balance)"));
        }
        self.send_to(&first, &Message::Data { onion: hex::encode(&onion), price_per_byte: price, bytes })?;
        plus(&mut self.to_pay, first, cost)?;
        Ok(cost)
    }

    fn receive_data(&mut self, from: NodeId, onion: &[u8], price_stated: Amount, bytes_stated: u64) -> Result<(), Error> {
        let s = open_layer(&self.keys, onion)?;
        if (s.bytes as usize) < onion.len() {
            return Err(Error::Rule("billed bytes smaller than the true size"));
        }
        // The layer (from the route's sender) and the predecessor's promise must
        // match, otherwise an invoice would arise that nobody acknowledges.
        if s.promised != price_stated || s.bytes != bytes_stated {
            return Err(Error::Rule("predecessor's promise does not match the layer"));
        }
        let bytes = s.bytes as u128;
        let Some(next) = s.next else {
            let h = sha256(&[onion]);
            if !self.delivered.insert(h) {
                return Err(Error::Replay("onion already delivered"));
            }
            self.counters.bytes_received = self.counters.bytes_received.saturating_add(bytes as u64);
            let content: Content = serde_json::from_slice(&s.inner).map_err(|_| Error::Format("content"))?;
            match content {
                Content::Text(t) => self.inbox.push(t),
                Content::Receipt(q) => {
                    let b = self.accept_receipt(q)?;
                    self.log(format!("Receipt received over several hops: {b}"));
                }
            }
            return Ok(());
        };
        let margin = s.promised.checked_sub(s.price_next).ok_or(Error::Rule("promise smaller than onward price"))?;
        if margin < self.settings.price_per_byte {
            return Err(Error::Rule("promised price below my price"));
        }
        let claim = bytes.checked_mul(s.promised).ok_or(Error::Overflow)?;
        if claim > 0
            && (self.unpaid_from(&from).saturating_add(claim) > self.settings.max_unpaid
                || (!self.payers_known.contains(&from)
                    && self.unpaid_total().saturating_add(claim) > self.settings.max_unpaid_total))
        {
            return Err(Error::Rule("too much unpaid, not relaying"));
        }
        let cost_onward = bytes.checked_mul(s.price_next).ok_or(Error::Overflow)?;
        // No advance without cover: I must be able to pay the next hop myself.
        if cost_onward > self.payable() {
            return Err(Error::Rule("cannot pay the next hop (no negative balance)"));
        }
        if !self.address_of.contains_key(&next) {
            return Err(Error::Rule("next hop is not a neighbor"));
        }
        self.send_to(
            &next,
            &Message::Data { onion: hex::encode(&s.inner), price_per_byte: s.price_next, bytes: s.bytes },
        )?;
        self.counters.bytes_relayed = self.counters.bytes_relayed.saturating_add(bytes as u64);
        plus(&mut self.to_receive, from, claim)?;
        plus(&mut self.to_pay, next, cost_onward)?;
        let due = self.to_receive.get(&from).copied().unwrap_or(0);
        if due > 0 && due >= self.settings.invoice_from {
            self.issue_invoice(from)?;
        }
        Ok(())
    }

    /// Sends the neighbor an invoice for everything it owes for relaying.
    pub fn issue_invoice(&mut self, to: NodeId) -> Result<(), Error> {
        let amount = self.to_receive.remove(&to).unwrap_or(0);
        if amount == 0 {
            return Ok(());
        }
        let reference = random32();
        self.open_invoices.insert(reference, (to, amount));
        let account = self.account();
        self.send_to(&to, &Message::Invoice { amount, account, reference })
    }

    /// Reissues all still unpaid invoices (e.g. when the debtor
    /// has a balance by now). Free, over the control channel. Same number, so
    /// paid at most once.
    pub fn renew_invoices(&mut self) {
        let open: Vec<(Hash32, NodeId, Amount)> =
            self.open_invoices.iter().map(|(bz, (k, b))| (*bz, *k, *b)).collect();
        let account = self.account();
        for (reference, to, amount) in open {
            let _ = self.send_to(&to, &Message::Invoice { amount, account, reference });
        }
    }

    /// Writes off an invoice that will no longer be paid (own decision).
    pub fn write_off_invoice(&mut self, reference: &Hash32) -> bool {
        self.open_invoices.remove(reference).is_some()
    }

    fn receive_invoice(&mut self, from: NodeId, amount: Amount, account: AccountId, reference: Hash32) -> Result<(), Error> {
        if self.paid.contains(&reference) {
            return Err(Error::Replay("invoice already paid"));
        }
        let owed = self.to_pay.get(&from).copied().unwrap_or(0);
        if amount > owed {
            return Err(Error::Rule("invoice higher than my own count, refused"));
        }
        // Pay first, then reduce the own debt.
        self.pay(account, amount, reference, Delivery::Neighbor { id: from })?;
        self.paid.insert(reference);
        self.to_pay.insert(from, owed - amount);
        Ok(())
    }

    // ---------- TRANSFER ----------

    /// Account that this node receives money on (own vault or the owner's).
    pub fn account(&self) -> AccountId {
        match &self.wallet {
            Wallet::Vault(t) => t.account(),
            Wallet::Collector { owner, .. } => *owner,
        }
    }

    pub fn balance(&self) -> Amount {
        match &self.wallet {
            Wallet::Vault(t) => t.balance(),
            Wallet::Collector { box_, .. } => sum(box_.receipts.iter().map(|q| &q.amount)),
        }
    }

    pub fn vault(&mut self) -> Option<&mut Box<dyn Vault>> {
        match &mut self.wallet {
            Wallet::Vault(t) => Some(t),
            Wallet::Collector { .. } => None,
        }
    }

    /// Transfers or gifts `amount` to any account. The vault debits and
    /// signs the receipt; then it goes to the recipient according to `delivery`.
    pub fn transfer(&mut self, to: AccountId, amount: Amount, delivery: Delivery) -> Result<Receipt, Error> {
        self.pay(to, amount, [0; 32], delivery)
    }

    fn pay(&mut self, to: AccountId, amount: Amount, reference: Hash32, delivery: Delivery) -> Result<Receipt, Error> {
        let Wallet::Vault(t) = &mut self.wallet else { return Err(Error::Rule("collectors cannot pay")) };
        let q = t.pay(to, amount, reference)?;
        self.counters.transfers += 1;
        self.counters.byte_moved = self.counters.byte_moved.saturating_add(amount);
        let outcome = match delivery {
            Delivery::Neighbor { id } => self.send_to(&id, &Message::Receipt(q.clone())),
            Delivery::Route { route, budget_per_byte } => {
                self.send_data(&route, &Content::Receipt(q.clone()), budget_per_byte).map(|_| ())
            }
            Delivery::Manual => Err(Error::Transport("handover by hand")),
        };
        match outcome {
            Ok(()) => self.in_transit.push(q.clone()),
            Err(e) => {
                // Debited is debited: the receipt is kept and can travel another way;
                // the reference travels along, an invoice counts as paid even then.
                self.log(format!("Receipt to carry ({e})"));
                self.to_carry.push(q.clone());
            }
        }
        Ok(q)
    }

    /// Accepts a receipt (single rule): with a chip credential immediately, even offline;
    /// without a chip it waits until the node is online and can check it against the list of redeemed
    /// receipts (`Error::Offline` until then). A collector only carries it.
    /// If it carries the reference of an open own invoice with exactly its amount, the
    /// invoice is paid, no matter which way the receipt came.
    pub fn accept_receipt(&mut self, q: Receipt) -> Result<Amount, Error> {
        let with_chip = q.with_chip(&self.genesis)?;
        if let Wallet::Collector { owner, box_ } = &mut self.wallet {
            let b = collector_accept(*owner, box_, &q)?;
            self.counters.byte_moved = self.counters.byte_moved.saturating_add(b);
            // Without a chip the receipt is worth something to the owner only after the check.
            if with_chip {
                self.invoice_paid(&q);
            }
            return Ok(b);
        }
        if q.to != self.account() {
            return Err(Error::Proof("receipt is for another account"));
        }
        // If exactly this receipt to me is already in the list (e.g. announced in advance by a courier),
        // that does not block: the vault itself accepts each receipt only once.
        if !self.listed_for_me(&q) {
            self.already_redeemed(&q)?;
        }
        if !with_chip {
            if self.online {
                // Online, check immediately, independent of the waiting slot (against flooding).
                if let Some(b) = self.redeem_without_chip(&q)? {
                    return Ok(b);
                }
            }
            self.enqueue(q);
            return Err(Error::Offline(if self.online { "not covered yet" } else { "no chip, checkable only online" }));
        }
        let Wallet::Vault(t) = &mut self.wallet else { unreachable!("collector handled above") };
        let b = t.accept(&q, false).map_err(redeemed_error)?;
        self.credit(q);
        Ok(b)
    }

    /// Exactly this receipt (same content) to my account is already in the list.
    fn listed_for_me(&self, q: &Receipt) -> bool {
        q.to == self.account() && self.redeemed_nr.get(&q.key()) == Some(&q.hash())
    }

    /// Check a receipt without a chip against the list and credit it (call only online).
    /// `Ok(None)` = not covered yet, `Err` = finally refused.
    fn redeem_without_chip(&mut self, q: &Receipt) -> Result<Option<Amount>, Error> {
        // Already listed means: was covered when it was added (do not count twice).
        if !self.listed_for_me(q) {
            self.already_redeemed(q)?;
            if !self.covered(q) {
                return Ok(None);
            }
        }
        let Wallet::Vault(t) = &mut self.wallet else { return Err(Error::Rule("collector does not check")) };
        let b = t.accept(q, true).map_err(redeemed_error)?;
        self.credit(q.clone());
        Ok(Some(b))
    }

    /// Queues a receipt without a chip. If the waiting slot is full, a receipt that is uncovered
    /// according to the list yields to a covered one (throwaway keys do not displace honest ones).
    fn enqueue(&mut self, q: Receipt) {
        if self.waiting.iter().any(|w| w.key() == q.key()) {
            return;
        }
        if self.waiting.len() >= MAX_WAITING {
            if !self.covered(&q) {
                return;
            }
            let Some(i) = self.waiting.iter().position(|w| !self.covered(w)) else { return };
            self.waiting.swap_remove(i);
        }
        self.log(format!("Receipt without chip for {} waits for the online check", q.amount));
        self.waiting.push(q);
    }

    /// Sets whether the node can check online, and then checks the waiting receipts.
    pub fn set_online(&mut self, online: bool) {
        self.online = online;
        self.check_waiting();
    }

    pub fn is_online(&self) -> bool {
        self.online
    }

    /// The list of redeemed receipts that this node knows.
    pub fn redeemed(&self) -> &[Receipt] {
        &self.redeemed
    }

    fn already_redeemed(&self, q: &Receipt) -> Result<(), Error> {
        match self.redeemed_nr.get(&q.key()) {
            Some(h) if *h == q.hash() => Err(Error::Replay("receipt already redeemed")),
            Some(_) => Err(Error::DoubleSpend("payer's number already redeemed")),
            None => Ok(()),
        }
    }

    /// Covered (for receipts without a chip; chip/genesis is checked by the caller): everything the
    /// payer has spent according to the list (including this receipt) is at most as much as
    /// was redeemed to them according to the list. The list contains only covered entries, so one
    /// step suffices. O(1) via the maintained ledger.
    fn covered(&self, q: &Receipt) -> bool {
        let (spent, received) = self.ledger.get(&q.from).copied().unwrap_or((0, 0));
        spent.checked_add(q.amount).is_some_and(|s| s <= received)
    }

    fn check_waiting(&mut self) {
        if !self.online || self.waiting.is_empty() {
            return;
        }
        for q in std::mem::take(&mut self.waiting) {
            match self.redeem_without_chip(&q) {
                Ok(Some(b)) => self.log(format!("Receipt without chip checked online: {b} BYTE received")),
                Ok(None) => self.waiting.push(q),
                Err(e @ (Error::Replay(_) | Error::DoubleSpend(_))) => {
                    self.log(format!("Receipt without chip for {} discarded: number already redeemed ({e})", q.amount))
                }
                Err(e) => self.log(format!("Receipt without chip refused: {e}")),
            }
        }
    }

    fn credit(&mut self, q: Receipt) {
        self.counters.byte_moved = self.counters.byte_moved.saturating_add(q.amount);
        self.invoice_paid(&q);
        self.list_add(q);
    }

    fn invoice_paid(&mut self, q: &Receipt) {
        if self.open_invoices.get(&q.reference).is_some_and(|(_, b)| *b == q.amount) {
            if let Some((debtor, _)) = self.open_invoices.remove(&q.reference) {
                self.payers_known.insert(debtor);
            }
        }
    }

    /// Sent receipts that have not yet shown up in any list of redeemed receipts.
    pub fn in_transit(&self) -> &[Receipt] {
        &self.in_transit
    }

    fn list_add(&mut self, q: Receipt) {
        if !self.in_transit.is_empty() {
            self.in_transit.retain(|u| u.key() != q.key());
        }
        if self.redeemed_nr.insert(q.key(), q.hash()).is_none() {
            let spent = &mut self.ledger.entry(q.from).or_insert((0, 0)).0;
            *spent = spent.saturating_add(q.amount);
            let received = &mut self.ledger.entry(q.to).or_insert((0, 0)).1;
            *received = received.saturating_add(q.amount);
            self.redeemed.push(q);
        }
    }

    /// Sends the neighbor the part of my list that it does not yet have from me.
    fn send_list(&mut self, id: NodeId) {
        let from = self.sent.get(&id).copied().unwrap_or(0);
        if from >= self.redeemed.len() {
            return;
        }
        let to = (from + MAX_LIST).min(self.redeemed.len());
        let new = self.redeemed[from..to].to_vec();
        if self.send_to(&id, &Message::Redeemed(new)).is_ok() {
            self.sent.insert(id, to);
        }
    }

    /// Accepts only validly signed, covered entries with a new number, so that
    /// throwaway keys cannot fill the lists. Afterwards checks the waiting receipts.
    fn receive_list(&mut self, list: Vec<Receipt>) -> Result<(), Error> {
        if list.len() > MAX_LIST {
            return Err(Error::Format("list of redeemed receipts too long"));
        }
        // Check each signature exactly once. Accept chip/genesis immediately, hold back the rest
        // per payer; a payer is checked again only when, according to the list, it has
        // new income (linear instead of quadratic, regardless of order).
        // Known numbers first (without checking), each signature only once per node;
        // an invalid entry aborts the message (honest neighbors list only valid ones).
        let mut hold: HashMap<AccountId, Vec<Receipt>> = HashMap::new();
        let mut stack: Vec<AccountId> = vec![];
        let mut broken = false;
        for q in list {
            if self.redeemed_nr.contains_key(&q.key()) {
                continue;
            }
            let Ok(chip) = self.with_chip_cached(&q) else {
                broken = true;
                break;
            };
            if chip {
                stack.push(q.to);
                self.list_add(q);
            } else {
                stack.push(q.from);
                hold.entry(q.from).or_default().push(q);
            }
        }
        while let Some(account) = stack.pop() {
            let Some(qs) = hold.remove(&account) else { continue };
            let mut rest = vec![];
            for q in qs {
                if self.redeemed_nr.contains_key(&q.key()) {
                    continue;
                }
                if self.covered(&q) {
                    stack.push(q.to);
                    self.list_add(q);
                } else {
                    rest.push(q);
                }
            }
            if !rest.is_empty() {
                hold.insert(account, rest);
            }
        }
        self.check_waiting();
        if broken {
            return Err(Error::Proof("list with invalid entry, rest discarded"));
        }
        Ok(())
    }

    /// `Receipt::with_chip` with memory: the same version (content, signature, credential)
    /// is checked only once. Invalid ones are not remembered (the message aborts).
    fn with_chip_cached(&mut self, q: &Receipt) -> Result<bool, Error> {
        let (k, w, ws) = q.credential.as_ref().map(|a| (a.account.0.to_vec(), a.root.0.to_vec(), a.sig.0.clone())).unwrap_or_default();
        let fp = sha256(&[&q.hash(), &q.sig.0, &k, &w, &ws]);
        if let Some(chip) = self.checked.get(&fp) {
            return Ok(*chip);
        }
        let chip = q.with_chip(&self.genesis)?;
        if self.checked.len() >= MAX_CHECKED {
            self.checked.clear();
        }
        self.checked.insert(fp, chip);
        Ok(chip)
    }

    /// Collector hands over all collected receipts (to the owner's vault).
    pub fn hand_over_collection(&mut self) -> Vec<Receipt> {
        match &mut self.wallet {
            Wallet::Collector { box_, .. } => std::mem::take(&mut box_.receipts),
            Wallet::Vault(_) => vec![],
        }
    }

    // ---------- Event loop ----------

    /// Processes at most one incoming frame. Returns true if something arrived.
    pub fn step(&mut self) -> bool {
        let Some((from, raw)) = self.transport.receive() else { return false };
        if let Err(e) = self.process_frame(&from, &raw) {
            self.log(format!("refused from {from}: {e}"));
        }
        true
    }

    fn process_frame(&mut self, from: &Address, raw: &[u8]) -> Result<(), Error> {
        let r = LinkFrame::decode(raw)?;
        match &r {
            LinkFrame::Hello1 { e, .. } => {
                // Simultaneous connection setup: the smaller one-way key stays initiator.
                if let Some(own) = self.handshakes.get(from).and_then(|l| l.own_e()) {
                    if own < *e {
                        return Ok(());
                    }
                }
                let (link, h2) = Link::accept(&self.keys, &self.genesis.network_id(), &r)?;
                self.insert_handshake(from.clone(), link);
                self.transport.send(from, h2.encode())
            }
            LinkFrame::Hello2 { .. } => {
                let mut link = self.handshakes.remove(from).ok_or(Error::Format("unexpected Hello2"))?;
                let h3 = link.hello2(&self.keys, &r)?;
                self.transport.send(from, h3.encode())?;
                self.link_ready(from, link);
                Ok(())
            }
            LinkFrame::Hello3 { .. } => {
                let mut link = self.handshakes.remove(from).ok_or(Error::Format("unexpected Hello3"))?;
                link.hello3(&r)?;
                self.link_ready(from, link);
                Ok(())
            }
            LinkFrame::Data { .. } => {
                let link = self.links.get_mut(from).ok_or(Error::Format("no connection"))?;
                let plain = link.decrypt(&r)?;
                let id = link.peer_id().ok_or(Error::Format("connection not open"))?;
                let n: Message = serde_json::from_slice(&plain).map_err(|_| Error::Format("message"))?;
                self.message(from, id, n)
            }
        }
    }

    fn message(&mut self, adr: &Address, from: NodeId, n: Message) -> Result<(), Error> {
        match n {
            Message::Offer(a) => {
                self.receive_offer(adr, from, a);
                Ok(())
            }
            Message::Data { onion, price_per_byte, bytes } => {
                let z = hex::decode(onion).map_err(|_| Error::Format("onion"))?;
                self.receive_data(from, &z, price_per_byte, bytes)
            }
            Message::Receipt(q) => {
                let b = self.accept_receipt(q)?;
                self.log(format!("{b} BYTE received"));
                Ok(())
            }
            Message::Invoice { amount, account, reference } => self.receive_invoice(from, amount, account, reference),
            Message::Redeemed(list) => self.receive_list(list),
        }
    }
}

/// The vault already knows the receipt: same message as for the list.
fn redeemed_error(e: Error) -> Error {
    match e {
        Error::Replay(_) => Error::Replay("receipt already redeemed"),
        other => other,
    }
}

fn collector_accept(owner: AccountId, box_: &mut CollectorBox, q: &Receipt) -> Result<Amount, Error> {
    // The collector also carries receipts without a chip; the owner must check and accept them.
    if let Some(old) = box_.seen.get(&q.key()) {
        return Err(if *old == q.hash() {
            Error::Replay("receipt already collected")
        } else {
            Error::DoubleSpend("second receipt with the same number")
        });
    }
    if q.to != owner {
        return Err(Error::Proof("receipt is not for my owner"));
    }
    box_.seen.insert(q.key(), q.hash());
    box_.receipts.push(q.clone());
    Ok(q.amount)
}
