//! Coin vault: balance as coins with one-shot keys instead of an account (software simulation).
//!
//! Background: docs/research/BUILT-IN-CHIPS-OFFLINE.md, sections 2 and 7. An app may use
//! the chip in the phone only for signing, not for debiting. So the
//! chip holds no balance but many one-shot keys (Android `setMaxUsageCount(1)`):
//!
//! - **Coin** = value 2^tier, bound to an own one-shot key of the owner.
//!   Powers of two, so that every amount works with few coins (binary decomposition).
//! - **Paying** = a `Spend`: the chosen coins (inputs) each sign exactly
//!   once; outputs are the amount as coins to fresh keys of the recipient and the
//!   change to fresh keys of the payer. Sum of outputs = sum of inputs.
//! - **A second time is impossible:** the chip itself refuses the second signature.
//! - **Offline, a payment counts** only if every signature in its whole provenance comes
//!   from an attested one-shot key (`OneShotCredential` with the limit in the chip, root
//!   from the genesis); otherwise only after the online check.
//! - **Reconciliation:** redeemed coins (the signed spends) are exchanged by devices via
//!   gossip; two valid spends of the same coin prove a broken chip.
//!
//! Fixed supply (only the genesis creates coins, start in the first vault), no negative balance, no
//! credit, no confirmers, no amount limits.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::balance::{AccountId, Amount};
use crate::crypto::{sha256, verify, Hash32, KeySet, NodeId, Signature};
use crate::Error;

pub type CoinId = Hash32;

/// Highest denomination: 2^127, so that every coin fits into an `Amount` (u128).
pub const MAX_TIER: u8 = 127;
/// At most this many learned spends with (yet) unknown provenance (against flooding).
pub const MAX_LEARNED: usize = 1024;

/// Simulated key attestation (on Android: certificate chain up to the Google root,
/// `USAGE_COUNT_LIMIT=1` in the hardwareEnforced list).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OneShotCredential {
    pub key: AccountId,
    pub root: NodeId,
    /// true = the chip itself enforces "exactly once" (measurement green); false = only the
    /// Android software (measurement yellow, e.g. phone D with Keymaster 4.1).
    pub one_shot_in_chip: bool,
    pub sig: Signature,
}

impl OneShotCredential {
    fn bytes(key: &AccountId, one_shot_in_chip: bool) -> Vec<u8> {
        [b"BYTE-oneshot-credential".as_slice(), &key.0, &[one_shot_in_chip as u8]].concat()
    }

    pub fn issue(root: &KeySet, key: AccountId, one_shot_in_chip: bool) -> OneShotCredential {
        let sig = root.sign(&Self::bytes(&key, one_shot_in_chip));
        OneShotCredential { key, root: root.id(), one_shot_in_chip, sig }
    }

    /// Counts offline: root from the genesis, signature genuine, limit in the chip.
    /// Fingerprint of the whole credential; signed by the input since spend format v2, so that
    /// nobody can strip or swap it on the way (same pattern as review F4 for receipts).
    pub fn digest(&self) -> Hash32 {
        sha256(&[b"BYTE-oneshot-digest", &self.key.0, &self.root.0, &[self.one_shot_in_chip as u8], &self.sig.0])
    }

    pub fn valid_offline(&self, g: &CoinGenesis) -> bool {
        self.one_shot_in_chip
            && g.roots.contains(&self.root)
            && verify(&self.root, &Self::bytes(&self.key, self.one_shot_in_chip), &self.sig)
    }
}

/// Which kind of device the vault plays (corresponds to the traffic light of the measuring app).
pub enum DeviceKind {
    /// Green: one-shot key in the chip, attested. The key is the simulated
    /// manufacturer root that issues the credentials.
    Chip(KeySet),
    /// Yellow: hardware key, but only the Android software enforces the limit.
    SoftwareLimitOnly(KeySet),
    /// Red: no hardware keystore (PC, iPhone, older phones). No credential.
    NoChip,
}

/// A key in the (simulated) chip.
struct OneShotKey {
    k: KeySet,
    credential: Option<OneShotCredential>,
    /// The keystore counts the uses (with `NoChip` there is no limit).
    one_shot: bool,
    used: bool,
    /// Has already received a coin (every coin needs its own key).
    assigned: bool,
}

impl OneShotKey {
    fn sign(&mut self, data: &[u8]) -> Result<Signature, Error> {
        if self.one_shot && self.used {
            return Err(Error::DoubleSpend("one-shot key already used, the chip refuses"));
        }
        self.used = true;
        Ok(self.k.sign(data))
    }

    fn clone_for_test(&self) -> Self {
        OneShotKey {
            k: self.k.clone_for_test(),
            credential: self.credential.clone(),
            one_shot: self.one_shot,
            used: self.used,
            assigned: self.assigned,
        }
    }
}

/// Output of a spend = new coin with value 2^tier for the key `to`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Output {
    pub to: AccountId,
    pub tier: u8,
}

impl Output {
    pub fn value(&self) -> Result<Amount, Error> {
        if self.tier > MAX_TIER {
            return Err(Error::Rule("coin tier too large"));
        }
        Ok(1u128 << self.tier)
    }
}

/// Input = a spent coin together with the signature of its one-shot key.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Input {
    pub coin: CoinId,
    /// The key of the coin (makes gossip entries checkable on their own).
    pub key: AccountId,
    pub credential: Option<OneShotCredential>,
    pub sig: Signature,
}

/// The receipt in the coin model: inputs are spent once, outputs are created anew.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spend {
    pub network: Hash32,
    pub inputs: Vec<Input>,
    pub outputs: Vec<Output>,
    /// Freely chosen, co-signed payment reference (e.g. invoice number), otherwise zeros.
    pub reference: Hash32,
}

impl Spend {
    /// What every input signs: everything except the signatures; of each credential its digest
    /// (zeros = none). v2: credentials signed, a relay cannot downgrade a payment (review F4).
    pub fn signed_bytes(&self) -> Vec<u8> {
        let mut b = b"BYTE-spend-v2".to_vec();
        b.extend_from_slice(&self.network);
        b.extend_from_slice(&(self.inputs.len() as u32).to_le_bytes());
        for e in &self.inputs {
            b.extend_from_slice(&e.coin);
            b.extend_from_slice(&e.key.0);
            b.extend_from_slice(&e.credential.as_ref().map(OneShotCredential::digest).unwrap_or([0; 32]));
        }
        b.extend_from_slice(&(self.outputs.len() as u32).to_le_bytes());
        for a in &self.outputs {
            b.extend_from_slice(&a.to.0);
            b.push(a.tier);
        }
        b.extend_from_slice(&self.reference);
        b
    }

    pub fn hash(&self) -> Hash32 {
        sha256(&[&self.signed_bytes()])
    }

    pub fn coin_id(&self, index: usize) -> CoinId {
        coin_id_of(&self.hash(), index)
    }

    /// Approximate size in a compact binary form (without JSON), for estimates.
    pub fn binary_size(&self) -> usize {
        // The credential digests (32 per input) are derived, they do not travel.
        self.signed_bytes().len() - 32 * self.inputs.len()
            + self.inputs.iter().map(|e| 64 + if e.credential.is_some() { 129 } else { 0 }).sum::<usize>()
    }

    pub fn sum_out(&self) -> Result<Amount, Error> {
        self.outputs.iter().try_fold(0u128, |s, a| s.checked_add(a.value()?).ok_or(Error::Overflow))
    }

    /// The signatures match the named keys (without provenance).
    pub fn signatures_valid(&self) -> bool {
        let b = self.signed_bytes();
        self.inputs.iter().all(|e| verify(&e.key, &b, &e.sig))
    }
}

pub fn coin_id_of(spend: &Hash32, index: usize) -> CoinId {
    sha256(&[b"BYTE-coin", spend, &(index as u32).to_le_bytes()])
}

/// The start: a spend without inputs, signed by a one-time key
/// that is destroyed afterwards. Coins are created only here.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoinGenesis {
    pub name: String,
    /// Roots whose one-shot credentials are trusted offline (manufacturer attestation).
    pub roots: Vec<NodeId>,
    pub issuer: NodeId,
    pub start: Spend,
    pub sig: Signature,
}

impl CoinGenesis {
    fn network_pre(name: &str, roots: &[NodeId], issuer: &NodeId) -> Hash32 {
        let w: Vec<u8> = roots.iter().flat_map(|k| k.0).collect();
        sha256(&[b"BYTE-coin-network", name.as_bytes(), &w, &issuer.0])
    }

    pub fn network_id(&self) -> Hash32 {
        Self::network_pre(&self.name, &self.roots, &self.issuer)
    }

    /// Creates `supply` BYTE as coins (binary decomposition) in the first vault. The
    /// one-time key does not leave the function: after that no BYTE is ever created again.
    pub fn create(name: &str, roots: Vec<NodeId>, supply: Amount, device: DeviceKind) -> Result<(CoinGenesis, CoinVault), Error> {
        if supply == 0 {
            return Err(Error::Rule("genesis without supply"));
        }
        let once = KeySet::new();
        let network = Self::network_pre(name, &roots, &once.id());
        let mut first = CoinVault::raw(device, None);
        let tiers = decompose(supply);
        let to = first.receiving_keys(tiers.len());
        let start = Spend {
            network,
            inputs: vec![],
            outputs: tiers.into_iter().zip(to).map(|(tier, to)| Output { to, tier }).collect(),
            reference: [0; 32],
        };
        let sig = once.sign(&start.signed_bytes());
        let g = CoinGenesis { name: name.into(), roots, issuer: once.id(), start, sig };
        g.verify()?;
        first.genesis = Some(g.clone());
        first.adopt_start()?;
        Ok((g, first))
    }

    pub fn total_supply(&self) -> Result<Amount, Error> {
        self.start.sum_out()
    }

    pub fn verify(&self) -> Result<(), Error> {
        if !self.start.inputs.is_empty()
            || self.start.network != self.network_id()
            || self.start.outputs.is_empty()
            || !verify(&self.issuer, &self.start.signed_bytes(), &self.sig)
        {
            return Err(Error::Proof("genesis invalid"));
        }
        self.total_supply()?;
        Ok(())
    }
}

/// Binary decomposition: the tiers of the set bits, e.g. 13 -> [0, 2, 3].
pub fn decompose(amount: Amount) -> Vec<u8> {
    (0..=MAX_TIER).filter(|s| amount & (1u128 << s) != 0).collect()
}

/// How many fresh keys the recipient must supply for `amount`.
pub fn keys_needed(amount: Amount) -> usize {
    amount.count_ones() as usize
}

/// What travels from payer to recipient: the spend and its provenance back to the genesis.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Payment {
    pub spend: Spend,
    /// All earlier spends that the inputs come from (without genesis), oldest first.
    /// Grows with every handover (Chaum & Pedersen 1992), see docs.
    pub proof: Vec<Spend>,
}

impl Payment {
    pub fn size_bytes(&self) -> usize {
        serde_json::to_vec(self).map(|v| v.len()).unwrap_or(0)
    }

    pub fn binary_size(&self) -> usize {
        self.proof.iter().chain(std::iter::once(&self.spend)).map(|a| a.binary_size()).sum()
    }

    /// Shorten the history: leaves out what the recipient has already checked according to its state
    /// (its state arrives with CONNECT or reconciliation). If something is still missing, it refuses with
    /// `Error::Proof`, never accepts wrongly.
    pub fn shorten(&mut self, recipient_state: &BTreeSet<ShortId>) {
        self.proof.retain(|a| !recipient_state.contains(&short_id(&a.hash())));
    }
}

/// Length of a short ID in bytes. 16 bytes (128 bits): finding two spends with the same short ID
/// costs about 2^64 hash attempts. With 8 bytes about 2^32 attempts were enough, and a double
/// spender could hide the second spend behind the short ID of the first (reconciliation then never
/// forwards it, `shorten` drops it from the history).
pub const SHORT_ID_LEN: usize = 16;

/// Short identifier of a spend (first 16 bytes of the hash) for compact reconciliation lists.
pub type ShortId = [u8; SHORT_ID_LEN];

pub fn short_id(h: &Hash32) -> ShortId {
    let mut k = [0u8; SHORT_ID_LEN];
    k.copy_from_slice(&h[..SHORT_ID_LEN]);
    k
}

/// Checked provenance: spends whose whole chain up to the genesis is already checked. What
/// is listed here, a payer need not send along again (shorten history).
#[derive(Clone, Debug, Default)]
pub struct ProvenanceBook {
    spends: BTreeMap<Hash32, Spend>,
    /// true = the whole chain comes from attested one-shot keys (counts offline).
    offline: BTreeMap<Hash32, bool>,
    source: BTreeMap<CoinId, (Hash32, usize)>,
    spent: BTreeMap<CoinId, Hash32>,
    /// Order of entry (parents before children), for reconciliation.
    order: Vec<Hash32>,
}

impl ProvenanceBook {
    pub fn new(g: &CoinGenesis) -> Self {
        let mut b = ProvenanceBook::default();
        b.add(g.start.hash(), g.start.clone(), true);
        b
    }

    fn add(&mut self, h: Hash32, a: Spend, offline: bool) {
        if self.spends.contains_key(&h) {
            return;
        }
        for i in 0..a.outputs.len() {
            self.source.insert(coin_id_of(&h, i), (h, i));
        }
        for e in &a.inputs {
            self.spent.insert(e.coin, h);
        }
        self.spends.insert(h, a);
        self.offline.insert(h, offline);
        self.order.push(h);
    }

    pub fn knows(&self, h: &Hash32) -> bool {
        self.spends.contains_key(h)
    }

    /// State for reconciliation and shortening: short IDs of all checked spends.
    pub fn state(&self) -> BTreeSet<ShortId> {
        self.order.iter().map(short_id).collect()
    }

    pub fn count(&self) -> usize {
        self.spends.len()
    }

    /// All ancestors of `h` in the book (without `h`).
    fn ancestors(&self, h: &Hash32) -> BTreeSet<Hash32> {
        let mut v = BTreeSet::new();
        let mut open = vec![*h];
        while let Some(x) = open.pop() {
            let Some(a) = self.spends.get(&x) else { continue };
            for e in &a.inputs {
                if let Some((q, _)) = self.source.get(&e.coin)
                    && v.insert(*q)
                {
                    open.push(*q);
                }
            }
        }
        v
    }
}

/// Checks spends from `pool` (unchecked) against the `book` (checked), from the `targets` back
/// to something known or to the genesis: signatures, sums, network, uniqueness. Returns the
/// newly checked spends, parents before children, each with "counts offline".
fn check_chain(g: &CoinGenesis, book: &ProvenanceBook, pool: &[&Spend], targets: &[Hash32]) -> Result<Vec<(Hash32, Spend, bool)>, Error> {
    let network = g.network_id();
    let mut fresh: BTreeMap<Hash32, &Spend> = BTreeMap::new();
    let mut source: BTreeMap<CoinId, (Hash32, usize)> = BTreeMap::new();
    for a in pool {
        let h = a.hash();
        if book.knows(&h) {
            continue;
        }
        for i in 0..a.outputs.len() {
            source.insert(coin_id_of(&h, i), (h, i));
        }
        fresh.insert(h, *a);
    }
    let output = |m: &CoinId| -> Option<(Hash32, &Output)> {
        let (qh, qi) = source.get(m).or_else(|| book.source.get(m)).copied()?;
        let a = fresh.get(&qh).copied().or_else(|| book.spends.get(&qh))?;
        Some((qh, &a.outputs[qi]))
    };
    let mut done: BTreeMap<Hash32, bool> = BTreeMap::new();
    let mut result = vec![];
    let mut spent: BTreeMap<CoinId, Hash32> = BTreeMap::new();
    let mut stack: Vec<(Hash32, bool)> = targets.iter().rev().map(|h| (*h, false)).collect();
    let mut in_progress = BTreeSet::new();
    while let Some((h, parents_done)) = stack.pop() {
        if book.knows(&h) || done.contains_key(&h) {
            continue;
        }
        let a = *fresh.get(&h).ok_or(Error::Proof("provenance of a coin missing"))?;
        if !parents_done {
            if !in_progress.insert(h) {
                return Err(Error::Proof("provenance is circular"));
            }
            stack.push((h, true));
            for e in &a.inputs {
                let (qh, _) = output(&e.coin).ok_or(Error::Proof("provenance of a coin missing"))?;
                stack.push((qh, false));
            }
            continue;
        }
        if a.network != network {
            return Err(Error::Proof("spend from another network"));
        }
        if a.inputs.is_empty() {
            return Err(Error::Proof("spend without input outside the genesis"));
        }
        if a.outputs.is_empty() {
            return Err(Error::Rule("spend without output"));
        }
        let bytes = a.signed_bytes();
        let mut sum_in: Amount = 0;
        let mut offline = true;
        let mut here = BTreeSet::new();
        for e in &a.inputs {
            if !here.insert(e.coin) {
                return Err(Error::DoubleSpend("coin twice in the same spend"));
            }
            let (qh, out) = output(&e.coin).ok_or(Error::Proof("provenance of a coin missing"))?;
            if e.key != out.to || !verify(&e.key, &bytes, &e.sig) {
                return Err(Error::Proof("signature of the coin wrong"));
            }
            let already = book.spent.get(&e.coin).or_else(|| spent.get(&e.coin));
            if matches!(already, Some(old) if *old != h) {
                return Err(Error::DoubleSpend("coin spent twice in the provenance"));
            }
            spent.insert(e.coin, h);
            let parent_offline = book.offline.get(&qh).or_else(|| done.get(&qh)).copied().unwrap_or(false);
            offline &= parent_offline && matches!(&e.credential, Some(w) if w.key == e.key && w.valid_offline(g));
            sum_in = sum_in.checked_add(out.value()?).ok_or(Error::Overflow)?;
        }
        if a.sum_out()? != sum_in {
            return Err(Error::Rule("sum of outputs not equal to sum of inputs"));
        }
        done.insert(h, offline);
        result.push((h, a.clone(), offline));
    }
    Ok(result)
}

/// Checks a payment without a network and without prior knowledge: signatures, sums, provenance up to the
/// genesis and uniqueness within the provenance. `Ok(true)` = every signature of the whole
/// chain comes from an attested one-shot key (counts offline), `Ok(false)` = only after
/// the online check. This is how a recipient recognizes offline whether a coin comes from a secure
/// vault.
pub fn verify_payment(g: &CoinGenesis, z: &Payment) -> Result<bool, Error> {
    g.verify()?;
    let book = ProvenanceBook::new(g);
    let pool: Vec<&Spend> = z.proof.iter().chain(std::iter::once(&z.spend)).collect();
    let h = z.spend.hash();
    let fresh = check_chain(g, &book, &pool, &[h])?;
    Ok(fresh.iter().find(|(x, _, _)| *x == h).map(|(_, _, o)| *o).unwrap_or(false))
}

#[derive(Clone, Debug)]
struct Coin {
    spend: Hash32,
    to: AccountId,
    tier: u8,
}

/// Backup of the app data (coin list). The keys stay in the chip and are not
/// restored: a used one-shot key stays used.
#[derive(Clone)]
pub struct CoinState {
    coins: BTreeMap<CoinId, Coin>,
}

pub struct CoinVault {
    genesis: Option<CoinGenesis>,
    device: DeviceKind,
    keys: BTreeMap<AccountId, OneShotKey>,
    coins: BTreeMap<CoinId, Coin>,
    /// Checked provenance of own and seen coins.
    book: ProvenanceBook,
    /// Spends learned by gossip whose provenance is not (yet) checked.
    learned: BTreeMap<Hash32, Spend>,
    /// Reconciliation: redeemed coins (coin, key) -> spend, own and learned by gossip.
    redeemed: BTreeMap<(CoinId, AccountId), Hash32>,
    /// Proven double spends (two valid spends of the same coin).
    pub proofs: Vec<(Spend, Spend)>,
    /// The two spends of each proven double spend. Disputed is only what
    /// descends from them (the affected strand), not the rest.
    disputed: BTreeSet<Hash32>,
    accepted: BTreeSet<Hash32>,
}

impl CoinVault {
    fn raw(device: DeviceKind, genesis: Option<CoinGenesis>) -> Self {
        let book = genesis.as_ref().map(ProvenanceBook::new).unwrap_or_default();
        CoinVault {
            genesis,
            device,
            keys: BTreeMap::new(),
            coins: BTreeMap::new(),
            book,
            learned: BTreeMap::new(),
            redeemed: BTreeMap::new(),
            proofs: vec![],
            disputed: BTreeSet::new(),
            accepted: BTreeSet::new(),
        }
    }

    pub fn new(genesis: CoinGenesis, device: DeviceKind) -> Self {
        Self::raw(device, Some(genesis))
    }

    fn g(&self) -> &CoinGenesis {
        self.genesis.as_ref().expect("vault without genesis")
    }

    pub fn kind(&self) -> &'static str {
        match self.device {
            DeviceKind::Chip(_) => "oneshot-chip",
            DeviceKind::SoftwareLimitOnly(_) => "oneshot-software",
            DeviceKind::NoChip => "without-chip",
        }
    }

    fn adopt_start(&mut self) -> Result<(), Error> {
        let start = self.g().start.clone();
        let h = start.hash();
        self.book = ProvenanceBook::new(self.g());
        for (i, a) in start.outputs.iter().enumerate() {
            self.register_coin(h, i, a)?;
        }
        self.accepted.insert(h);
        Ok(())
    }

    fn register_coin(&mut self, h: Hash32, i: usize, out: &Output) -> Result<(), Error> {
        let k = self.keys.get_mut(&out.to).ok_or(Error::Proof("key not from this vault"))?;
        if k.assigned || k.used {
            return Err(Error::Rule("key already assigned (every coin needs its own)"));
        }
        k.assigned = true;
        self.coins.insert(coin_id_of(&h, i), Coin { spend: h, to: out.to, tier: out.tier });
        Ok(())
    }

    /// Creates `n` fresh one-shot keys in the chip and returns the public keys
    /// (with credential on chip devices). The payer needs `keys_needed(amount)` of them.
    pub fn receiving_keys(&mut self, n: usize) -> Vec<AccountId> {
        (0..n).map(|_| self.fresh_key()).collect()
    }

    fn fresh_key(&mut self) -> AccountId {
        let k = KeySet::new();
        let id = k.id();
        let (credential, one_shot) = match &self.device {
            DeviceKind::Chip(w) => (Some(OneShotCredential::issue(w, id, true)), true),
            DeviceKind::SoftwareLimitOnly(w) => (Some(OneShotCredential::issue(w, id, false)), true),
            DeviceKind::NoChip => (None, false),
        };
        self.keys.insert(id, OneShotKey { k, credential, one_shot, used: false, assigned: false });
        id
    }

    pub fn balance(&self) -> Amount {
        // Cannot overflow: the total supply fits into an Amount.
        self.coins.values().map(|m| 1u128 << m.tier).sum()
    }

    /// Values of the living coins, ascending.
    pub fn coin_values(&self) -> Vec<Amount> {
        let mut v: Vec<Amount> = self.coins.values().map(|m| 1u128 << m.tier).collect();
        v.sort();
        v
    }

    /// Chooses coins for `amount`: the smallest single coin that suffices, otherwise the largest
    /// first until it suffices. No negative balance.
    fn select(&self, amount: Amount) -> Result<Vec<CoinId>, Error> {
        if self.balance() < amount {
            return Err(Error::Rule("balance too low (there is no negative balance)"));
        }
        let mut list: Vec<(&CoinId, &Coin)> = self.coins.iter().collect();
        list.sort_by_key(|(_, m)| m.tier);
        if let Some((id, _)) = list.iter().find(|(_, m)| (1u128 << m.tier) >= amount) {
            return Ok(vec![**id]);
        }
        let mut chosen = vec![];
        let mut sum: Amount = 0;
        for (id, m) in list.iter().rev() {
            chosen.push(**id);
            sum += 1u128 << m.tier;
            if sum >= amount {
                break;
            }
        }
        Ok(chosen)
    }

    /// Pays `amount` to the recipient's fresh keys `to` (exactly
    /// `keys_needed(amount)` of them). Each chosen coin signs once;
    /// the change goes to new own one-shot keys.
    pub fn pay(&mut self, amount: Amount, to: &[AccountId], reference: Hash32) -> Result<Payment, Error> {
        if amount == 0 {
            return Err(Error::Rule("amount 0 needs no payment"));
        }
        let tiers = decompose(amount);
        if to.len() != tiers.len() {
            return Err(Error::Rule("wrong number of recipient keys"));
        }
        if to.iter().any(|k| self.keys.contains_key(k)) {
            return Err(Error::Rule("payment to oneself"));
        }
        if to.iter().collect::<BTreeSet<_>>().len() != to.len() {
            return Err(Error::Rule("recipient keys duplicated"));
        }
        let chosen = self.select(amount)?;
        let sum: Amount = chosen.iter().map(|id| 1u128 << self.coins[id].tier).sum();
        let mut outputs: Vec<Output> = tiers.into_iter().zip(to).map(|(tier, to)| Output { to: *to, tier }).collect();
        for tier in decompose(sum - amount) {
            let k = self.fresh_key();
            outputs.push(Output { to: k, tier });
        }
        self.spend(chosen, outputs, reference)
    }

    /// Change: merges all coins into the binary decomposition of the balance (few living
    /// keys, because chip memory is limited). Stays in the own vault.
    pub fn consolidate(&mut self) -> Result<Option<Payment>, Error> {
        let sum = self.balance();
        if self.coins.len() <= keys_needed(sum) {
            return Ok(None);
        }
        let all: Vec<CoinId> = self.coins.keys().copied().collect();
        let outputs = decompose(sum).into_iter().map(|tier| Output { to: self.fresh_key(), tier }).collect();
        self.spend(all, outputs, [0; 32]).map(Some)
    }

    fn spend(&mut self, inputs: Vec<CoinId>, outputs: Vec<Output>, reference: Hash32) -> Result<Payment, Error> {
        // Check beforehand that every key can still sign (otherwise a coin would be burned).
        for id in &inputs {
            let k = &self.keys[&self.coins[id].to];
            if k.one_shot && k.used {
                return Err(Error::DoubleSpend("one-shot key already used, the chip refuses"));
            }
        }
        let mut a = Spend {
            network: self.g().network_id(),
            inputs: inputs
                .iter()
                .map(|id| {
                    let to = self.coins[id].to;
                    Input { coin: *id, key: to, credential: self.keys[&to].credential.clone(), sig: Signature(vec![]) }
                })
                .collect(),
            outputs,
            reference,
        };
        let bytes = a.signed_bytes();
        for e in a.inputs.iter_mut() {
            e.sig = self.keys.get_mut(&e.key).expect("own coin").sign(&bytes)?;
        }
        let proof = self.proof_for(&inputs);
        let h = a.hash();
        let g = self.g().clone();
        let mut offline = true;
        for e in &a.inputs {
            let m = &self.coins[&e.coin];
            offline &= self.book.offline.get(&m.spend).copied().unwrap_or(false)
                && matches!(&e.credential, Some(w) if w.valid_offline(&g));
        }
        for id in &inputs {
            let m = self.coins.remove(id).expect("own coin");
            self.redeemed.insert((*id, m.to), h);
        }
        self.book.add(h, a.clone(), offline);
        // Change (and when consolidating, everything) to own keys.
        for (i, out) in a.outputs.iter().enumerate() {
            if self.keys.contains_key(&out.to) {
                self.register_coin(h, i, out)?;
            }
        }
        self.accepted.insert(h);
        Ok(Payment { spend: a, proof })
    }

    /// All spends that the coins come from, oldest first, without genesis.
    fn proof_for(&self, coins: &[CoinId]) -> Vec<Spend> {
        let start = self.g().start.hash();
        let mut result = vec![];
        let mut seen = BTreeSet::new();
        // Depth-first search with post-order: parents before children.
        let mut stack: Vec<(Hash32, bool)> = coins.iter().rev().map(|id| (self.coins[id].spend, false)).collect();
        while let Some((h, done)) = stack.pop() {
            if h == start {
                continue;
            }
            if done {
                result.push(self.book.spends[&h].clone());
                continue;
            }
            if !seen.insert(h) {
                continue;
            }
            stack.push((h, true));
            for e in self.book.spends[&h].inputs.iter().rev() {
                if let Some((q, _)) = self.book.source.get(&e.coin) {
                    stack.push((*q, false));
                }
            }
        }
        result
    }

    /// State of this vault (short IDs of the checked provenance). A payer shortens the
    /// history with it (`Payment::shorten`), a reconciliation partner sends only what is missing.
    pub fn state(&self) -> BTreeSet<ShortId> {
        self.book.state()
    }

    /// Accepts a payment exactly once. Offline only if the whole provenance is signed by
    /// attested one-shot keys; otherwise only with `online_checked`
    /// (the node checked it against the lists of redeemed coins), otherwise `Error::Offline`.
    /// Provenance already checked (`state`) need not come along.
    pub fn accept(&mut self, z: &Payment, online_checked: bool) -> Result<Amount, Error> {
        let h = z.spend.hash();
        if self.accepted.contains(&h) {
            return Err(Error::Replay("payment already accepted"));
        }
        let pool: Vec<&Spend> = z.proof.iter().chain(std::iter::once(&z.spend)).collect();
        let fresh = check_chain(self.g(), &self.book, &pool, &[h])?;
        let offline = match fresh.iter().find(|(x, _, _)| *x == h) {
            Some((_, _, o)) => *o,
            None => self.book.offline.get(&h).copied().unwrap_or(false),
        };
        let for_me: Vec<(usize, Output)> =
            z.spend.outputs.iter().cloned().enumerate().filter(|(_, a)| self.keys.contains_key(&a.to)).collect();
        if for_me.is_empty() {
            return Err(Error::Proof("payment is for another vault"));
        }
        // Before any change: two coins on the same key would otherwise abort midway.
        if for_me.iter().map(|(_, a)| a.to).collect::<BTreeSet<_>>().len() != for_me.len() {
            return Err(Error::Rule("key already assigned (every coin needs its own)"));
        }
        for (_, a) in &for_me {
            let k = &self.keys[&a.to];
            if k.assigned || k.used {
                return Err(Error::Rule("key already assigned (every coin needs its own)"));
            }
        }
        // Reconcile with the known redeemed coins ...
        for (ah, a, _) in &fresh {
            for e in &a.inputs {
                if let Some(old) = self.redeemed.get(&(e.coin, e.key))
                    && old != ah
                {
                    return Err(Error::DoubleSpend("coin already spent differently according to reconciliation"));
                }
            }
        }
        // ... and only the affected strand of a proven double spend is blocked.
        if !self.disputed.is_empty() {
            let mut chain: BTreeSet<Hash32> = fresh.iter().map(|(x, _, _)| *x).collect();
            for (_, a, _) in &fresh {
                for e in &a.inputs {
                    if let Some((q, _)) = self.book.source.get(&e.coin) {
                        chain.insert(*q);
                        chain.extend(self.book.ancestors(q));
                    }
                }
            }
            chain.insert(h);
            chain.extend(self.book.ancestors(&h));
            if chain.iter().any(|x| self.disputed.contains(x)) {
                return Err(Error::DoubleSpend("coin comes from a strand with a proven double spend"));
            }
        }
        if !offline && !online_checked {
            return Err(Error::Offline("not everything from attested one-shot keys, checkable only online"));
        }
        for (ah, a, o) in fresh {
            for e in &a.inputs {
                self.redeemed.insert((e.coin, e.key), ah);
            }
            self.learned.remove(&ah);
            self.book.add(ah, a, o);
        }
        let mut amount: Amount = 0;
        for (i, a) in for_me {
            self.register_coin(h, i, &a)?;
            amount = amount.checked_add(a.value()?).ok_or(Error::Overflow)?;
        }
        self.accepted.insert(h);
        Ok(amount)
    }

    /// Gossip on DISCOVER/OFFER/CONNECT and on every connection to the outside: all
    /// known spends (checked ones first, parents before children).
    pub fn reconcile_list(&self) -> Vec<Spend> {
        self.reconcile_for(&BTreeSet::new())
    }

    /// Delta for a partner: only what is missing from its state (short IDs).
    pub fn reconcile_for(&self, partner_state: &BTreeSet<ShortId>) -> Vec<Spend> {
        let start = self.g().start.hash();
        self.book
            .order
            .iter()
            .filter(|h| **h != start && !partner_state.contains(&short_id(h)))
            .map(|h| self.book.spends[h].clone())
            .chain(self.learned.iter().filter(|(h, _)| !partner_state.contains(&short_id(h))).map(|(_, a)| a.clone()))
            .collect()
    }

    /// Learns redeemed coins from foreign lists. Only entries with valid signatures
    /// count; if the provenance is complete, they go into the checked book (then the history of
    /// future payments gets shorter). Two valid spends of the same coin with the same
    /// key prove a broken chip (`proofs`), only their strand is marked.
    /// Returns: number of newly learned spends.
    pub fn reconcile_learn(&mut self, list: &[Spend]) -> Result<usize, Error> {
        let mut fresh = 0;
        let mut double = false;
        let network = self.g().network_id();
        for a in list {
            if a.network != network || !a.signatures_valid() {
                continue;
            }
            let ah = a.hash();
            if self.book.knows(&ah) || self.learned.contains_key(&ah) {
                continue;
            }
            // Known coin with a foreign key: provably wrong, never remember or
            // pass on. Unknown provenance only while there is room (stress test S6).
            let source_to = |m: &CoinId| self.book.source.get(m).map(|(q, i)| self.book.spends[q].outputs[*i].to);
            if a.inputs.iter().any(|e| source_to(&e.coin).is_some_and(|to| to != e.key)) {
                continue;
            }
            if a.inputs.iter().any(|e| source_to(&e.coin).is_none()) && self.learned.len() >= MAX_LEARNED {
                continue;
            }
            let mut conflict = false;
            for e in &a.inputs {
                match self.redeemed.get(&(e.coin, e.key)) {
                    Some(old) if *old != ah => {
                        let first = self.book.spends.get(old).or_else(|| self.learned.get(old)).cloned();
                        if let Some(first) = first {
                            self.proofs.push((first, a.clone()));
                        }
                        self.disputed.insert(*old);
                        self.disputed.insert(ah);
                        conflict = true;
                    }
                    _ => {}
                }
            }
            for e in &a.inputs {
                self.redeemed.entry((e.coin, e.key)).or_insert(ah);
            }
            fresh += 1;
            if conflict {
                double = true;
                self.learned.insert(ah, a.clone());
                continue;
            }
            match check_chain(self.g(), &self.book, &[a], &[ah]) {
                Ok(checked) => {
                    for (x, b, o) in checked {
                        self.book.add(x, b, o);
                    }
                }
                Err(_) => {
                    self.learned.insert(ah, a.clone());
                }
            }
        }
        if double { Err(Error::DoubleSpend("two spends of the same coin in the reconciliation")) } else { Ok(fresh) }
    }

    /// Own coins whose provenance contains a proven double spend (affected strand).
    /// All other coins stay valid.
    pub fn disputed_coins(&self) -> Vec<CoinId> {
        self.coins
            .iter()
            .filter(|(_, m)| self.disputed.contains(&m.spend) || self.book.ancestors(&m.spend).iter().any(|x| self.disputed.contains(x)))
            .map(|(id, _)| *id)
            .collect()
    }

    pub fn backup(&self) -> CoinState {
        CoinState { coins: self.coins.clone() }
    }

    /// Restores app data. The one-shot keys in the chip stay as they are.
    pub fn restore(&mut self, z: CoinState) {
        self.coins = z.coins;
    }

    /// Tests only: a "broken chip" that copies its keys together with the counter state.
    pub fn break_chip_for_test(&self) -> CoinVault {
        let device = match &self.device {
            DeviceKind::Chip(w) => DeviceKind::Chip(w.clone_for_test()),
            DeviceKind::SoftwareLimitOnly(w) => DeviceKind::SoftwareLimitOnly(w.clone_for_test()),
            DeviceKind::NoChip => DeviceKind::NoChip,
        };
        let mut t = Self::raw(device, self.genesis.clone());
        t.keys = self.keys.iter().map(|(k, v)| (*k, v.clone_for_test())).collect();
        t.coins = self.coins.clone();
        t.book = self.book.clone();
        t.learned = self.learned.clone();
        t.redeemed = self.redeemed.clone();
        t.disputed = self.disputed.clone();
        t.accepted = self.accepted.clone();
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mesh(supply: Amount) -> (KeySet, CoinGenesis, CoinVault) {
        let root = KeySet::new();
        let (g, a) = CoinGenesis::create("t", vec![root.id()], supply, DeviceKind::Chip(root.clone_for_test())).unwrap();
        (root, g, a)
    }

    fn chip(w: &KeySet, g: &CoinGenesis) -> CoinVault {
        CoinVault::new(g.clone(), DeviceKind::Chip(w.clone_for_test()))
    }

    fn transfer(from: &mut CoinVault, to: &mut CoinVault, amount: Amount) -> Result<Amount, Error> {
        let keys = to.receiving_keys(keys_needed(amount));
        let z = from.pay(amount, &keys, [0; 32])?;
        to.accept(&z, false)
    }

    #[test]
    fn genesis_fixed_supply_in_the_first_vault() {
        let (_, g, a) = mesh(1000);
        assert_eq!(g.total_supply().unwrap(), 1000);
        assert_eq!(a.balance(), 1000);
        // 1000 = 512+256+128+64+32+8
        assert_eq!(a.coin_values(), vec![8, 32, 64, 128, 256, 512]);
        let mut evil = g.clone();
        evil.start.outputs[0].tier += 1;
        assert!(evil.verify().is_err());
        assert!(CoinGenesis::create("t", vec![], 0, DeviceKind::NoChip).is_err());
    }

    #[test]
    fn pay_with_change_offline() {
        let (w, g, mut a) = mesh(1000);
        let mut b = chip(&w, &g);
        assert_eq!(transfer(&mut a, &mut b, 300).unwrap(), 300);
        assert_eq!(a.balance(), 700);
        assert_eq!(b.balance(), 300);
        assert_eq!(b.coin_values(), vec![4, 8, 32, 256]);
        // Pass on, also amounts that split a coin.
        let mut c = chip(&w, &g);
        assert_eq!(transfer(&mut b, &mut c, 7).unwrap(), 7);
        assert_eq!(b.balance() + c.balance() + a.balance(), 1000);
        assert!(b.coin_values().iter().chain(c.coin_values().iter()).all(|v| v.is_power_of_two()));
    }

    #[test]
    fn no_negative_no_zero_wrong_keys() {
        let (w, g, mut a) = mesh(10);
        let mut b = chip(&w, &g);
        let k = b.receiving_keys(2);
        assert!(a.pay(11, &k, [0; 32]).is_err());
        assert!(a.pay(0, &[], [0; 32]).is_err());
        assert!(a.pay(3, &k[..1], [0; 32]).is_err()); // 3 needs two coins
        assert!(a.pay(3, &[k[0], k[0]], [0; 32]).is_err());
        let own = a.receiving_keys(1);
        assert!(a.pay(1, &own, [0; 32]).is_err());
        assert_eq!(a.balance(), 10);
        assert_eq!(transfer(&mut a, &mut b, 10).unwrap(), 10);
        assert_eq!(a.balance(), 0);
        assert!(transfer(&mut a, &mut b, 1).is_err());
    }

    #[test]
    fn chip_refuses_second_signature_even_after_restore() {
        let (w, g, mut a) = mesh(64);
        let mut b = chip(&w, &g);
        let old = a.backup();
        transfer(&mut a, &mut b, 64).unwrap();
        a.restore(old);
        assert_eq!(a.balance(), 64); // the app believes it again ...
        let mut c = chip(&w, &g);
        let k = c.receiving_keys(1);
        // ... but the chip does not sign a second time with the coin key.
        assert!(matches!(a.pay(64, &k, [0; 32]), Err(Error::DoubleSpend(_))));
    }

    #[test]
    fn broken_chip_is_detected_in_reconciliation_only_the_strand() {
        let (w, g, mut a) = mesh(65); // coins 64 and 1
        let mut copy = a.break_chip_for_test();
        let mut b = chip(&w, &g);
        let mut c = chip(&w, &g);
        let zb = a.pay(64, &b.receiving_keys(1), [0; 32]).unwrap();
        let zc = copy.pay(64, &c.receiving_keys(1), [0; 32]).unwrap();
        // Offline, without contact: both accept (the damage of a chip flaw).
        assert_eq!(b.accept(&zb, false).unwrap(), 64);
        assert_eq!(c.accept(&zc, false).unwrap(), 64);
        // The coin of 1 is clean and goes to C as well.
        assert_eq!(transfer(&mut a, &mut c, 1).unwrap(), 1);
        // At the next meeting (gossip) the double spend is proven ...
        assert!(matches!(c.reconcile_learn(&b.reconcile_list()), Err(Error::DoubleSpend(_))));
        assert_eq!(c.proofs.len(), 1);
        // ... and only the affected strand is marked: the 64, not the 1.
        assert_eq!(c.disputed_coins().len(), 1);
        assert_eq!(c.balance(), 65);
        let mut d = chip(&w, &g);
        d.reconcile_learn(&c.reconcile_list()).ok();
        assert_eq!(transfer(&mut c, &mut d, 1).unwrap(), 1);
        // Whoever knows the proof does not accept follow-up payments of the disputed coin.
        let onward = c.pay(64, &d.receiving_keys(1), [0; 32]).unwrap();
        assert!(matches!(d.accept(&onward, false), Err(Error::DoubleSpend(_))));
        assert_eq!(d.balance(), 1);
        // B also learns it via D and marks its 64.
        assert!(b.reconcile_learn(&d.reconcile_list()).is_err());
        assert_eq!(b.disputed_coins().len(), 1);
    }

    #[test]
    fn provenance_checkable_offline_up_to_the_genesis() {
        let (w, g, mut a) = mesh(1 << 20);
        let mut chain: Vec<CoinVault> = (0..30).map(|_| chip(&w, &g)).collect();
        transfer(&mut a, &mut chain[0], 1000).unwrap();
        for i in 0..29 {
            let (x, y) = chain.split_at_mut(i + 1);
            transfer(&mut x[i], &mut y[0], 1000 - i as u128).unwrap();
        }
        // The last recipient has checked the whole chain offline, without a network.
        let mut target = chip(&w, &g);
        let k = target.receiving_keys(1);
        let z = chain[29].pay(512, &k, [0; 32]).unwrap();
        assert!(verify_payment(&g, &z).unwrap());
        assert_eq!(z.proof.len(), 30);
        println!("Proof after 30 handovers: {} bytes", z.size_bytes());
        assert_eq!(target.accept(&z, false).unwrap(), 512);
    }

    /// Regression N3: a spend whose hash shares the first 8 bytes with a spend the partner already
    /// knows (about 2^32 hash attempts for a double spender) must still be forwarded by reconciliation
    /// and must stay in a shortened history. Short IDs are 16 bytes since then.
    #[test]
    fn n3_short_id_prefix_collision_still_reconciled() {
        assert_eq!(SHORT_ID_LEN, 16);
        let (w, g, mut a) = mesh(100);
        let mut b = chip(&w, &g);
        let z = a.pay(10, &b.receiving_keys(keys_needed(10)), [0; 32]).unwrap();
        b.accept(&z, false).unwrap();
        let h = z.spend.hash();
        // A different spend hash with the same first 8 bytes (what the attacker would grind for).
        let mut twin = h;
        for x in twin[8..].iter_mut() {
            *x ^= 0xff;
        }
        assert_ne!(twin, h);
        assert_eq!(twin[..8], h[..8]);
        let partner: BTreeSet<ShortId> = [short_id(&twin)].into_iter().collect();
        assert!(!partner.contains(&short_id(&h)));
        // Reconciliation still forwards the real spend ...
        assert!(a.reconcile_for(&partner).iter().any(|s| s.hash() == h));
        // ... and a payment built on it keeps it in its proof.
        let mut c = chip(&w, &g);
        let mut onward = b.pay(10, &c.receiving_keys(keys_needed(10)), [0; 32]).unwrap();
        let before = onward.proof.len();
        onward.shorten(&partner);
        assert_eq!(onward.proof.len(), before);
        assert!(onward.proof.iter().any(|s| s.hash() == h));
        assert_eq!(c.accept(&onward, false).unwrap(), 10);
    }

    /// Regression F4 for coins: stripping the one-shot credential of an input (to force
    /// "online check only") breaks the signatures since spend format v2.
    #[test]
    fn f4_coin_credential_strip_breaks_signature() {
        let (w, g, mut a) = mesh(100);
        let mut b = chip(&w, &g);
        let k = b.receiving_keys(keys_needed(10));
        let z = a.pay(10, &k, [0; 32]).unwrap();
        assert!(verify_payment(&g, &z).unwrap());
        let mut stripped = z.clone();
        stripped.spend.inputs[0].credential = None;
        assert_ne!(stripped.spend.hash(), z.spend.hash());
        assert!(!stripped.spend.signatures_valid());
        assert!(matches!(b.accept(&stripped, true), Err(Error::Proof(_))));
        assert_eq!(b.accept(&z, false).unwrap(), 10);
    }

    #[test]
    fn without_chip_or_software_limit_only_online() {
        let (w, g, mut a) = mesh(100);
        let mut yellow = CoinVault::new(g.clone(), DeviceKind::SoftwareLimitOnly(w.clone_for_test()));
        let mut red = CoinVault::new(g.clone(), DeviceKind::NoChip);
        // From the chip to yellow: the signature comes from the chip, counts offline.
        assert_eq!(transfer(&mut a, &mut yellow, 40).unwrap(), 40);
        // From yellow onward: not offline, yes after the online check.
        let k = red.receiving_keys(keys_needed(15));
        let z = yellow.pay(15, &k, [0; 32]).unwrap();
        assert!(matches!(red.accept(&z, false), Err(Error::Offline(_))));
        assert_eq!(red.balance(), 0);
        assert_eq!(red.accept(&z, true).unwrap(), 15);
        assert!(matches!(red.accept(&z, true), Err(Error::Replay(_))));
        // What went through a device without a chip stays invalid offline, even for a chip recipient.
        let mut b = chip(&w, &g);
        let k = b.receiving_keys(keys_needed(15));
        let z = red.pay(15, &k, [0; 32]).unwrap();
        assert!(matches!(b.accept(&z, false), Err(Error::Offline(_))));
        // Credential of a foreign root does not count.
        let foreign = KeySet::new();
        let mut wrong = CoinVault::new(g.clone(), DeviceKind::Chip(foreign));
        assert_eq!(transfer(&mut a, &mut wrong, 5).unwrap(), 5);
        let k = b.receiving_keys(keys_needed(5));
        let z = wrong.pay(5, &k, [0; 32]).unwrap();
        assert!(matches!(b.accept(&z, false), Err(Error::Offline(_))));
    }

    #[test]
    fn without_chip_double_spend_detectable_only_online() {
        let (w, g, mut a) = mesh(8);
        let mut red = CoinVault::new(g.clone(), DeviceKind::NoChip);
        transfer(&mut a, &mut red, 8).unwrap();
        // Without a chip there is no limit: the app can sign twice.
        let mut red2 = red.break_chip_for_test();
        let mut b = chip(&w, &g);
        let mut c = chip(&w, &g);
        let zb = red.pay(8, &b.receiving_keys(1), [0; 32]).unwrap();
        let zc = red2.pay(8, &c.receiving_keys(1), [0; 32]).unwrap();
        // Offline nobody accepts; online (the list knows the first) the second is noticed.
        assert!(matches!(b.accept(&zb, false), Err(Error::Offline(_))));
        assert_eq!(b.accept(&zb, true).unwrap(), 8);
        c.reconcile_learn(&b.reconcile_list()).unwrap();
        assert!(matches!(c.accept(&zc, true), Err(Error::DoubleSpend(_))));
    }

    #[test]
    fn forgeries_are_detected() {
        let (w, g, mut a) = mesh(16);
        let mut b = chip(&w, &g);
        let k = b.receiving_keys(1);
        let z = a.pay(8, &k, [0; 32]).unwrap();
        // More value in an output: the signature no longer matches.
        let mut more = z.clone();
        more.spend.outputs[0].tier = 4;
        assert!(b.accept(&more, false).is_err());
        // Leaving out provenance works only for genesis coins; here: foreign coin without provenance.
        let mut c = chip(&w, &g);
        assert_eq!(b.accept(&z, false).unwrap(), 8);
        let kc = c.receiving_keys(1);
        let mut onward = b.pay(8, &kc, [0; 32]).unwrap();
        onward.proof.clear();
        assert!(matches!(c.accept(&onward, false), Err(Error::Proof(_))));
        // Money from nothing: spend without input.
        let empty = Payment { spend: Spend { network: g.network_id(), inputs: vec![], outputs: vec![Output { to: kc[0], tier: 5 }], reference: [0; 32] }, proof: vec![] };
        assert!(c.accept(&empty, false).is_err());
        // A manipulated vault signs more output than input: sum rule.
        let mut evil = chip(&w, &g);
        transfer(&mut a, &mut evil, 8).unwrap();
        let (mid, m) = evil.coins.iter().next().map(|(i, m)| (*i, m.clone())).unwrap();
        let kc2 = c.receiving_keys(1);
        let mut out = Spend {
            network: g.network_id(),
            inputs: vec![Input { coin: mid, key: m.to, credential: evil.keys[&m.to].credential.clone(), sig: Signature(vec![]) }],
            outputs: vec![Output { to: kc2[0], tier: 6 }],
            reference: [0; 32],
        };
        out.inputs[0].sig = evil.keys.get_mut(&m.to).unwrap().sign(&out.signed_bytes()).unwrap();
        let proof = evil.proof_for(&[mid]);
        assert!(matches!(c.accept(&Payment { spend: out, proof }, false), Err(Error::Rule(_))));
        // Coins from another network.
        let (_, _, mut foreign) = mesh(16);
        let z2 = foreign.pay(8, &c.receiving_keys(1), [0; 32]).unwrap();
        assert!(matches!(c.accept(&z2, false), Err(Error::Proof(_))));
    }

    #[test]
    fn not_for_me_and_replay() {
        let (w, g, mut a) = mesh(16);
        let mut b = chip(&w, &g);
        let mut c = chip(&w, &g);
        let k = b.receiving_keys(1);
        let z = a.pay(4, &k, [0; 32]).unwrap();
        assert!(matches!(c.accept(&z, false), Err(Error::Proof(_))));
        assert_eq!(b.accept(&z, false).unwrap(), 4);
        assert!(matches!(b.accept(&z, false), Err(Error::Replay(_))));
        assert_eq!(b.balance(), 4);
    }

    #[test]
    fn consolidate_changes_to_few_coins() {
        let (w, g, mut a) = mesh(255);
        let mut b = chip(&w, &g);
        for _ in 0..10 {
            transfer(&mut a, &mut b, 1).unwrap();
        }
        assert_eq!(b.coin_values().len(), 10);
        let z = b.consolidate().unwrap().unwrap();
        assert_eq!(b.balance(), 10);
        assert_eq!(b.coin_values(), vec![2, 8]);
        assert_eq!(z.spend.inputs.len(), 10);
        assert!(b.consolidate().unwrap().is_none());
        // The consolidated coins can be passed on.
        let mut c = chip(&w, &g);
        assert_eq!(transfer(&mut b, &mut c, 9).unwrap(), 9);
    }

    /// Stress test S7: a payer sends two coins to the same key of the recipient.
    /// Acceptance aborts midway (second key assigned), but had already entered the first coin
    /// and the provenance: error reported, yet half credited.
    #[test]
    fn s7_abort_midway_through_acceptance_stays_whole() {
        let (w, g, mut a) = mesh(8);
        let mut b = chip(&w, &g);
        let k = b.receiving_keys(1)[0];
        let (mid, m) = a.coins.iter().next().map(|(i, m)| (*i, m.clone())).unwrap();
        let mut out = Spend {
            network: g.network_id(),
            inputs: vec![Input { coin: mid, key: m.to, credential: a.keys[&m.to].credential.clone(), sig: Signature(vec![]) }],
            outputs: vec![Output { to: k, tier: 2 }, Output { to: k, tier: 2 }],
            reference: [0; 32],
        };
        out.inputs[0].sig = a.keys.get_mut(&m.to).unwrap().sign(&out.signed_bytes()).unwrap();
        let z = Payment { spend: out, proof: a.proof_for(&[mid]) };
        assert!(b.accept(&z, false).is_err());
        assert_eq!(b.balance(), 0, "error reported, but half credited");
        assert!(b.reconcile_list().is_empty(), "rejected payment appears in the reconciliation");
    }

    #[test]
    fn large_amounts_without_limit() {
        let (w, g, mut a) = mesh(u128::MAX);
        let mut b = chip(&w, &g);
        assert_eq!(a.coin_values().len(), 128);
        let amount = u128::MAX / 3;
        assert_eq!(transfer(&mut a, &mut b, amount).unwrap(), amount);
        assert_eq!(a.balance() as u128 + b.balance(), u128::MAX);
    }
}
