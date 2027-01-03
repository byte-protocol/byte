//! Stress test (10.12.2026, task 20261210-062521-265c): fraud attempts against the core.
//! Tests `s..` each demonstrate a gap that was found (red before the fix, green after).
//! Tests `repelled_..` are attacks that already failed before.
//! Tests `residual_risk_..` record what cannot be closed in principle; they
//! check today's behavior so that a change is noticed.

use std::time::Instant;

use byte_core::balance::{Credential, Genesis, Receipt};
use byte_core::coins::{keys_needed, CoinGenesis, CoinVault, DeviceKind, Input, Output, Spend};
use byte_core::crypto::{verify, KeySet, NodeId, Signature};
use byte_core::node::{Delivery, Message, Offer, Wallet};
use byte_core::relay::{build_onion, open_layer, Hop};
use byte_core::sim::Mesh;
use byte_core::vault::{SoftwareVault, Vault as _};
use byte_core::Error;

const SUPPLY: u128 = 1_000_000;

/// Ed25519 key of small order: the identity element (y = 1).
fn weak_key() -> NodeId {
    let mut b = [0u8; 32];
    b[0] = 1;
    NodeId(b)
}

/// R = identity element, S = 0: "valid" under a weak key for every message.
fn universal_signature() -> Signature {
    let mut b = vec![0u8; 64];
    b[0] = 1;
    Signature(b)
}

fn node_without_chip(n: &mut Mesh, to: usize) -> (usize, KeySet) {
    let k = KeySet::new();
    let i = n.add_node(Wallet::Vault(Box::new(SoftwareVault::without_chip(k.clone_for_test(), n.genesis.clone()))));
    n.connect(i, to);
    n.run();
    (i, k)
}

/// S1 (medium, cryptography): signatures were checked with `verify` instead of `verify_strict`.
/// Under a key of small order a fixed signature then counts for every message: whoever pays
/// to such an account (typo, "burning") has money that anyone can spend, without a key.
#[test]
fn s1_weak_key_anyone_can_sign() {
    let w = weak_key();
    assert!(!verify(&w, b"arbitrary message", &universal_signature()), "universal signature is valid");

    let mut n = Mesh::chain(3, SUPPLY);
    n.nodes[0].transfer(w, 50, Delivery::Manual).unwrap();
    let to_w = n.nodes[0].to_carry.pop().unwrap();
    // The payment to W travels by gossip to the thief (node 2).
    let thief_id = n.id(2);
    n.nodes[1].send_to(&thief_id, &Message::Redeemed(vec![to_w])).unwrap();
    n.run();
    let forged = Receipt {
        network: n.genesis.network_id(),
        from: w,
        credential: None,
        to: n.account(2),
        amount: 50,
        counter: 0,
        reference: [0; 32],
        sig: universal_signature(),
    };
    n.nodes[2].set_online(true);
    let r = n.nodes[2].accept_receipt(forged);
    assert!(r.is_err(), "thief spends foreign money without a key: {r:?}");
    assert_eq!(n.nodes[2].balance(), 0);
}

/// S2 (low): A receipt to oneself (from = to) is credited at the device without a chip,
/// without anything being debited; the displayed balance doubles, the list does not.
#[test]
fn s2_receipt_to_oneself_doubles_the_balance() {
    let mut n = Mesh::chain(2, SUPPLY);
    let (f, k) = node_without_chip(&mut n, 1);
    let fk = n.account(f);
    n.nodes[0].transfer(fk, 500, Delivery::Manual).unwrap();
    let q = n.nodes[0].to_carry.pop().unwrap();
    assert_eq!(n.nodes[f].accept_receipt(q), Ok(500));
    n.nodes[f].set_online(true);
    let own = Receipt::sign(&k, n.genesis.network_id(), None, fk, 500, 77, [0; 32]).unwrap();
    let r = n.nodes[f].accept_receipt(own);
    assert!(r.is_err(), "self-payment accepted: {r:?}");
    assert_eq!(n.nodes[f].balance(), 500);
}

/// Gossip message with `count` entries from throwaway keys (validly signed,
/// without chip, uncovered: never taken in, but checked every time).
fn throwaway_list(n: &Mesh, count: usize) -> Vec<Receipt> {
    let network = n.genesis.network_id();
    let target = n.account(1);
    (0..count).map(|_| Receipt::sign(&KeySet::new(), network, None, target, 1, 0, [0; 32]).unwrap()).collect()
}

fn deliver_list(n: &mut Mesh, list: Vec<Receipt>) -> f64 {
    let id = n.id(1);
    n.nodes[0].send_to(&id, &Message::Redeemed(list)).unwrap();
    let t = Instant::now();
    n.run();
    t.elapsed().as_secs_f64()
}

/// S3 (high, load/DoS): An attacker signs 4096 throwaway entries once and
/// sends the same message again and again. The recipient re-checks all
/// signatures every time (uncovered means: never remembered). Broken signatures cost
/// just as much. Attacker pays once, victim every time.
#[test]
fn s3_gossip_repetition_costs_all_signatures_every_time() {
    let mut n = Mesh::chain(2, SUPPLY);
    let list = throwaway_list(&n, 4096);
    deliver_list(&mut n, list.clone());
    // Broken signatures (honest neighbors never send those).
    let mut broken = throwaway_list(&n, 4096);
    for q in &mut broken {
        q.sig.0[5] ^= 1;
    }
    // Measure alternately so that foreign load hits all three equally: fresh list (full
    // check needed), repetition, broken list.
    let (mut fresh, mut again, mut junk) = (0.0, 0.0, 0.0);
    for _ in 0..4 {
        let f = throwaway_list(&n, 4096);
        fresh += deliver_list(&mut n, f);
        again += deliver_list(&mut n, list.clone());
        junk += deliver_list(&mut n, broken.clone());
    }
    println!("MEASUREMENT gossip 4x 4096 entries: fresh {fresh:.3} s, repetition {again:.3} s, broken {junk:.3} s");
    assert!(again < 0.6 * fresh, "repetition costs the full check every time: {again:.3} s against {fresh:.3} s");
    assert!(junk < 0.6 * fresh, "broken lists cost the full check: {junk:.3} s against {fresh:.3} s");
    assert_eq!(n.nodes[1].redeemed().len(), 1, "only the genesis allocation");
}

/// S4 (high, Sybil/memory): 5000 fake-node offers, each validly signed, fill
/// `known` without limit and are passed on to all neighbors (amplification).
#[test]
fn s4_sybil_offers_flood_known() {
    let mut n = Mesh::chain(3, SUPPLY);
    let network = n.genesis.network_id();
    let target = n.id(1);
    let t = Instant::now();
    for _ in 0..5000 {
        let a = Offer::sign(&KeySet::new(), &network, 0, 0, 3);
        n.nodes[0].send_to(&target, &Message::Offer(a)).unwrap();
    }
    n.run();
    println!("MEASUREMENT 5000 Sybil offers: {:.2} s, known at 1: {}, at 2: {}", t.elapsed().as_secs_f64(), n.nodes[1].known.len(), n.nodes[2].known.len());
    assert!(n.nodes[1].known.len() <= 4096, "known grows without limit: {}", n.nodes[1].known.len());
    assert!(n.nodes[2].known.len() <= 4096, "passed on without limit: {}", n.nodes[2].known.len());
    // Real neighbors stay known and reachable, their new prices arrive.
    n.nodes[2].set_price(3);
    n.run();
    assert_eq!(n.nodes[1].known.get(&n.id(2)).map(|a| a.price_per_byte), Some(3));
}

/// S5 (medium, anonymity): `bytes` in every layer is the size at the first hop.
/// The first relayer sees bytes == own size and thus knows for certain that its
/// predecessor is the sender (anonymity "always on" broken).
#[test]
fn s5_first_hop_recognizes_the_sender() {
    let k: Vec<KeySet> = (0..3).map(|_| KeySet::new()).collect();
    let route: Vec<Hop> = k.iter().map(|s| Hop { profile: s.profile(), price: 1 }).collect();
    let mut sees_later = 0;
    for _ in 0..64 {
        let (z, _) = build_onion(&route, b"{\"Text\":\"x\"}").unwrap();
        let s0 = open_layer(&k[0], &z).unwrap();
        // One layer (overhead per hop) is the size difference to the next.
        let layer = z.len() - s0.inner.len();
        assert!(s0.bytes as usize >= z.len());
        if s0.bytes as usize >= z.len() + layer {
            sees_later += 1;
        }
    }
    assert!(sees_later > 0, "first hop recognizes the sender in 64 of 64 cases");
}

fn coin_mesh(supply: u128) -> (KeySet, CoinGenesis, CoinVault) {
    let w = KeySet::new();
    let (g, a) = CoinGenesis::create("t", vec![w.id()], supply, DeviceKind::Chip(w.clone_for_test())).unwrap();
    (w, g, a)
}

/// Validly signed fake spend: "spends" the coin `coin` with its own
/// throwaway key (the coin does not belong to the attacker or does not exist at all).
fn fake_spend(network: [u8; 32], coin: [u8; 32]) -> Spend {
    let k = KeySet::new();
    let mut a = Spend {
        network,
        inputs: vec![Input { coin, key: k.id(), credential: None, sig: Signature(vec![]) }],
        outputs: vec![Output { to: KeySet::new().id(), tier: 0 }],
        reference: [0; 32],
    };
    a.inputs[0].sig = k.sign(&a.signed_bytes());
    a
}

/// S6 (high, poisoning gossip): fake spends with own throwaway keys end up in the
/// coin reconciliation in `learned`, without limit, and go on to every partner. Even
/// spends of a known coin with the wrong key (provably wrong) stay.
#[test]
fn s6_coin_reconciliation_fake_spends_without_limit() {
    let (w, g, mut a) = coin_mesh(1 << 20);
    let mut b = CoinVault::new(g.clone(), DeviceKind::Chip(w.clone_for_test()));
    let z = a.pay(8, &b.receiving_keys(1), [0; 32]).unwrap();
    b.accept(&z, false).unwrap();
    let real_coin = z.spend.coin_id(0);
    let before = b.reconcile_list().len();
    // Provably wrong: known coin, foreign key.
    let wrong: Vec<Spend> = (0..200).map(|_| fake_spend(g.network_id(), real_coin)).collect();
    b.reconcile_learn(&wrong).ok();
    assert_eq!(b.reconcile_list().len(), before, "provably wrong spends are passed on");
    // Unknown coins: store only a limited number.
    let unknown: Vec<Spend> = (0..3000).map(|i| fake_spend(g.network_id(), [(i % 251) as u8; 32].map(|x| x ^ (i / 251) as u8))).collect();
    b.reconcile_learn(&unknown).ok();
    assert!(b.reconcile_list().len() <= before + 1024, "learned grows without limit: {}", b.reconcile_list().len());
    // The real coin stays spendable.
    let mut c = CoinVault::new(g.clone(), DeviceKind::Chip(w.clone_for_test()));
    c.reconcile_learn(&b.reconcile_list()).ok();
    let z2 = b.pay(8, &c.receiving_keys(1), [0; 32]).unwrap();
    assert_eq!(c.accept(&z2, false), Ok(8));
}

// ---------- repelled (already before) ----------

/// Modify a receipt: swap amount, recipient, counter, network, reference, credential.
#[test]
fn repelled_modify_receipt() {
    let mut n = Mesh::chain(2, SUPPLY);
    let ben = n.account(1);
    n.nodes[0].transfer(ben, 10, Delivery::Manual).unwrap();
    let q = n.nodes[0].to_carry.pop().unwrap();
    let mut variants = vec![];
    let mut v = q.clone();
    v.amount = 10_000;
    variants.push(v);
    let mut v = q.clone();
    v.amount = u128::MAX;
    variants.push(v);
    let mut v = q.clone();
    v.counter += 1;
    variants.push(v);
    let mut v = q.clone();
    v.network[0] ^= 1;
    variants.push(v);
    let mut v = q.clone();
    v.reference[0] ^= 1;
    variants.push(v);
    let mut v = q.clone();
    v.sig.0.truncate(10);
    variants.push(v);
    for v in variants {
        assert!(n.nodes[1].accept_receipt(v).is_err());
    }
    // Put the credential of another account next to it: the credential is signed (receipt v2,
    // review F4), so the signature breaks and the receipt is refused outright.
    let mut v = q.clone();
    v.credential = Some(Credential::issue(&n.root, ben));
    assert!(matches!(n.nodes[1].accept_receipt(v), Err(Error::Proof(_))));
    // Strip the credential: same, no downgrade to "wait for online check".
    let mut v = q.clone();
    v.credential = None;
    assert!(matches!(n.nodes[1].accept_receipt(v), Err(Error::Proof(_))));
    // Redirect recipient to the attacker: signature does not match.
    let mut v = q.clone();
    v.to = n.account(0);
    assert!(n.nodes[0].accept_receipt(v).is_err());
    assert_eq!(n.nodes[1].accept_receipt(q.clone()), Ok(10));
    assert!(matches!(n.nodes[1].accept_receipt(q), Err(Error::Replay(_))));
    assert_eq!(n.total(), SUPPLY);
}

/// Coins from nothing: genesis key, foreign genesis, forging the root, overflow.
#[test]
fn repelled_money_from_nothing() {
    let mut n = Mesh::chain(2, SUPPLY);
    let ben = n.account(1);
    // A second receipt of the genesis issuer (number 1) with the same signature does not work.
    let mut v = n.genesis.allocation[0].clone();
    v.to = ben;
    v.counter = 1;
    assert!(n.nodes[1].accept_receipt(v).is_err());
    // Own genesis with the same root: another network.
    let g2 = Genesis::create("BYTE-simulation", vec![n.root.id()], &[(ben, SUPPLY)]).unwrap();
    assert!(matches!(n.nodes[1].accept_receipt(g2.allocation[0].clone()), Err(Error::Proof(_))));
    // Self-issued credential (own root, not in the genesis).
    let k = KeySet::new();
    let wrong_root = KeySet::new();
    let q = Receipt::sign(&k, n.genesis.network_id(), Some(Credential::issue(&wrong_root, k.id())), ben, 1000, 0, [0; 32]).unwrap();
    assert!(matches!(n.nodes[1].accept_receipt(q.clone()), Err(Error::Offline(_))));
    n.nodes[1].set_online(true);
    assert!(n.nodes[1].accept_receipt(q).is_err());
    assert_eq!(n.nodes[1].balance(), 0);
    // Overflow at the recipient: u128::MAX receipt without cover never gets through.
    let q = Receipt::sign(&k, n.genesis.network_id(), None, ben, u128::MAX, 1, [0; 32]).unwrap();
    assert!(n.nodes[1].accept_receipt(q).is_err());
    assert_eq!(n.total(), SUPPLY);
}

/// Invoice: collect twice, too high, new number for the same debt, overflow.
#[test]
fn repelled_invoice_twice_or_too_high() {
    let mut n = Mesh::chain(3, SUPPLY);
    n.nodes[1].set_price(2);
    n.nodes[1].settings.invoice_from = u128::MAX; // invoice by hand
    n.run();
    let route = n.ids(&[1, 2]);
    n.nodes[0].send_data(&route, &byte_core::node::Content::Text("hello".into()), 10).unwrap();
    n.run();
    let debt = n.nodes[0].to_pay[&n.id(1)];
    assert!(debt > 0);
    let (anna_id, ben_account) = (n.id(0), n.account(1));
    let before = n.nodes[0].balance();
    // Too high and overflow: refused, nothing paid.
    for amount in [debt + 1, u128::MAX] {
        n.nodes[1].send_to(&anna_id, &Message::Invoice { amount, account: ben_account, reference: [9; 32] }).unwrap();
        n.run();
    }
    assert_eq!(n.nodes[0].balance(), before);
    // Correct: paid once. Same number and a new number afterwards: refused.
    n.nodes[1].send_to(&anna_id, &Message::Invoice { amount: debt, account: ben_account, reference: [1; 32] }).unwrap();
    n.run();
    assert_eq!(n.nodes[0].balance(), before - debt);
    for reference in [[1; 32], [2; 32]] {
        n.nodes[1].send_to(&anna_id, &Message::Invoice { amount: debt, account: ben_account, reference }).unwrap();
        n.run();
    }
    assert_eq!(n.nodes[0].balance(), before - debt);
    assert_eq!(n.total(), SUPPLY);
}

/// Promise too high, overflow in price times bytes, forged bytes at the predecessor.
#[test]
fn repelled_overflow_in_prices() {
    let mut n = Mesh::chain(3, SUPPLY);
    n.nodes[1].set_price(u128::MAX);
    n.run();
    let route = n.ids(&[1, 2]);
    assert!(n.nodes[0].route_price(&route).is_ok());
    // Cost = bytes x u128::MAX: overflow is detected, nothing sent, nothing owed.
    assert!(n.nodes[0].send_data(&route, &byte_core::node::Content::Text("x".into()), u128::MAX).is_err());
    assert!(n.nodes[0].to_pay.values().all(|b| *b == 0));
    assert_eq!(n.total(), SUPPLY);
}

/// Replay of old receipts after restart of the recipient (vault backup) and via
/// collector, gossip and direct route at the same time: credited exactly once.
#[test]
fn repelled_replay_over_all_routes() {
    let mut n = Mesh::chain(3, SUPPLY);
    let s = n.add_collector(1);
    n.connect(s, 1);
    n.run();
    let (ben, ben_id) = (n.account(1), n.id(1));
    n.nodes[0].transfer(ben, 70, Delivery::Manual).unwrap();
    let q = n.nodes[0].to_carry.pop().unwrap();
    assert_eq!(n.nodes[s].accept_receipt(q.clone()), Ok(70));
    for _ in 0..3 {
        n.nodes[0].send_to(&ben_id, &Message::Receipt(q.clone())).unwrap();
        n.nodes[2].send_to(&ben_id, &Message::Redeemed(vec![q.clone()])).unwrap();
        n.nodes[2].send_to(&ben_id, &Message::Receipt(q.clone())).unwrap();
    }
    n.run();
    for q2 in n.nodes[s].hand_over_collection() {
        let _ = n.nodes[1].accept_receipt(q2);
    }
    assert_eq!(n.nodes[1].balance(), 70);
    assert_eq!(n.total(), SUPPLY + 0 - 0);
}

/// Race at the same recipient: two versions of the same number (copied vault)
/// arrive at the same time over two routes. Only one counts.
#[test]
fn repelled_race_at_the_same_recipient() {
    let mut n = Mesh::chain(3, SUPPLY);
    let ben_id = n.id(1);
    let ben = n.account(1);
    let Wallet::Vault(_) = &n.nodes[0].wallet else { panic!() };
    // Copy of the vault: same number, different amount.
    let k = KeySet::new();
    let mut t = SoftwareVault::new(k.clone_for_test(), Credential::issue(&n.root, k.id()), n.genesis.clone()).unwrap();
    n.nodes[0].transfer(k.id(), 100, Delivery::Manual).unwrap();
    t.accept(&n.nodes[0].to_carry.pop().unwrap(), false).unwrap();
    let mut copy = t.copy_for_test();
    let q1 = t.pay(ben, 100, [0; 32]).unwrap();
    let q2 = copy.pay(ben, 99, [0; 32]).unwrap();
    n.nodes[0].send_to(&ben_id, &Message::Receipt(q1)).unwrap();
    n.nodes[2].send_to(&ben_id, &Message::Receipt(q2)).unwrap();
    n.run();
    assert_eq!(n.nodes[1].balance(), 100);
}

// ---------- residual risks (open in principle) ----------

/// R1 (critical, account vault only): With a leaked attestation root (keybox) an
/// attacker issues a "chip" credential for a software key and signs
/// arbitrarily high receipts without a balance. Everyone accepts them offline: money from nothing.
/// The coin vault prevents that (provenance up to the genesis, R2). The node still uses the
/// account vault.
#[test]
fn residual_risk_r1_leaked_keybox_creates_money_in_the_account_model() {
    let mut n = Mesh::chain(2, SUPPLY);
    let k = KeySet::new();
    let leaked = Credential::issue(&n.root, k.id());
    let q = Receipt::sign(&k, n.genesis.network_id(), Some(leaked), n.account(1), 5 * SUPPLY, 0, [0; 32]).unwrap();
    assert_eq!(n.nodes[1].accept_receipt(q), Ok(5 * SUPPLY));
    assert_eq!(n.total(), 6 * SUPPLY, "supply invariant broken in the account model with a leaked root");
}

/// R2: In the coin model a leaked root creates no money: every coin needs a
/// provenance up to the genesis. It can only spend its own coins twice (gossip proves it).
#[test]
fn residual_risk_r2_coin_model_keybox_does_not_create_money() {
    let (w, g, _a) = coin_mesh(1000);
    let mut victim = CoinVault::new(g.clone(), DeviceKind::Chip(w.clone_for_test()));
    let target = victim.receiving_keys(1)[0];
    let k = KeySet::new();
    let mut a = Spend {
        network: g.network_id(),
        inputs: vec![Input {
            coin: [7; 32],
            key: k.id(),
            credential: Some(byte_core::coins::OneShotCredential::issue(&w, k.id(), true)),
            sig: Signature(vec![]),
        }],
        outputs: vec![Output { to: target, tier: 9 }],
        reference: [0; 32],
    };
    a.inputs[0].sig = k.sign(&a.signed_bytes());
    let z = byte_core::coins::Payment { spend: a, proof: vec![] };
    assert!(matches!(victim.accept(&z, true), Err(Error::Proof(_))));
    assert_eq!(victim.balance(), 0);
    let _ = keys_needed(1);
}

/// R3 (high, in principle): Without a chip someone pays two recipients at the same time who are
/// online before their lists meet (race, network islands, eclipse). Both accept.
/// Size: at most the payer's real balance per simultaneous victim.
#[test]
fn residual_risk_r3_without_chip_race_before_the_gossip() {
    let mut n = Mesh::chain(3, SUPPLY);
    let (f, k) = node_without_chip(&mut n, 1);
    let fk = n.account(f);
    n.nodes[0].transfer(fk, 300, Delivery::Manual).unwrap();
    let q = n.nodes[0].to_carry.pop().unwrap();
    n.nodes[f].accept_receipt(q.clone()).unwrap();
    // Both victims already know the income (gossip), but not yet the spending.
    for i in [0usize, 2] {
        let id = n.id(i);
        n.nodes[1].send_to(&id, &Message::Redeemed(vec![q.clone()])).unwrap();
    }
    n.run();
    let network = n.genesis.network_id();
    let to0 = Receipt::sign(&k, network, None, n.account(0), 300, 0, [0; 32]).unwrap();
    let to2 = Receipt::sign(&k, network, None, n.account(2), 300, 1, [0; 32]).unwrap();
    n.nodes[0].set_online(true);
    n.nodes[2].set_online(true);
    assert_eq!(n.nodes[0].accept_receipt(to0), Ok(300));
    assert_eq!(n.nodes[2].accept_receipt(to2), Ok(300));
    // At the next reconciliation it is noticed (the second entry is uncovered); it cannot be
    // undone without consensus.
    n.announce();
    assert!(n.total() > SUPPLY);
}

/// R4 (low, in principle): A relayer collects without relaying. The sender
/// has no proof of delivery. Size: price x bytes per packet, limited by changing the route.
#[test]
fn residual_risk_r4_collecting_without_relaying() {
    let mut n = Mesh::chain(3, SUPPLY);
    n.nodes[1].set_price(5);
    n.run();
    let route = n.ids(&[1, 2]);
    // Ben relays into the void (connection to Cleo silently severed).
    n.ether.borrow_mut().sever("mem:1", "mem:2");
    n.nodes[0].send_data(&route, &byte_core::node::Content::Text("lost".into()), 5).unwrap();
    n.run();
    n.settle();
    assert!(n.nodes[2].inbox.is_empty());
    assert!(n.nodes[1].balance() > 0, "Ben has collected");
    assert_eq!(n.total(), SUPPLY);
}

/// Load: 300 nodes in a chain, 300 payments with gossip; measures time, list length, size.
#[test]
fn load_300_nodes_300_payments() {
    let t = Instant::now();
    let mut n = Mesh::chain(300, 300 * 1000);
    let setup = t.elapsed().as_secs_f64();
    let t = Instant::now();
    for i in 1..300 {
        let to = n.account(i);
        let id = n.id(1);
        n.nodes[0].transfer(to, 1000, if i == 1 { Delivery::Neighbor { id } } else { Delivery::Manual }).unwrap();
    }
    let manual: Vec<Receipt> = std::mem::take(&mut n.nodes[0].to_carry);
    for q in manual {
        let i = (0..300).find(|i| n.account(*i) == q.to).unwrap();
        n.nodes[i].accept_receipt(q).unwrap();
    }
    for _ in 0..3 {
        n.announce();
    }
    let gossip = t.elapsed().as_secs_f64();
    let lengths: Vec<usize> = n.nodes.iter().map(|k| k.redeemed().len()).collect();
    let bytes: usize = n.ether.borrow().capture.iter().map(|(_, _, r)| r.len()).sum();
    println!(
        "MEASUREMENT load 300 nodes: setup {setup:.2} s, 299 payments + 3 gossip rounds {gossip:.2} s, list min {} max {}, wire total {:.1} MB",
        lengths.iter().min().unwrap(),
        lengths.iter().max().unwrap(),
        bytes as f64 / 1e6
    );
    assert_eq!(n.total(), 300 * 1000);
}

/// S8 (medium, abort in the middle of a payment): A receipt over a route is debited at the payer.
/// If a relayer refuses (too much unpaid, no neighbor, price), it gets lost: the node keeps
/// no copy, the recipient gets nothing, the supply shrinks.
#[test]
fn s8_route_aborts_receipt_lost() {
    let mut n = Mesh::chain(3, SUPPLY);
    let (cleo, route) = (n.account(2), n.ids(&[1, 2]));
    // Ben no longer knows Cleo as a neighbor: he refuses to relay.
    n.ether.borrow_mut().sever("mem:1", "mem:2");
    n.nodes[1].settings.max_unpaid = 0;
    n.nodes[1].set_price(1);
    n.run();
    let q = n.nodes[0].transfer(cleo, 400, Delivery::Route { route, budget_per_byte: 10 }).unwrap();
    n.run();
    assert_eq!(n.nodes[2].balance(), 0);
    let open: u128 = n.nodes[0].in_transit().iter().map(|q| q.amount).sum();
    assert_eq!(n.total() + open, SUPPLY, "debited receipt is nowhere any more");
    // It can be resubmitted another way; once Cleo's list shows it, it is done.
    n.ether.borrow_mut().reconnect("mem:1", "mem:2");
    assert_eq!(n.nodes[2].accept_receipt(q), Ok(400));
    for _ in 0..3 {
        n.announce();
    }
    assert!(n.nodes[0].in_transit().is_empty());
    assert_eq!(n.total(), SUPPLY);
}

/// S8b: The same with direct delivery: the neighbor refuses (e.g. not its account, because the
/// app chose the wrong neighbor). Without a copy at the payer the money would be gone.
#[test]
fn s8b_neighbor_refuses_receipt_stays_with_the_payer() {
    let mut n = Mesh::chain(3, SUPPLY);
    let (cleo, ben_id) = (n.account(2), n.id(1));
    let q = n.nodes[0].transfer(cleo, 869, Delivery::Neighbor { id: ben_id }).unwrap();
    n.run();
    let open: u128 = n.nodes[0].in_transit().iter().map(|q| q.amount).sum();
    assert_eq!(n.total() + open, SUPPLY, "refused receipt is nowhere any more");
    assert_eq!(n.nodes[2].accept_receipt(q), Ok(869));
    for _ in 0..3 {
        n.announce();
    }
    assert!(n.nodes[0].in_transit().is_empty());
}
