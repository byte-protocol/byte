//! Independent review of the acceptance rule "chip offline, otherwise online against the list"
//! (10.12.2026). Each test shows an attack; before the fix it fails.

use std::time::Instant;

use byte_core::balance::{Credential, Genesis, Receipt};
use byte_core::crypto::KeySet;
use byte_core::node::{Delivery, Message, Wallet, MAX_WAITING};
use byte_core::sim::Mesh;
use byte_core::transport::new_ether;
use byte_core::vault::SoftwareVault;
use byte_core::Error;

const SUPPLY: u128 = 1_000_000;

/// P1a: Whoever sees a chip receipt on the way (courier on the cash path, collector, payer)
/// reports it to the recipient beforehand as "redeemed". The recipient can then never
/// credit it: the money is debited at the payer and arrived nowhere.
#[test]
fn p1_receipt_announced_in_advance_destroys_money() {
    let mut n = Mesh::chain(3, SUPPLY);
    let (ben, ben_id) = (n.account(1), n.id(1));
    n.nodes[0].transfer(ben, 500, Delivery::Manual).unwrap();
    let q = n.nodes[0].to_carry.pop().unwrap();
    // Cleo carries the receipt to Ben, but reports it as redeemed beforehand.
    n.nodes[2].send_to(&ben_id, &Message::Redeemed(vec![q.clone()])).unwrap();
    n.run();
    let r = n.nodes[1].accept_receipt(q);
    assert!(r.is_ok(), "honest chip receipt refused: {r:?}");
    assert_eq!(n.nodes[1].balance(), 500);
    assert_eq!(n.total(), SUPPLY, "money destroyed");
}

/// P1b: The same without a chip: the receipt waits at the recipient; a neighbor reports it
/// as redeemed, afterwards it is discarded on going online as "already redeemed".
#[test]
fn p1_waiting_receipt_announced_in_advance_is_discarded() {
    let mut n = Mesh::chain(3, SUPPLY);
    let k = KeySet::new();
    let felix = n.add_node(Wallet::Vault(Box::new(SoftwareVault::without_chip(k, n.genesis.clone()))));
    let fk = n.account(felix);
    n.nodes[0].transfer(fk, 300, Delivery::Manual).unwrap();
    let q = n.nodes[0].to_carry.pop().unwrap();
    n.nodes[felix].accept_receipt(q.clone()).unwrap();
    // Felix's income is known at Ben (covered).
    let ben_id = n.id(1);
    n.nodes[2].send_to(&ben_id, &Message::Redeemed(vec![q])).unwrap();
    n.run();
    let ben = n.account(1);
    n.nodes[felix].transfer(ben, 100, Delivery::Manual).unwrap();
    let q2 = n.nodes[felix].to_carry.pop().unwrap();
    assert!(matches!(n.nodes[1].accept_receipt(q2.clone()), Err(Error::Offline(_))));
    // Whoever knows q2 reports it as redeemed before Ben's online check.
    n.nodes[2].send_to(&ben_id, &Message::Redeemed(vec![q2])).unwrap();
    n.run();
    n.nodes[1].set_online(true);
    assert_eq!(n.nodes[1].balance(), 100, "waiting receipt destroyed");
}

/// P1c: The genesis allocation is public. Any neighbor reports it to a
/// start account that has not redeemed yet as redeemed: the starting balance is gone.
#[test]
fn p1_public_genesis_locks_the_start_account() {
    let root = KeySet::new();
    let (k0, k1) = (KeySet::new(), KeySet::new());
    let genesis = Genesis::create("p", vec![root.id()], &[(k0.id(), 100), (k1.id(), 200)]).unwrap();
    let mut n = Mesh { ether: new_ether(), nodes: vec![], genesis: genesis.clone(), root };
    for k in [k0, k1] {
        let aw = Credential::issue(&n.root, k.id());
        let t = SoftwareVault::new(k, aw, genesis.clone()).unwrap();
        n.add_node(Wallet::Vault(Box::new(t)));
    }
    n.connect(0, 1);
    n.run();
    let id1 = n.id(1);
    n.nodes[0].send_to(&id1, &Message::Redeemed(genesis.allocation.clone())).unwrap();
    n.run();
    let r = n.nodes[1].accept_receipt(genesis.allocation[1].clone());
    assert!(r.is_ok(), "genesis allocation locked: {r:?}");
    assert_eq!(n.nodes[1].balance(), 200);
}

/// P2: Throwaway receipts fill the waiting slot. After that the recipient no longer accepts even a
/// covered, honest receipt without a chip, even when online.
#[test]
fn p2_full_waiting_list_blocks_an_honest_payment_without_chip() {
    let mut n = Mesh::chain(3, SUPPLY);
    let k = KeySet::new();
    let felix = n.add_node(Wallet::Vault(Box::new(SoftwareVault::without_chip(k, n.genesis.clone()))));
    let fk = n.account(felix);
    n.nodes[0].transfer(fk, 300, Delivery::Manual).unwrap();
    let q = n.nodes[0].to_carry.pop().unwrap();
    n.nodes[felix].accept_receipt(q.clone()).unwrap();
    let (ben, ben_id) = (n.account(1), n.id(1));
    n.nodes[2].send_to(&ben_id, &Message::Redeemed(vec![q])).unwrap();
    n.run();
    // Flood: throwaway keys without cover, to Ben.
    let network = n.genesis.network_id();
    for _ in 0..MAX_WAITING {
        let m = Receipt::sign(&KeySet::new(), network, None, ben, 1, 0, [0; 32]).unwrap();
        let _ = n.nodes[1].accept_receipt(m);
    }
    assert_eq!(n.nodes[1].waiting.len(), MAX_WAITING);
    // Honest and covered, Ben offline: it must at least be allowed to wait.
    n.nodes[felix].transfer(ben, 100, Delivery::Manual).unwrap();
    let honest = n.nodes[felix].to_carry.pop().unwrap();
    let _ = n.nodes[1].accept_receipt(honest.clone());
    assert!(n.nodes[1].waiting.iter().any(|w| w.hash() == honest.hash()), "honest receipt must not wait");
    n.nodes[1].set_online(true);
    assert_eq!(n.nodes[1].balance(), 100);
    // Online and list flooded anew: a covered receipt is checked immediately.
    for _ in 0..MAX_WAITING {
        let m = Receipt::sign(&KeySet::new(), network, None, ben, 1, 0, [0; 32]).unwrap();
        let _ = n.nodes[1].accept_receipt(m);
    }
    n.nodes[felix].transfer(ben, 50, Delivery::Manual).unwrap();
    let honest2 = n.nodes[felix].to_carry.pop().unwrap();
    assert_eq!(n.nodes[1].accept_receipt(honest2), Ok(50), "online + covered must count immediately");
    assert_eq!(n.nodes[1].balance(), 150);
}

/// Gossip message with a chain Anna(chip) -> k0 -> k1 -> ... -> k(n), amount 1.
fn chain_message(n: &mut Mesh, length: usize, backwards: bool) -> Vec<Receipt> {
    let network = n.genesis.network_id();
    let ks: Vec<KeySet> = (0..=length).map(|_| KeySet::new()).collect();
    n.nodes[0].transfer(ks[0].id(), 1, Delivery::Manual).unwrap();
    let mut v = vec![n.nodes[0].to_carry.pop().unwrap()];
    for i in 0..length {
        v.push(Receipt::sign(&ks[i], network, None, ks[i + 1].id(), 1, 0, [0; 32]).unwrap());
    }
    if backwards {
        v.reverse();
    }
    v
}

fn measure(backwards: bool, length: usize) -> f64 {
    let mut n = Mesh::chain(3, SUPPLY);
    let v = chain_message(&mut n, length, backwards);
    let ben_id = n.id(1);
    n.nodes[2].send_to(&ben_id, &Message::Redeemed(v)).unwrap();
    let t = Instant::now();
    n.run();
    let s = t.elapsed().as_secs_f64();
    assert!(n.nodes[1].redeemed().len() >= length + 1, "chain not taken in completely");
    s
}

/// P3: Computing effort. With a stake of 1 BYTE an attacker builds a chain over throwaway
/// keys and sends it backwards. `receive_list` takes in only one entry per pass
/// and re-checks all remaining signatures every time and runs over the whole list
/// in `covered`: quadratic (at 4096 entries ~8 million checks).
#[test]
fn p3_backwards_chain_costs_quadratic() {
    let length = 150;
    let fwd = measure(false, length);
    let back = measure(true, length);
    let factor = back / fwd.max(1e-6);
    println!("MEASUREMENT chain {length}: forwards {fwd:.3} s, backwards {back:.3} s, factor {factor:.1}");
    assert!(factor < 5.0, "order of the entries makes the check {factor:.1}x more expensive");
}

/// Control for the fix: announced in advance does not mean credited twice, and
/// cycles without a stake (f1 -> f2 -> f1) are taken in in no order.
#[test]
fn p4_control_no_double_crediting_no_cycles() {
    let mut n = Mesh::chain(3, SUPPLY);
    let (ben, ben_id) = (n.account(1), n.id(1));
    n.nodes[0].transfer(ben, 500, Delivery::Manual).unwrap();
    let q = n.nodes[0].to_carry.pop().unwrap();
    n.nodes[2].send_to(&ben_id, &Message::Redeemed(vec![q.clone()])).unwrap();
    n.run();
    assert_eq!(n.nodes[1].accept_receipt(q.clone()), Ok(500));
    assert!(matches!(n.nodes[1].accept_receipt(q.clone()), Err(Error::Replay(_))));
    n.nodes[2].send_to(&ben_id, &Message::Receipt(q)).unwrap();
    n.run();
    n.nodes[1].set_online(true);
    assert_eq!(n.nodes[1].balance(), 500);
    assert_eq!(n.total(), SUPPLY);
    // Cycle without a stake, both orders, plus a payment to Ben out of it.
    let network = n.genesis.network_id();
    let (f1, f2) = (KeySet::new(), KeySet::new());
    let a = Receipt::sign(&f1, network, None, f2.id(), 10, 0, [0; 32]).unwrap();
    let b = Receipt::sign(&f2, network, None, f1.id(), 10, 0, [0; 32]).unwrap();
    let c = Receipt::sign(&f1, network, None, ben, 10, 1, [0; 32]).unwrap();
    let before = n.nodes[1].redeemed().len();
    for l in [vec![a.clone(), b.clone(), c.clone()], vec![c.clone(), b.clone(), a.clone()]] {
        n.nodes[2].send_to(&ben_id, &Message::Redeemed(l)).unwrap();
        n.run();
    }
    assert_eq!(n.nodes[1].redeemed().len(), before);
    assert!(matches!(n.nodes[1].accept_receipt(c), Err(Error::Offline(_))));
    assert_eq!(n.nodes[1].balance(), 500);
}
