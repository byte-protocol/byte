//! BYTE module "account" (outside the core). Owner decision 10.12.2026, 06:12 and 06:19.
//!
//! - **Wallet** = coin vault in the chip (`byte_core::coins`). Counts offline. If the chip
//!   is gone, it is gone, like cash: no loss report, no reissue, no refund.
//!   The reachable supply shrinks as a result, it never grows.
//! - **Account** = an ordinary wallet without a chip whose keys are derived from 12 words (BIP39).
//!   The existing core rule applies to it: without a chip only after checking
//!   against the reconciliation lists. "Online" means connected to the BYTE mesh (also a village mesh
//!   without internet), no server.
//! - **Back and forth** = ordinary sending to one's own other address (`topup`, `deposit`).
//! - **Recovery** (decision 06:23) = derive the keys from the 12 words again and
//!   open the encrypted backup of the wallet state that lies on own devices (PC, second
//!   phone) or with trusted persons. The mesh stores nothing extra for accounts.
//!   The reconciliation lists that nodes keep anyway show only what has been
//!   spent or received since the backup. Nothing new is created.
//! - **Maturity** (app logic): coins from an account are accepted offline by a device only once it has itself
//!   seen their account spend during a reconciliation with the outside and found no
//!   contradiction `MATURITY_S` later. It then calls the core's `accept(z, true)`: the
//!   online check has already happened.
//!
//! The core stays unchanged; this module uses only its public interface.
//! See docs/RECOVERY.md.

use std::collections::{BTreeMap, BTreeSet};

use bip39::Mnemonic;
use byte_core::balance::{AccountId, Amount};
use byte_core::coins::{
    coin_id_of, decompose, keys_needed, verify_payment, CoinGenesis, CoinId, CoinVault, Input, Output, Payment, Spend,
};
use byte_core::crypto::{aead_open, aead_seal, hkdf, Hash32, NodeId, Signature};
use byte_core::Error;
use ed25519_dalek::{Signer, SigningKey};
use rand::rngs::OsRng;
use rand::seq::index::sample;
use rand::RngCore;

/// Period after which a device regards an account spend (without chip) as final.
pub const MATURITY_S: u64 = 3600;

/// This many unused keys in a row end the search when rediscovering.
pub const GAP: u64 = 20;
/// At most this many learned foreign spends with unknown provenance (against gossip flooding).
pub const MAX_WITHOUT_PROVENANCE: usize = 1024;

const QR_PREFIX: &str = "byte-account:1:";
const BACKUP_PREFIX: &[u8] = b"BYTEAB1";
const BACKUP_AAD: &[u8] = b"BYTE-account-backup-v1";

/// The recovery phrase: 12 words from the BIP39 list (128 bits of randomness, 4 bits checksum).
/// Restores only the account, never the coins in the chip.
pub struct Phrase(Mnemonic);

impl Phrase {
    pub fn new() -> Phrase {
        let mut random = [0u8; 16];
        OsRng.fill_bytes(&mut random);
        Phrase(Mnemonic::from_entropy(&random).expect("16 bytes make 12 words"))
    }

    /// Reads 12 words (case and spaces do not matter). A wrong word or a wrong
    /// order is usually caught by the checksum.
    pub fn from_text(text: &str) -> Result<Phrase, Error> {
        let clean = text.split_whitespace().map(str::to_lowercase).collect::<Vec<_>>().join(" ");
        let m = Mnemonic::parse_normalized(&clean).map_err(|_| Error::Format("words invalid or checksum wrong"))?;
        if m.word_count() != 12 {
            return Err(Error::Format("exactly 12 words are needed"));
        }
        Ok(Phrase(m))
    }

    pub fn words(&self) -> Vec<&'static str> {
        self.0.words().collect()
    }

    /// Content for the QR code of the paper backup.
    pub fn qr_text(&self) -> String {
        format!("{QR_PREFIX}{}", self.words().join(" "))
    }

    pub fn from_qr(text: &str) -> Result<Phrase, Error> {
        Self::from_text(text.strip_prefix(QR_PREFIX).ok_or(Error::Format("not a BYTE account QR"))?)
    }

    /// Three random positions (0-based, ascending) for the check prompt after display.
    pub fn check_prompt() -> Vec<usize> {
        let mut v = sample(&mut OsRng, 12, 3).into_vec();
        v.sort();
        v
    }

    /// Are the answers (position, word) of the check prompt correct?
    pub fn check(&self, answers: &[(usize, &str)]) -> bool {
        let w = self.words();
        // Three different positions, otherwise a single word suffices (stress test k5).
        answers.iter().map(|(i, _)| *i).collect::<BTreeSet<_>>().len() >= 3
            && answers.iter().all(|(i, a)| w.get(*i).is_some_and(|x| x.eq_ignore_ascii_case(a.trim())))
    }

    /// Seed of the account: BIP39 seed without password, then HKDF to 32 bytes.
    fn seed(&self) -> [u8; 32] {
        hkdf(&self.0.to_seed_normalized(""), b"BYTE-account-seed", b"v1")
    }
}

fn key_from(seed: &[u8; 32], index: u64) -> SigningKey {
    SigningKey::from_bytes(&hkdf(seed, b"BYTE-account-key", &index.to_le_bytes()))
}

/// Does the spend have an input without a valid chip credential? (Then it does not count offline by itself.)
fn without_chip(g: &CoinGenesis, a: &Spend) -> bool {
    a.inputs.iter().any(|e| !matches!(&e.credential, Some(w) if w.key == e.key && w.valid_offline(g)))
}

/// The recoverable account: a wallet without a chip with keys from the phrase.
pub struct Account {
    g: CoinGenesis,
    seed: [u8; 32],
    /// Derived public keys -> index.
    own: BTreeMap<AccountId, u64>,
    /// Next fresh index.
    next: u64,
    /// Known spends (from lists, received, own), in the order of learning.
    known: BTreeMap<Hash32, Spend>,
    order: Vec<Hash32>,
    source: BTreeMap<CoinId, (Hash32, usize)>,
    /// (coin, key) -> spend, as in the core: a foreign-signed "spend" of a
    /// coin does not count, only the one with the coin's key.
    spent: BTreeMap<(CoinId, AccountId), Hash32>,
    /// Spends of a known double spend (both versions).
    disputed: BTreeSet<Hash32>,
    /// How many foreign spends with unknown provenance have been learned.
    without_provenance: usize,
}

impl Account {
    pub fn new(g: CoinGenesis, phrase: &Phrase) -> Account {
        let mut k = Account {
            seed: phrase.seed(),
            own: BTreeMap::new(),
            next: 0,
            known: BTreeMap::new(),
            order: vec![],
            source: BTreeMap::new(),
            spent: BTreeMap::new(),
            disputed: BTreeSet::new(),
            without_provenance: 0,
            g,
        };
        let start = k.g.start.clone();
        k.record(start);
        k.derive_up_to(GAP);
        k
    }

    /// On a new device: from the phrase and the encrypted backup from an own
    /// device or a trusted person. Plus the reconciliation lists that nodes keep anyway
    /// (nothing stored extra): they show what has been spent or received since the
    /// backup. A foreign or modified backup is an error.
    pub fn restore(g: CoinGenesis, phrase: &Phrase, backups: &[Vec<u8>], lists: &[Vec<Spend>]) -> Result<Account, Error> {
        let mut k = Account::new(g, phrase);
        let mut error = None;
        let mut opened = 0;
        for s in backups {
            match backup_open(&k.seed, s) {
                Ok((next, list)) => {
                    opened += 1;
                    k.reconcile_learn(&list);
                    k.next = k.next.max(next);
                }
                // Skip a damaged copy as long as another one can be opened.
                Err(e) => error = Some(e),
            }
        }
        if opened == 0
            && let Some(e) = error
        {
            return Err(e);
        }
        for l in lists {
            k.reconcile_learn(l);
        }
        // Keys that were handed out after the last backup (e.g. for an open
        // invoice) are not issued a second time.
        k.next += GAP;
        k.derive_up_to(k.next + GAP);
        Ok(k)
    }

    fn derive_up_to(&mut self, n: u64) {
        for i in self.own.len() as u64..n {
            let id = NodeId(key_from(&self.seed, i).verifying_key().to_bytes());
            self.own.insert(id, i);
        }
    }

    fn record(&mut self, a: Spend) {
        let h = a.hash();
        for e in &a.inputs {
            match self.spent.get(&(e.coin, e.key)) {
                Some(old) if *old != h => {
                    self.disputed.insert(*old);
                    self.disputed.insert(h);
                }
                Some(_) => {}
                None => {
                    self.spent.insert((e.coin, e.key), h);
                }
            }
        }
        for i in 0..a.outputs.len() {
            self.source.insert(coin_id_of(&h, i), (h, i));
        }
        self.known.insert(h, a);
        self.order.push(h);
    }

    /// Learns spends from a reconciliation list (gossip). Only validly signed ones from this
    /// network count. Extends the search window as long as spends to own keys show up.
    /// Returns: number of newly learned spends.
    pub fn reconcile_learn(&mut self, list: &[Spend]) -> usize {
        let network = self.g.network_id();
        let mut fresh = 0;
        for a in list {
            let h = a.hash();
            if a.network != network || a.inputs.is_empty() || self.known.contains_key(&h) || !a.signatures_valid() {
                continue;
            }
            // A known coin with a foreign key is provably wrong; foreign spends without
            // known provenance only in limited numbers (stress test k6). Payments to me always.
            let source_to = |m: &CoinId| self.source.get(m).map(|(q, i)| self.known[q].outputs[*i].to);
            if a.inputs.iter().any(|e| source_to(&e.coin).is_some_and(|to| to != e.key)) {
                continue;
            }
            let for_me = a.outputs.iter().any(|x| self.own.contains_key(&x.to));
            if !for_me && a.inputs.iter().any(|e| source_to(&e.coin).is_none()) {
                if self.without_provenance >= MAX_WITHOUT_PROVENANCE {
                    continue;
                }
                self.without_provenance += 1;
            }
            self.record(a.clone());
            fresh += 1;
        }
        // Highest used index + GAP: that many keys are derived.
        loop {
            let highest = self
                .known
                .values()
                .flat_map(|a| a.outputs.iter())
                .filter_map(|x| self.own.get(&x.to).copied())
                .max();
            let Some(i) = highest else { break };
            self.next = self.next.max(i + 1);
            if self.own.len() as u64 >= i + 1 + GAP {
                break;
            }
            self.derive_up_to(i + 1 + GAP);
        }
        fresh
    }

    /// All known spends without the genesis, for the reconciliation (parents before children).
    pub fn reconcile_list(&self) -> Vec<Spend> {
        let start = self.g.start.hash();
        self.order.iter().filter(|h| **h != start).map(|h| self.known[h].clone()).collect()
    }

    /// Provenance up to the genesis (without it), parents before children. `None` if something is missing.
    fn provenance(&self, coins: &[CoinId]) -> Option<Vec<Spend>> {
        let start = self.g.start.hash();
        let mut result = vec![];
        let mut seen = BTreeSet::new();
        let mut stack: Vec<(Hash32, bool)> = vec![];
        for m in coins.iter().rev() {
            stack.push((self.source.get(m)?.0, false));
        }
        while let Some((h, done)) = stack.pop() {
            if h == start {
                continue;
            }
            if done {
                result.push(self.known[&h].clone());
                continue;
            }
            if !seen.insert(h) {
                continue;
            }
            stack.push((h, true));
            for e in self.known[&h].inputs.iter().rev() {
                stack.push((self.source.get(&e.coin)?.0, false));
            }
        }
        Some(result)
    }

    /// Own, not yet spent coins with complete, valid provenance and without a
    /// known double spend in it: (coin, key index, tier).
    fn coins(&self) -> Vec<(CoinId, u64, u8)> {
        let mut v = vec![];
        for (m, (h, i)) in &self.source {
            let out = &self.known[h].outputs[*i];
            let Some(index) = self.own.get(&out.to) else { continue };
            if self.spent.contains_key(&(*m, out.to)) {
                continue;
            }
            let Some(provenance) = self.provenance(&[*m]) else { continue };
            if provenance.iter().any(|a| self.disputed.contains(&a.hash())) {
                continue;
            }
            let mut proof = provenance;
            let Some(spend) = proof.pop() else { continue };
            if verify_payment(&self.g, &Payment { spend, proof }).is_err() {
                continue;
            }
            v.push((*m, *index, out.tier));
        }
        v
    }

    pub fn balance(&self) -> Amount {
        self.coins().iter().map(|(_, _, s)| 1u128 << s).sum()
    }

    pub fn coin_values(&self) -> Vec<Amount> {
        let mut v: Vec<Amount> = self.coins().iter().map(|(_, _, s)| 1u128 << s).collect();
        v.sort();
        v
    }

    /// Fresh own keys for receiving (`keys_needed(amount)` of them).
    pub fn receiving_keys(&mut self, n: usize) -> Vec<AccountId> {
        let from = self.next;
        self.next += n as u64;
        self.derive_up_to(self.next + GAP);
        (from..self.next).map(|i| NodeId(key_from(&self.seed, i).verifying_key().to_bytes())).collect()
    }

    /// Accepts a payment. Only connected to the mesh (`online`): provenance up to
    /// the genesis and the known lists of redeemed coins are checked (core rule without a chip).
    pub fn accept(&mut self, z: &Payment, online: bool) -> Result<Amount, Error> {
        if !online {
            return Err(Error::Offline("the account works only with the mesh"));
        }
        let h = z.spend.hash();
        if self.known.contains_key(&h) {
            return Err(Error::Replay("payment already known"));
        }
        verify_payment(&self.g, z)?;
        for a in z.proof.iter().chain(std::iter::once(&z.spend)) {
            let ah = a.hash();
            if self.disputed.contains(&ah) {
                return Err(Error::DoubleSpend("coin comes from a strand with a known double spend"));
            }
            for e in &a.inputs {
                if matches!(self.spent.get(&(e.coin, e.key)), Some(old) if *old != ah) {
                    return Err(Error::DoubleSpend("coin already spent differently according to reconciliation"));
                }
            }
        }
        let amount = z.spend.outputs.iter().filter(|a| self.own.contains_key(&a.to)).try_fold(0u128, |s, a| {
            s.checked_add(a.value()?).ok_or(Error::Overflow)
        })?;
        if amount == 0 {
            return Err(Error::Proof("payment is for another wallet"));
        }
        let mut all = z.proof.clone();
        all.push(z.spend.clone());
        self.reconcile_learn(&all);
        Ok(amount)
    }

    /// Pays `amount` to the recipient's fresh keys `to`. Only connected to the mesh.
    /// Change goes to new own keys.
    pub fn pay(&mut self, amount: Amount, to: &[AccountId], reference: Hash32, online: bool) -> Result<Payment, Error> {
        if !online {
            return Err(Error::Offline("the account works only with the mesh"));
        }
        if amount == 0 {
            return Err(Error::Rule("amount 0 needs no payment"));
        }
        let tiers = decompose(amount);
        if to.len() != tiers.len() || to.iter().collect::<BTreeSet<_>>().len() != to.len() {
            return Err(Error::Rule("wrong number of recipient keys"));
        }
        if to.iter().any(|k| self.own.contains_key(k)) {
            return Err(Error::Rule("payment to oneself"));
        }
        // Like the coin vault: smallest single coin that suffices, otherwise the largest first.
        let mut list = self.coins();
        if list.iter().map(|(_, _, s)| 1u128 << s).sum::<Amount>() < amount {
            return Err(Error::Rule("balance too low (there is no negative balance)"));
        }
        list.sort_by_key(|(_, _, s)| *s);
        let chosen: Vec<(CoinId, u64, u8)> = match list.iter().find(|(_, _, s)| (1u128 << s) >= amount) {
            Some(m) => vec![*m],
            None => {
                let mut g = vec![];
                let mut sum = 0u128;
                for m in list.iter().rev() {
                    g.push(*m);
                    sum += 1u128 << m.2;
                    if sum >= amount {
                        break;
                    }
                }
                g
            }
        };
        let sum: Amount = chosen.iter().map(|(_, _, s)| 1u128 << s).sum();
        let mut outputs: Vec<Output> = tiers.into_iter().zip(to).map(|(tier, to)| Output { to: *to, tier }).collect();
        let rest = decompose(sum - amount);
        let change = self.receiving_keys(rest.len());
        outputs.extend(rest.into_iter().zip(change).map(|(tier, to)| Output { to, tier }));
        let mut a = Spend {
            network: self.g.network_id(),
            inputs: chosen
                .iter()
                .map(|(m, i, _)| Input {
                    coin: *m,
                    key: NodeId(key_from(&self.seed, *i).verifying_key().to_bytes()),
                    credential: None,
                    sig: Signature(vec![]),
                })
                .collect(),
            outputs,
            reference,
        };
        let bytes = a.signed_bytes();
        for (e, (_, i, _)) in a.inputs.iter_mut().zip(&chosen) {
            e.sig = Signature(key_from(&self.seed, *i).sign(&bytes).to_bytes().to_vec());
        }
        let ids: Vec<CoinId> = chosen.iter().map(|(m, _, _)| *m).collect();
        let proof = self.provenance(&ids).ok_or(Error::Proof("provenance of a coin missing"))?;
        self.record(a.clone());
        Ok(Payment { spend: a, proof })
    }

    /// Encrypted backup of the wallet state: provenance of all account coins and key counter,
    /// no keys. Renew after every booking to the own devices (or trusted persons):
    /// without the 12 words it is unreadable.
    pub fn backup(&self) -> Vec<u8> {
        let ids: Vec<CoinId> = self.coins().iter().map(|(m, _, _)| *m).collect();
        let mut provenance = self.provenance(&ids).unwrap_or_default();
        // Plus every own spend (input at an own key): otherwise a recovery, even together with an
        // older backup, would see an already spent coin as present.
        let included: BTreeSet<Hash32> = provenance.iter().map(Spend::hash).collect();
        provenance.extend(
            self.order
                .iter()
                .filter(|h| !included.contains(*h) && self.known[*h].inputs.iter().any(|e| self.own.contains_key(&e.key)))
                .map(|h| self.known[h].clone()),
        );
        let plaintext = serde_json::to_vec(&(self.next, provenance)).expect("spends are serializable");
        let mut nonce = [0u8; 12];
        OsRng.fill_bytes(&mut nonce);
        let ciphertext = aead_seal(&backup_key(&self.seed), nonce, &plaintext, BACKUP_AAD);
        [BACKUP_PREFIX, &nonce, &ciphertext].concat()
    }
}

fn backup_key(seed: &[u8; 32]) -> [u8; 32] {
    hkdf(seed, b"BYTE-account-backup", b"v1")
}

fn backup_open(seed: &[u8; 32], data: &[u8]) -> Result<(u64, Vec<Spend>), Error> {
    let rest = data.strip_prefix(BACKUP_PREFIX).ok_or(Error::Format("not an account backup"))?;
    if rest.len() < 12 {
        return Err(Error::Format("backup too short"));
    }
    let (nonce, ciphertext) = rest.split_at(12);
    let plaintext = aead_open(&backup_key(seed), nonce.try_into().expect("12 bytes"), ciphertext, BACKUP_AAD)?;
    serde_json::from_slice(&plaintext).map_err(|_| Error::Format("backup unreadable"))
}

/// Account -> wallet: ordinary sending to fresh one-shot keys of the own chip.
pub fn topup(account: &mut Account, wallet: &mut CoinVault, amount: Amount, online: bool) -> Result<Amount, Error> {
    if !online {
        return Err(Error::Offline("the account works only with the mesh"));
    }
    let to = wallet.receiving_keys(keys_needed(amount));
    let z = account.pay(amount, &to, [0; 32], online)?;
    wallet.accept(&z, true)
}

/// Wallet -> account: ordinary sending to fresh keys of the own account.
pub fn deposit(wallet: &mut CoinVault, account: &mut Account, amount: Amount, online: bool) -> Result<Amount, Error> {
    if !online {
        return Err(Error::Offline("the account works only with the mesh"));
    }
    let to = account.receiving_keys(keys_needed(amount));
    let z = wallet.pay(amount, &to, [0; 32])?;
    account.accept(&z, online)
}

/// Everything from the old to the new account (new phrase), e.g. after theft or if someone
/// might have seen the old words. Wins only if it becomes known before a foreign spend of the same
/// coins.
pub fn move_to(old: &mut Account, new: &mut Account, online: bool) -> Result<Amount, Error> {
    let amount = old.balance();
    if amount == 0 {
        return Ok(0);
    }
    let to = new.receiving_keys(keys_needed(amount));
    let z = old.pay(amount, &to, [0; 32], online)?;
    new.accept(&z, online)
}

/// Maturity per device (app logic): spends without a chip (account bookings) become
/// final for this device when it has seen them during a reconciliation with the outside and at another,
/// at least `MATURITY_S` later, no contradiction is known. A reconciliation only in the own
/// village mesh does not count for the period: a second spend in a separated part of the mesh would be
/// invisible there. Contradictions count from every reconciliation.
pub struct Maturity {
    g: CoinGenesis,
    without_chip: BTreeSet<Hash32>,
    seen: BTreeMap<Hash32, u64>,
    mature: BTreeSet<Hash32>,
    spent: BTreeMap<(CoinId, AccountId), Hash32>,
    disputed: BTreeSet<Hash32>,
}

impl Maturity {
    pub fn new(g: CoinGenesis) -> Maturity {
        Maturity { g, without_chip: BTreeSet::new(), seen: BTreeMap::new(), mature: BTreeSet::new(), spent: BTreeMap::new(), disputed: BTreeSet::new() }
    }

    /// Call at every reconciliation (with the received list). Returns: newly final spends.
    pub fn reconcile(&mut self, list: &[Spend], now_s: u64, outside: bool) -> usize {
        let network = self.g.network_id();
        let mut in_list = vec![];
        for a in list {
            if a.network != network || a.inputs.is_empty() || !a.signatures_valid() {
                continue;
            }
            let h = a.hash();
            in_list.push(h);
            for e in &a.inputs {
                match self.spent.get(&(e.coin, e.key)) {
                    Some(old) if *old != h => {
                        self.disputed.insert(*old);
                        self.disputed.insert(h);
                    }
                    Some(_) => {}
                    None => {
                        self.spent.insert((e.coin, e.key), h);
                    }
                }
            }
            if without_chip(&self.g, a) {
                self.without_chip.insert(h);
            }
        }
        if !outside {
            return 0;
        }
        // The period starts only for spends that themselves appear in a list from outside.
        for h in in_list {
            if self.without_chip.contains(&h) {
                self.seen.entry(h).or_insert(now_s);
            }
        }
        let mut fresh = 0;
        for (h, since) in &self.seen {
            if self.mature.contains(h) || self.disputed.contains(h) {
                continue;
            }
            if now_s.saturating_sub(*since) >= MATURITY_S {
                self.mature.insert(*h);
                fresh += 1;
            }
        }
        fresh
    }

    /// Final for this device: matured and no known contradiction. A contradiction that
    /// shows up later (separated part of the mesh reconnects) cancels that again.
    pub fn is_final(&self, spend: &Hash32) -> bool {
        self.mature.contains(spend) && !self.disputed.contains(spend)
    }

    /// May this device accept the payment offline? Entirely from the chip: yes. Otherwise only if the
    /// whole provenance comes along and every spend without a chip in it is final.
    pub fn acceptable_offline(&self, z: &Payment) -> bool {
        match verify_payment(&self.g, z) {
            Ok(true) => true,
            Ok(false) => z.proof.iter().chain(std::iter::once(&z.spend)).all(|a| {
                let h = a.hash();
                !self.disputed.contains(&h)
                    && a.inputs.iter().all(|e| self.spent.get(&(e.coin, e.key)).is_none_or(|x| *x == h))
                    && (!without_chip(&self.g, a) || self.is_final(&h))
            }),
            Err(_) => false,
        }
    }
}

/// Accept offline with maturity: matured account provenance counts as checked online (core rule), otherwise
/// it stays with the core (`Error::Offline`, check).
pub fn accept_offline(wallet: &mut CoinVault, maturity: &Maturity, z: &Payment) -> Result<Amount, Error> {
    wallet.accept(z, maturity.acceptable_offline(z))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phrase_twelve_words_round_trip() {
        let p = Phrase::new();
        assert_eq!(p.words().len(), 12);
        let text = p.words().join(" ");
        let q = Phrase::from_text(&format!("  {}  ", text.to_uppercase())).unwrap();
        assert_eq!(p.seed(), q.seed());
        assert_eq!(Phrase::from_qr(&p.qr_text()).unwrap().seed(), p.seed());
        assert!(Phrase::from_qr(&text).is_err());
        assert_ne!(Phrase::new().seed(), p.seed());
        let w = p.words();
        assert!(Phrase::from_text(&w[..11].join(" ")).is_err());
        assert!(Phrase::from_text(&[&w[..11], &["bytebloom"]].concat().join(" ")).is_err());
        let mut detected = 0;
        let mut attempts = 0;
        for i in 0..11 {
            let mut v = w.clone();
            v.swap(i, i + 1);
            if v != w {
                attempts += 1;
                if Phrase::from_text(&v.join(" ")).is_err() {
                    detected += 1;
                }
            }
        }
        // 4 bits of checksum: about 15 of 16 swaps are noticed.
        assert!(detected * 2 >= attempts, "checksum usually detects swaps ({detected}/{attempts})");
    }

    #[test]
    fn check_prompt() {
        let p = Phrase::new();
        let positions = Phrase::check_prompt();
        assert_eq!(positions.len(), 3);
        assert!(positions.windows(2).all(|x| x[0] < x[1]) && positions.iter().all(|i| *i < 12));
        let w = p.words();
        let correct: Vec<(usize, &str)> = positions.iter().map(|i| (*i, w[*i])).collect();
        assert!(p.check(&correct));
        let mut wrong = correct.clone();
        wrong[1].1 = if w[positions[1]] == "abandon" { "ability" } else { "abandon" };
        assert!(!p.check(&wrong));
        assert!(!p.check(&[]));
        assert!(!p.check(&[(12, "abandon")]));
    }

    #[test]
    fn same_phrase_same_keys() {
        let p = Phrase::new();
        let q = Phrase::from_text(&p.words().join(" ")).unwrap();
        for i in [0u64, 1, 19, 1000] {
            assert_eq!(key_from(&p.seed(), i).verifying_key(), key_from(&q.seed(), i).verifying_key());
        }
        assert_ne!(key_from(&p.seed(), 0).verifying_key(), key_from(&p.seed(), 1).verifying_key());
    }
}
