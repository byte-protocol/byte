//! Balance ledger as chip receipts: fixed total supply, no negative balance, no credit,
//! transferable offline, without consensus and without a blockchain.
//!
//! Paying means: the payer's vault (security chip, see `vault`) deducts the
//! amount and signs a receipt with a running counter. The receipt is
//! bound to exactly one recipient. Their vault accepts it exactly once. How the
//! receipt travels (internet, phone, radio, bus) does not matter; relayers without a chip
//! may collect it and hand it over later.
//!
//! This holds only what anyone can check without a chip: format, signatures, credential
//! of the vault (confirmed by the manufacturer or a root from the genesis).
//! Single acceptance rule: offline, a receipt counts only with a chip credential; without a chip
//! only once the recipient can check online (lists of redeemed receipts, `node`).

use serde::{Deserialize, Serialize};

use crate::crypto::{sha256, verify, Hash32, KeySet, NodeId, Signature};
use crate::Error;

/// Balance in units of 0.01 BYTE (1 BYTE = 100 units, the owner 14.12.2026; the apps divide by 100 and show two
/// decimals). Unsigned: there is no negative balance. The genesis of 10^25 BYTE = 10^27 units uses 90 of the 128 bits.
pub type Amount = u128;
/// Units per BYTE (byte-mesh `mesh/units.py` UNITS_PER_BYTE).
pub const UNITS_PER_BYTE: Amount = 100;
/// Smallest receipt, 1.00 BYTE (dust guard; the Python node enforces it in `Ledger.pay` and on every incoming receipt).
pub const MIN_RECEIPT: Amount = UNITS_PER_BYTE;
/// Account = public key of a vault, separate from the node identity.
pub type AccountId = NodeId;

/// Confirmation that an account key lives in a genuine vault
/// (for hardware: key attestation of the chip; in the simulation: software root).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Credential {
    pub account: AccountId,
    pub root: NodeId,
    pub sig: Signature,
}

impl Credential {
    fn bytes(account: &AccountId) -> Vec<u8> {
        [b"BYTE-vault-credential".as_slice(), &account.0].concat()
    }
    pub fn issue(root: &KeySet, account: AccountId) -> Credential {
        Credential { account, root: root.id(), sig: root.sign(&Self::bytes(&account)) }
    }
    pub fn valid(&self, g: &Genesis) -> bool {
        g.roots.contains(&self.root) && verify(&self.root, &Self::bytes(&self.account), &self.sig)
    }
    /// Fingerprint of the whole credential (account, root, signature); goes into the signed
    /// bytes of a receipt so that nobody can strip or swap it on the way (review F4).
    pub fn digest(&self) -> Hash32 {
        sha256(&[b"BYTE-credential-digest", &self.account.0, &self.root.0, &self.sig.0])
    }
}

/// The start of the network. The allocation consists of receipts of a one-time key
/// that is destroyed afterwards: after the genesis, no BYTE is ever created again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Genesis {
    pub name: String,
    /// Whose vault credentials are trusted (manufacturer roots).
    pub roots: Vec<NodeId>,
    pub issuer: NodeId,
    pub allocation: Vec<Receipt>,
}

impl Genesis {
    /// Creates a genesis with a one-time key; the key does not leave the function.
    pub fn create(name: &str, roots: Vec<NodeId>, allocation: &[(AccountId, Amount)]) -> Result<Genesis, Error> {
        let once = KeySet::new();
        let network = Self::network_pre(name, &roots, &once.id());
        let mut receipts = vec![];
        for (i, (to, amount)) in allocation.iter().enumerate() {
            receipts.push(Receipt::sign(&once, network, None, *to, *amount, i as u64, [0; 32])?);
        }
        let g = Genesis { name: name.into(), roots, issuer: once.id(), allocation: receipts };
        g.verify()?;
        Ok(g)
    }

    fn network_pre(name: &str, roots: &[NodeId], issuer: &NodeId) -> Hash32 {
        let w: Vec<u8> = roots.iter().flat_map(|k| k.0).collect();
        sha256(&[b"BYTE-network", name.as_bytes(), &w, &issuer.0])
    }

    pub fn network_id(&self) -> Hash32 {
        Self::network_pre(&self.name, &self.roots, &self.issuer)
    }

    pub fn total_supply(&self) -> Result<Amount, Error> {
        self.allocation.iter().try_fold(0u128, |s, q| s.checked_add(q.amount)).ok_or(Error::Overflow)
    }

    pub fn verify(&self) -> Result<(), Error> {
        for (i, q) in self.allocation.iter().enumerate() {
            if q.from != self.issuer || q.counter != i as u64 || !q.signature_valid() || q.network != self.network_id() {
                return Err(Error::Proof("invalid genesis allocation"));
            }
        }
        self.total_supply()?;
        Ok(())
    }
}

/// The chip receipt: "Vault `from` debited `amount`, for `to`, number `counter`."
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Receipt {
    pub network: Hash32,
    pub from: AccountId,
    /// Credential of the paying chip (None for the genesis allocation and for devices without a chip).
    /// Signed since receipt format v2 (its digest is part of the signed bytes).
    pub credential: Option<Credential>,
    pub to: AccountId,
    pub amount: Amount,
    /// Running count in the payer's vault, never repeated.
    pub counter: u64,
    /// Freely chosen, co-signed payment reference (e.g. invoice number), otherwise zeros.
    pub reference: Hash32,
    pub sig: Signature,
}

impl Receipt {
    /// Signed bytes. v2 (protocol version 3): the credential digest is signed too (zeros = no
    /// credential), so a relay can no longer strip the credential and downgrade the receipt (F4).
    #[allow(clippy::too_many_arguments)]
    fn bytes(
        network: &Hash32,
        from: &AccountId,
        credential: Option<&Credential>,
        to: &AccountId,
        amount: Amount,
        counter: u64,
        reference: &Hash32,
    ) -> Vec<u8> {
        let cred = credential.map(Credential::digest).unwrap_or([0; 32]);
        [
            b"BYTE-receipt-v2".as_slice(),
            network,
            &from.0,
            &cred,
            &to.0,
            &amount.to_le_bytes(),
            &counter.to_le_bytes(),
            reference,
        ]
        .concat()
    }

    fn own_bytes(&self) -> Vec<u8> {
        Self::bytes(&self.network, &self.from, self.credential.as_ref(), &self.to, self.amount, self.counter, &self.reference)
    }

    pub fn sign(
        k: &KeySet,
        network: Hash32,
        credential: Option<Credential>,
        to: AccountId,
        amount: Amount,
        counter: u64,
        reference: Hash32,
    ) -> Result<Receipt, Error> {
        if amount == 0 {
            return Err(Error::Rule("amount 0 needs no receipt"));
        }
        let sig = k.sign(&Self::bytes(&network, &k.id(), credential.as_ref(), &to, amount, counter, &reference));
        Ok(Receipt { network, from: k.id(), credential, to, amount, counter, reference, sig })
    }

    pub fn signature_valid(&self) -> bool {
        verify(&self.from, &self.own_bytes(), &self.sig)
    }

    /// Unique identifier: per payer and counter there is at most one valid receipt.
    pub fn key(&self) -> (AccountId, u64) {
        (self.from, self.counter)
    }

    /// Fingerprint of the signed content (including the credential digest since v2).
    pub fn hash(&self) -> Hash32 {
        sha256(&[&self.own_bytes()])
    }

    /// Strict: valid and acceptable offline (confirmed chip or genesis).
    pub fn verify(&self, g: &Genesis) -> Result<(), Error> {
        if self.with_chip(g)? { Ok(()) } else { Err(Error::Offline("no confirmed hardware chip")) }
    }

    /// Checks network, amount, signature and the genesis rule. `true` = from the confirmed
    /// hardware chip (attestation of a root from the genesis) or from the genesis:
    /// counts offline. `false` = without chip: counts only after the online check (`node`).
    pub fn with_chip(&self, g: &Genesis) -> Result<bool, Error> {
        self.verify_base(g)?;
        if self.from == g.issuer {
            return Ok(true);
        }
        Ok(matches!(&self.credential, Some(a) if a.account == self.from && a.valid(g)))
    }

    /// Everything except the chip. The recipient checks uniqueness.
    pub fn verify_base(&self, g: &Genesis) -> Result<(), Error> {
        if self.network != g.network_id() {
            return Err(Error::Proof("receipt from another network"));
        }
        if self.amount == 0 {
            return Err(Error::Rule("empty receipt"));
        }
        if self.from == self.to {
            return Err(Error::Rule("receipt to oneself"));
        }
        if !self.signature_valid() {
            return Err(Error::Proof("signature wrong"));
        }
        if self.from == g.issuer {
            // Only the receipts that are actually in the genesis.
            if !g.allocation.iter().any(|z| z.hash() == self.hash()) {
                return Err(Error::Proof("genesis key outside the genesis"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn genesis_and_receipt() {
        let root = KeySet::new();
        let start = KeySet::new();
        let g = Genesis::create("t", vec![root.id()], &[(start.id(), 1000)]).unwrap();
        assert_eq!(g.total_supply().unwrap(), 1000);
        g.allocation[0].verify(&g).unwrap();
        // Tampered genesis allocation (more money) is detected.
        let mut evil = g.clone();
        evil.allocation[0].amount = 2000;
        assert!(evil.verify().is_err());

        let credential = Credential::issue(&root, start.id());
        let z = KeySet::new();
        let q = Receipt::sign(&start, g.network_id(), Some(credential.clone()), z.id(), 10, 0, [0; 32]).unwrap();
        q.verify(&g).unwrap();
        // Stripping or swapping the credential afterwards breaks the signature (F4, receipt v2).
        let mut without = q.clone();
        without.credential = None;
        assert!(matches!(without.verify(&g), Err(Error::Proof(_))));
        assert!(without.with_chip(&g).is_err());
        let foreign = Credential::issue(&root, z.id());
        let mut wrong = q.clone();
        wrong.credential = Some(foreign.clone());
        assert!(matches!(wrong.verify(&g), Err(Error::Proof(_))));
        // A receipt signed with a foreign credential is valid but not from a chip (checkable only online).
        let signed_foreign = Receipt::sign(&start, g.network_id(), Some(foreign), z.id(), 10, 3, [0; 32]).unwrap();
        assert!(matches!(signed_foreign.verify(&g), Err(Error::Offline(_))));
        assert!(!signed_foreign.with_chip(&g).unwrap());
        // Signed without a credential: valid, counts only online.
        let plain = Receipt::sign(&start, g.network_id(), None, z.id(), 10, 4, [0; 32]).unwrap();
        assert!(matches!(plain.verify(&g), Err(Error::Offline(_))));
        let other_root = KeySet::new();
        let q2 = Receipt::sign(&start, g.network_id(), Some(Credential::issue(&other_root, start.id())), z.id(), 10, 1, [0; 32]).unwrap();
        assert!(q2.verify(&g).is_err());
        // Change amount or recipient afterwards.
        let mut more = q.clone();
        more.amount = 11;
        assert!(more.verify(&g).is_err());
        let mut redirected = q.clone();
        redirected.to = start.id();
        assert!(redirected.verify(&g).is_err());
        // A receipt of 0 does not exist.
        assert!(Receipt::sign(&start, g.network_id(), None, z.id(), 0, 2, [0; 32]).is_err());
        // The reference is co-signed.
        let mut other_reference = q.clone();
        other_reference.reference = [7; 32];
        assert!(other_reference.verify(&g).is_err());
    }

    #[test]
    fn other_network_and_genesis_key() {
        let w = KeySet::new();
        let s = KeySet::new();
        let g1 = Genesis::create("one", vec![w.id()], &[(s.id(), 5)]).unwrap();
        let g2 = Genesis::create("two", vec![w.id()], &[(s.id(), 5)]).unwrap();
        assert!(g1.allocation[0].verify(&g2).is_err());
    }

    /// Regression F4 (security review 2026-12-10): a relay strips the chip credential to force
    /// "wait for online check" at a point of sale. Since receipt v2 the credential is signed.
    #[test]
    fn f4_credential_strip_breaks_signature() {
        let root = KeySet::new();
        let a = KeySet::new();
        let b = KeySet::new();
        let g = Genesis::create("f4", vec![root.id()], &[(a.id(), 100)]).unwrap();
        let q = Receipt::sign(&a, g.network_id(), Some(Credential::issue(&root, a.id())), b.id(), 10, 0, [0; 32]).unwrap();
        assert!(q.with_chip(&g).unwrap());
        let mut stripped = q.clone();
        stripped.credential = None;
        assert_ne!(stripped.hash(), q.hash(), "hash covers the credential");
        assert!(!stripped.signature_valid());
        assert!(matches!(stripped.with_chip(&g), Err(Error::Proof(_))));
        // Re-issuing a credential from the same root does not help: the signature differs.
        let mut reissued = q.clone();
        reissued.credential = Some(Credential { sig: root.sign(b"other"), ..q.credential.clone().unwrap() });
        assert!(!reissued.signature_valid());
    }
}
