//! Vault: the only place that holds a balance, debits it and signs receipts.
//!
//! Later a security chip in the device (Android StrongBox/TEE, iPhone Secure Enclave,
//! PC TPM, secure element in the ESP32 modem): the key never leaves the chip, debiting
//! and signing are one step, the counter only runs forward (even after
//! restoring a backup). That is why its receipts count offline.
//!
//! For now there is only the `SoftwareVault` for tests and simulation. It follows the same
//! rules but can be copied. With a credential it plays a chip in the simulation,
//! without a credential a device without a chip (its receipts count only after the online check).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::balance::{Amount, AccountId, Credential, Genesis, Receipt};
use crate::crypto::{Hash32, KeySet};
use crate::Error;

pub trait Vault {
    fn kind(&self) -> &'static str;
    fn account(&self) -> AccountId;
    fn balance(&self) -> Amount;
    /// Deducts `amount` and signs the receipt, inseparably. No negative balance.
    /// `reference` is a freely chosen payment reference (invoice number), otherwise zeros.
    fn pay(&mut self, to: AccountId, amount: Amount, reference: Hash32) -> Result<Receipt, Error>;
    /// Accepts a receipt addressed to this account exactly once. Without a chip credential
    /// only with `online_checked` (the node checked it against the redeemed lists),
    /// otherwise `Error::Offline`.
    fn accept(&mut self, q: &Receipt, online_checked: bool) -> Result<Amount, Error>;
}

/// State of a software vault (for backup and recovery).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VaultState {
    balance: Amount,
    counter: u64,
    accepted: Vec<Receipt>,
    /// Offline-accepted chip amount not yet confirmed online (see `set_offline_cap`).
    #[serde(default)]
    offline_open: Amount,
}

pub struct SoftwareVault {
    keys: KeySet,
    /// None = device without a confirmed chip.
    credential: Option<Credential>,
    genesis: Genesis,
    balance: Amount,
    counter: u64,
    accepted: BTreeMap<(AccountId, u64), Receipt>,
    /// Optional ceiling for chip receipts accepted offline and not yet confirmed online.
    /// None (default) = today's behaviour: every valid chip receipt counts offline.
    /// Groundwork for the policy decision "chip protection before real money" (Gesamtprüfung 11.12.):
    /// a copied chip can then spend at most this much per recipient before an online check catches it.
    offline_cap: Option<Amount>,
    offline_open: Amount,
}

impl SoftwareVault {
    pub fn new(keys: KeySet, credential: Credential, genesis: Genesis) -> Result<Self, Error> {
        if credential.account != keys.id() || !credential.valid(&genesis) {
            return Err(Error::Proof("credential does not match the vault"));
        }
        Ok(Self::raw(keys, Some(credential), genesis))
    }

    /// Vault on a device without a confirmed security chip.
    pub fn without_chip(keys: KeySet, genesis: Genesis) -> Self {
        Self::raw(keys, None, genesis)
    }

    fn raw(keys: KeySet, credential: Option<Credential>, genesis: Genesis) -> Self {
        SoftwareVault { keys, credential, genesis, balance: 0, counter: 0, accepted: BTreeMap::new(), offline_cap: None, offline_open: 0 }
    }

    pub fn backup(&self) -> VaultState {
        VaultState {
            balance: self.balance,
            counter: self.counter,
            accepted: self.accepted.values().cloned().collect(),
            offline_open: self.offline_open,
        }
    }

    /// Ceiling for chip receipts accepted offline (None = no ceiling, the default). Above it a chip
    /// receipt is refused offline (`Error::Offline`) until `online_confirmed` is called.
    pub fn set_offline_cap(&mut self, cap: Option<Amount>) {
        self.offline_cap = cap;
    }

    /// Offline-accepted chip amount still waiting for the online check.
    pub fn offline_open(&self) -> Amount {
        self.offline_open
    }

    /// The node has checked everything accepted so far against the redeemed lists: the offline budget is free again.
    pub fn online_confirmed(&mut self) {
        self.offline_open = 0;
    }

    /// Restores a backup. A chip would refuse this (counter only forward);
    /// the software vault allows it so that tests can show the consequences.
    pub fn restore(&mut self, z: VaultState) {
        self.balance = z.balance;
        self.counter = z.counter;
        self.accepted = z.accepted.into_iter().map(|q| (q.key(), q)).collect();
        self.offline_open = z.offline_open;
    }

    /// Only for the "key on two devices" test.
    pub fn copy_for_test(&self) -> SoftwareVault {
        let mut t = Self::raw(self.keys.clone_for_test(), self.credential.clone(), self.genesis.clone());
        t.restore(self.backup());
        t
    }

    pub fn credential(&self) -> Option<&Credential> {
        self.credential.as_ref()
    }
}

impl Vault for SoftwareVault {
    fn kind(&self) -> &'static str {
        if self.credential.is_some() { "software-chip" } else { "without-chip" }
    }

    fn account(&self) -> AccountId {
        self.keys.id()
    }

    fn balance(&self) -> Amount {
        self.balance
    }

    fn pay(&mut self, to: AccountId, amount: Amount, reference: Hash32) -> Result<Receipt, Error> {
        if amount == 0 {
            return Err(Error::Rule("amount 0 needs no payment"));
        }
        if to == self.account() {
            return Err(Error::Rule("payment to oneself"));
        }
        let remainder = self.balance.checked_sub(amount).ok_or(Error::Rule("balance too low (there is no negative balance)"))?;
        let nr = self.counter;
        let next = nr.checked_add(1).ok_or(Error::Overflow)?;
        let q = Receipt::sign(&self.keys, self.genesis.network_id(), self.credential.clone(), to, amount, nr, reference)?;
        // Debit and counter-forward belong together (a single step in the chip).
        self.balance = remainder;
        self.counter = next;
        Ok(q)
    }

    fn accept(&mut self, q: &Receipt, online_checked: bool) -> Result<Amount, Error> {
        let with_chip = q.with_chip(&self.genesis)?;
        if let Some(old) = self.accepted.get(&q.key()) {
            return Err(if old.hash() == q.hash() {
                Error::Replay("receipt already accepted")
            } else {
                Error::DoubleSpend("second receipt with the same number")
            });
        }
        if q.to != self.account() {
            return Err(Error::Proof("receipt is for another account"));
        }
        if !with_chip && !online_checked {
            return Err(Error::Offline("no confirmed hardware chip, checkable only online"));
        }
        // Offline chip receipts (not the genesis allocation) count against the optional offline ceiling.
        let offline_part = if !online_checked && q.credential.is_some() { q.amount } else { 0 };
        let open = self.offline_open.checked_add(offline_part).ok_or(Error::Overflow)?;
        if let Some(cap) = self.offline_cap {
            if offline_part > 0 && open > cap {
                return Err(Error::Offline("offline ceiling reached, accept after the online check"));
            }
        }
        self.balance = self.balance.checked_add(q.amount).ok_or(Error::Overflow)?;
        self.offline_open = open;
        self.accepted.insert(q.key(), q.clone());
        Ok(q.amount)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::KeySet;

    fn setup(supply: Amount) -> (KeySet, Genesis, SoftwareVault, SoftwareVault) {
        let root = KeySet::new();
        let ka = KeySet::new();
        let kb = KeySet::new();
        let g = Genesis::create("t", vec![root.id()], &[(ka.id(), supply)]).unwrap();
        let mut a = SoftwareVault::new(ka.clone_for_test(), Credential::issue(&root, ka.id()), g.clone()).unwrap();
        let b = SoftwareVault::new(kb.clone_for_test(), Credential::issue(&root, kb.id()), g.clone()).unwrap();
        a.accept(&g.allocation[0], false).unwrap();
        (root, g, a, b)
    }

    #[test]
    fn pay_and_accept() {
        let (_, _, mut a, mut b) = setup(100);
        let q = a.pay(b.account(), 30, [0; 32]).unwrap();
        assert_eq!(a.balance(), 70);
        assert_eq!(b.accept(&q, false).unwrap(), 30);
        assert_eq!(b.balance(), 30);
        // Accepting twice gains nothing.
        assert!(matches!(b.accept(&q, false), Err(Error::Replay(_))));
        assert_eq!(b.balance(), 30);
        // Not for me.
        assert!(a.accept(&q, false).is_err());
    }

    #[test]
    fn no_negative_no_zero_no_overflow() {
        let (_, _, mut a, b) = setup(10);
        assert!(a.pay(b.account(), 11, [0; 32]).is_err());
        assert!(a.pay(b.account(), 0, [0; 32]).is_err());
        assert_eq!(a.balance(), 10);
        let q = a.pay(b.account(), 10, [0; 32]).unwrap();
        assert_eq!(q.counter, 0);
        assert!(a.pay(b.account(), 1, [0; 32]).is_err());
    }

    #[test]
    fn genesis_only_once() {
        let (_, g, mut a, _) = setup(100);
        assert!(a.accept(&g.allocation[0], false).is_err());
        assert_eq!(a.balance(), 100);
    }

    #[test]
    fn restoring_a_backup_is_detected() {
        let (_, _, mut a, mut b) = setup(100);
        let old = a.backup();
        let q1 = a.pay(b.account(), 100, [0; 32]).unwrap();
        a.restore(old);
        let q2 = a.pay(b.account(), 99, [0; 32]).unwrap();
        assert_eq!(q1.key(), q2.key());
        b.accept(&q1, false).unwrap();
        assert!(matches!(b.accept(&q2, false), Err(Error::DoubleSpend(_))));
        assert_eq!(b.balance(), 100);
    }

    #[test]
    fn offline_cap_default_off_then_limits_copied_chip() {
        let (_, _, mut a, mut b) = setup(100);
        // Default: no ceiling (today's behaviour), everything counts offline.
        let q = a.pay(b.account(), 30, [0; 32]).unwrap();
        assert_eq!(b.accept(&q, false).unwrap(), 30);
        assert_eq!(b.offline_open(), 30);
        // With a ceiling of 50: 20 more pass offline, then the vault waits for the online check.
        b.set_offline_cap(Some(50));
        let q1 = a.pay(b.account(), 20, [0; 32]).unwrap();
        assert_eq!(b.accept(&q1, false).unwrap(), 20);
        let q2 = a.pay(b.account(), 5, [1; 32]).unwrap();
        assert!(matches!(b.accept(&q2, false), Err(Error::Offline(_))));
        assert_eq!(b.balance(), 50);
        // Online (the node checked the redeemed lists) it counts and does not use the offline budget.
        assert_eq!(b.accept(&q2, true).unwrap(), 5);
        assert_eq!(b.offline_open(), 50);
        b.online_confirmed();
        assert_eq!(b.offline_open(), 0);
        let q3 = a.pay(b.account(), 10, [2; 32]).unwrap();
        assert_eq!(b.accept(&q3, false).unwrap(), 10);
        // The open amount survives a backup.
        let mut c = b.copy_for_test();
        assert_eq!(c.offline_open(), 10);
        c.set_offline_cap(Some(10));
        let q4 = a.pay(b.account(), 1, [3; 32]).unwrap();
        assert!(matches!(c.accept(&q4, false), Err(Error::Offline(_))));
    }

    #[test]
    fn without_chip_only_with_online_check() {
        let (_, g, mut a, _) = setup(100);
        let mut c = SoftwareVault::without_chip(KeySet::new(), g.clone());
        let mut d = SoftwareVault::without_chip(KeySet::new(), g);
        // Chip receipt: even a device without a chip accepts it offline.
        let q = a.pay(c.account(), 40, [0; 32]).unwrap();
        assert_eq!(c.accept(&q, false).unwrap(), 40);
        // Receipt without chip: not offline, yes after online check, into the normal balance.
        let q2 = c.pay(d.account(), 15, [0; 32]).unwrap();
        assert!(q2.credential.is_none());
        assert!(matches!(d.accept(&q2, false), Err(Error::Offline(_))));
        assert_eq!(d.balance(), 0);
        assert_eq!(d.accept(&q2, true).unwrap(), 15);
        assert_eq!(d.balance(), 15);
        assert!(matches!(d.accept(&q2, true), Err(Error::Replay(_))));
    }
}
