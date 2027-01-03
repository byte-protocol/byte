//! Proof-of-concept tests for docs/SECURITY_REVIEW.md. Local, in-memory, own code only.
//! They PASS when the weakness is present (the assertion documents the attack succeeding),
//! except a2: fixed on 2026-12-11 (receipt v2), it now passes when the weakness is absent.
use byte_core::balance::{Credential, Genesis, Receipt};
use byte_core::node::Delivery;
use byte_core::crypto::KeySet;
use byte_core::sim::Mesh;
use byte_core::transport::{MemoryTransport, Transport};
use byte_core::vault::{SoftwareVault, Vault};
use byte_core::Error;

fn vault(w: &KeySet, g: &Genesis, k: &KeySet) -> SoftwareVault {
    SoftwareVault::new(k.clone_for_test(), Credential::issue(w, k.id()), g.clone()).unwrap()
}

/// A1: cloned chip key -> same balance spent twice offline, supply grows, no ban mechanism.
#[test]
fn a1_clone_inflates_supply_and_inflation_propagates() {
    let w = KeySet::new();
    let (ka, kb, kc, kd) = (KeySet::new(), KeySet::new(), KeySet::new(), KeySet::new());
    let g = Genesis::create("poc", vec![w.id()], &[(ka.id(), 1000)]).unwrap();
    let mut a1 = vault(&w, &g, &ka);
    a1.accept(&g.allocation[0], false).unwrap();
    let mut a2 = a1.copy_for_test(); // cloned / extracted chip key
    let (mut b, mut c, mut d) = (vault(&w, &g, &kb), vault(&w, &g, &kc), vault(&w, &g, &kd));
    let q1 = a1.pay(b.account(), 1000, [0; 32]).unwrap();
    let q2 = a2.pay(c.account(), 1000, [0; 32]).unwrap();
    assert_eq!(b.accept(&q1, false).unwrap(), 1000);
    assert_eq!(c.accept(&q2, false).unwrap(), 1000); // both offline-accepted
    // the inflated coins keep circulating with a valid chip receipt
    let q3 = c.pay(d.account(), 1000, [0; 32]).unwrap();
    assert_eq!(d.accept(&q3, false).unwrap(), 1000);
    let supply = a1.balance() + a2.balance() + b.balance() + c.balance() + d.balance();
    assert_eq!(supply, 2000, "fixed supply 1000 silently became 2000");
    // the attacker's clone can keep going: (account, counter) is per-clone, no ban list exists in the core
    let q4 = a2.pay(d.account(), 0u128.max(1), [0; 32]);
    assert!(matches!(q4, Err(Error::Rule(_)))); // only because balance is 0 on the clone
}

/// A2 (FIXED 2026-12-11, receipt format v2 / protocol version 3): the chip credential is now part of
/// the signed bytes. Stripping it changes the hash and breaks the signature; the receipt is refused
/// outright instead of being downgraded to "wait for online check". This test now PASSES when the
/// weakness is ABSENT.
#[test]
fn a2_credential_strip_is_refused_since_receipt_v2() {
    let w = KeySet::new();
    let (ka, kb) = (KeySet::new(), KeySet::new());
    let g = Genesis::create("poc", vec![w.id()], &[(ka.id(), 100)]).unwrap();
    let mut a = vault(&w, &g, &ka);
    a.accept(&g.allocation[0], false).unwrap();
    let mut b = vault(&w, &g, &kb);
    let q = a.pay(b.account(), 10, [0; 32]).unwrap();
    let mut stripped = q.clone();
    stripped.credential = None;
    assert_ne!(stripped.hash(), q.hash(), "hash covers the credential");
    assert!(!stripped.signature_valid());
    assert!(matches!(b.accept(&stripped, false), Err(Error::Proof(_))));
    assert_eq!(b.accept(&q, false).unwrap(), 10);
}

/// A3: collector accepts and counts receipts of throw-away keys without chip and without balance.
#[test]
fn a3_collector_shows_fake_balance_and_is_unbounded() {
    let mut n = Mesh::chain(2, 1_000);
    let s = n.add_collector(1);
    n.connect(0, s);
    n.run();
    let owner = n.account(1);
    let network = n.genesis.network_id();
    let fake = KeySet::new();
    let q = Receipt::sign(&fake, network, None, owner, u128::MAX / 4, 0, [0; 32]).unwrap();
    n.nodes[s].accept_receipt(q).unwrap();
    assert_eq!(n.nodes[s].balance(), u128::MAX / 4, "OLED would show this as received");
    // no cap in the core: 5000 throw-away keys, 5000 stored receipts
    for _ in 0..5000 {
        let k = KeySet::new();
        let q = Receipt::sign(&k, network, None, owner, 1, 0, [0; 32]).unwrap();
        n.nodes[s].accept_receipt(q).unwrap();
    }
    assert_eq!(n.nodes[s].hand_over_collection().len(), 5001);
}

/// A4: no minimum amount -> every 1-unit receipt is stored forever in every node's redeemed list.
#[test]
fn a4_dust_receipts_grow_the_redeemed_list() {
    let mut n = Mesh::chain(2, 10_000);
    let (ben, nb) = (n.account(1), n.id(1));
    for _ in 0..2000 {
        n.nodes[0].transfer(ben, 1, Delivery::Neighbor { id: nb }).unwrap();
    }
    n.run();
    let len0 = n.nodes[0].redeemed().len();
    let len1 = n.nodes[1].redeemed().len();
    let bytes: usize = n.nodes[1].redeemed().iter().map(|q| serde_json::to_vec(q).unwrap().len()).sum();
    println!("A4 dust: list0={len0} list1={len1} json_bytes={bytes} per_receipt={}", bytes / len1.max(1));
    assert!(len1 >= 2000, "recipient stores every dust receipt (sender list: {len0})");
}

/// A5: reconnecting makes the victim re-send its whole list (amplification), unauthenticated peer.
#[test]
fn a5_reconnect_amplification() {
    let mut n = Mesh::chain(2, 10_000);
    let (ben, nb) = (n.account(1), n.id(1));
    for _ in 0..1500 {
        n.nodes[0].transfer(ben, 1, Delivery::Neighbor { id: nb }).unwrap();
    }
    n.run();
    let attacker = n.add_collector(1); // fresh key, no balance, no chip
    let victim_addr = n.nodes[1].address();
    let att_addr = n.nodes[attacker].address();
    let mut sum_victim = 0usize;
    let mut sum_attacker = 0usize;
    for _ in 0..3 {
        let from = n.ether.borrow().capture.len();
        n.nodes[attacker].connect(&victim_addr).unwrap();
        n.run();
        let mut att_frames = 0;
        for (f, _t, b) in n.ether.borrow().capture[from..].iter() {
            if *f == victim_addr { sum_victim += b.len(); }
            // a real attacker sends only the two handshake frames (Hello1, Hello3) and nothing else
            if *f == att_addr && att_frames < 2 { sum_attacker += b.len(); att_frames += 1; }
        }
    }
    println!("A5 attacker sent {sum_attacker} B, victim sent {sum_victim} B (x{})", sum_victim / sum_attacker.max(1));
    assert!(sum_victim > 20 * sum_attacker);
}

/// A6: unlimited unauthenticated Hello1 are all answered (DH + signature each), no per-source cap.
#[test]
fn a6_hello_flood_all_answered() {
    let mut n = Mesh::chain(2, 100);
    let victim_addr = n.nodes[1].address();
    let network = n.genesis.network_id();
    let mut sources = vec![];
    for i in 0..3000 {
        let mut t = MemoryTransport::new(&n.ether, &format!("flood:{i}"));
        let (_l, h1) = byte_core::link::Link::start(&network);
        t.send(&victim_addr, h1.encode()).unwrap();
        sources.push(t);
    }
    n.run();
    let answered = sources.iter_mut().map(|t| t.receive().is_some()).filter(|b| *b).count();
    println!("A6 hello flood: 3000 sent, {answered} answered");
    assert_eq!(answered, 3000);
}
