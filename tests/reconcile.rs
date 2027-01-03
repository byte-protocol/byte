//! Single acceptance rule (owner decision, 10.12. 05:19): offline, a receipt counts only with the
//! signature of a confirmed hardware chip. Without a chip the recipient accepts it only
//! when it can check online against the lists of redeemed receipts. Devices
//! exchange the lists on every DISCOVER/OFFER/CONNECT (gossip), without nodes of their own.
//! Test ideas "first wins", "flood" and "measurement" from agent 20261210-051940-b0ec.

use byte_core::balance::{Credential, Receipt};
use byte_core::crypto::KeySet;
use byte_core::node::{Delivery, Message, Wallet, MAX_LIST, MAX_WAITING};
use byte_core::sim::Mesh;
use byte_core::vault::SoftwareVault;
use byte_core::Error;

const SUPPLY: u128 = 1_000_000;

/// Chain Anna-Ben-Cleo-Dario-Eva plus Felix with a phone without a chip next to Ben.
/// Anna (chip) pays Felix 500; Felix's node redeems it and knows that in its list.
fn mesh_with_felix() -> (Mesh, usize, KeySet) {
    let mut n = Mesh::chain(5, SUPPLY);
    let k = KeySet::new();
    let felix = n.add_node(Wallet::Vault(Box::new(SoftwareVault::without_chip(k.clone_for_test(), n.genesis.clone()))));
    n.connect(felix, 1);
    n.run();
    let (fk, fid) = (n.account(felix), n.id(felix));
    // Anna's receipt arrives via Ben (route), Felix accepts it offline: it has a chip.
    let route = n.ids(&[1]).into_iter().chain([fid]).collect();
    n.nodes[0].transfer(fk, 500, Delivery::Route { route, budget_per_byte: 0 }).unwrap();
    n.run();
    assert_eq!(n.nodes[felix].balance(), 500);
    // Next OFFER: Felix's redemption travels into the neighbors' lists.
    n.announce();
    (n, felix, k)
}

#[test]
fn chip_receipt_counts_offline_without_chip_only_online() {
    let (mut n, felix, _) = mesh_with_felix();
    let (ben, ben_id) = (n.account(1), n.id(1));
    assert!(!n.nodes[1].is_online());
    n.nodes[felix].transfer(ben, 200, Delivery::Neighbor { id: ben_id }).unwrap();
    n.run();
    // No warning window, no "at your own risk": the receipt simply waits.
    assert_eq!(n.nodes[1].balance(), 0);
    assert_eq!(n.nodes[1].waiting.len(), 1);
    assert!(n.nodes[1].journal.iter().any(|z| z.contains("waits for the online check")));
    // Online: Ben knows Felix's redemption (500 from Anna) from the list, so it is covered.
    n.nodes[1].set_online(true);
    assert_eq!(n.nodes[1].balance(), 200);
    assert!(n.nodes[1].waiting.is_empty());
    assert_eq!(n.total(), SUPPLY);
    // After that it is a perfectly normal balance: Ben passes it on with a chip, Cleo offline.
    let (cleo, cleo_id) = (n.account(2), n.id(2));
    n.nodes[1].transfer(cleo, 150, Delivery::Neighbor { id: cleo_id }).unwrap();
    n.run();
    assert_eq!(n.nodes[2].balance(), 150);
}

#[test]
fn without_chip_waits_until_the_list_covers_the_payer() {
    // Ben is already online but does not yet know Felix's income: the receipt waits
    // until the list arrives with the next OFFER.
    let mut n = Mesh::chain(3, SUPPLY);
    n.nodes[1].set_online(true);
    let k = KeySet::new();
    let felix = n.add_node(Wallet::Vault(Box::new(SoftwareVault::without_chip(k, n.genesis.clone()))));
    let fk = n.account(felix);
    n.nodes[0].transfer(fk, 300, Delivery::Manual).unwrap();
    let q = n.nodes[0].to_carry.pop().unwrap();
    n.nodes[felix].accept_receipt(q).unwrap();
    // Felix pays Ben "by bus", even before they have ever connected.
    let ben = n.account(1);
    n.nodes[felix].transfer(ben, 100, Delivery::Manual).unwrap();
    let q2 = n.nodes[felix].to_carry.pop().unwrap();
    assert!(matches!(n.nodes[1].accept_receipt(q2), Err(Error::Offline("not covered yet"))));
    assert_eq!(n.nodes[1].balance(), 0);
    // CONNECT: Felix's list comes along, the waiting receipt is accepted.
    n.connect(felix, 1);
    n.run();
    assert_eq!(n.nodes[1].balance(), 100);
}

#[test]
fn counterfeit_without_chip_is_never_accepted() {
    let mut n = Mesh::chain(3, SUPPLY);
    let ben = n.account(1);
    n.nodes[1].set_online(true);
    // A forger "pays" itself money via a second throwaway key
    // and circulates both receipts as "redeemed".
    let (f1, f2) = (KeySet::new(), KeySet::new());
    let network = n.genesis.network_id();
    let money = Receipt::sign(&f1, network, None, f2.id(), 10 * SUPPLY, 0, [0; 32]).unwrap();
    let to_ben = Receipt::sign(&f2, network, None, ben, 5 * SUPPLY, 0, [0; 32]).unwrap();
    let cleo_ben = n.id(1);
    n.nodes[2].send_to(&cleo_ben, &Message::Redeemed(vec![money.clone(), to_ben.clone()])).unwrap();
    n.run();
    assert!(n.nodes[1].redeemed().iter().all(|e| e.hash() != money.hash() && e.hash() != to_ben.hash()));
    assert!(matches!(n.nodes[1].accept_receipt(to_ben), Err(Error::Offline(_))));
    n.announce();
    assert_eq!(n.nodes[1].balance(), 0);
    assert_eq!(n.total(), SUPPLY);
}

#[test]
fn without_chip_overdrawn_or_double_is_refused() {
    let (mut n, felix, fk) = mesh_with_felix();
    let (ben, ben_id, eva) = (n.account(1), n.id(1), n.account(4));
    n.nodes[1].set_online(true);
    n.nodes[4].set_online(true);
    // Honest: Felix gives his 500 to Ben.
    let q1 = n.nodes[felix].transfer(ben, 500, Delivery::Neighbor { id: ben_id }).unwrap();
    n.run();
    n.announce();
    assert_eq!(n.nodes[1].balance(), 500);
    // Dishonest 1: new number, but no money left (signed past the vault).
    let network = n.genesis.network_id();
    let overdrawn = Receipt::sign(&fk, network, None, eva, 500, 1, [0; 32]).unwrap();
    // Dishonest 2: same number as to Ben, now to Eva (old backup).
    let double = Receipt::sign(&fk, network, None, eva, 400, q1.counter, [0; 32]).unwrap();
    // Eva is four hops from Ben; after the offer rounds the lists are there.
    n.announce();
    n.announce();
    n.announce();
    assert!(n.nodes[4].redeemed().iter().any(|e| e.hash() == q1.hash()));
    assert!(matches!(n.nodes[4].accept_receipt(overdrawn), Err(Error::Offline("not covered yet"))));
    assert!(matches!(n.nodes[4].accept_receipt(double), Err(Error::DoubleSpend(_))));
    n.announce();
    assert_eq!(n.nodes[4].balance(), 0);
    assert_eq!(n.total(), SUPPLY);
}

#[test]
fn first_wins_without_lock() {
    // Copied software vault (plays a chip): first redeemed at Ben, list spread,
    // then the copy pays the same number to Dario. Dario credits nothing.
    let mut n = Mesh::chain(5, SUPPLY);
    let k = KeySet::new();
    let mut t = SoftwareVault::new(k.clone_for_test(), Credential::issue(&n.root, k.id()), n.genesis.clone()).unwrap();
    n.nodes[0].transfer(byte_core::vault::Vault::account(&t), 1000, Delivery::Manual).unwrap();
    let q = n.nodes[0].to_carry.pop().unwrap();
    byte_core::vault::Vault::accept(&mut t, &q, false).unwrap();
    let copy = t.copy_for_test();
    let g1 = n.add_node(Wallet::Vault(Box::new(t)));
    let g2 = n.add_node(Wallet::Vault(Box::new(copy)));
    n.connect(g1, 1);
    n.connect(g2, 3);
    n.run();
    let (ben, dario, ben_id, dario_id) = (n.account(1), n.account(3), n.id(1), n.id(3));
    n.nodes[g1].transfer(ben, 1000, Delivery::Neighbor { id: ben_id }).unwrap();
    n.run();
    n.announce();
    n.announce();
    n.nodes[g2].transfer(dario, 1000, Delivery::Neighbor { id: dario_id }).unwrap();
    n.run();
    assert_eq!(n.nodes[1].balance(), 1000, "the first wins");
    assert_eq!(n.nodes[3].balance(), 0, "the second is never credited");
    assert!(n.nodes[3].journal.iter().any(|z| z.contains("already redeemed")));
}

#[test]
fn floods_stay_bounded() {
    let mut n = Mesh::chain(2, SUPPLY);
    let ben = n.account(1);
    let network = n.genesis.network_id();
    // Throwaway receipts without a chip to Ben: at most MAX_WAITING wait.
    for _ in 0..(MAX_WAITING + 200) {
        let q = Receipt::sign(&KeySet::new(), network, None, ben, 1, 0, [0; 32]).unwrap();
        let _ = n.nodes[1].accept_receipt(q);
    }
    assert_eq!(n.nodes[1].waiting.len(), MAX_WAITING);
    // List too long: rejected entirely. Uncovered junk: not taken in, not passed on.
    let before = n.nodes[1].redeemed().len();
    let junk: Vec<Receipt> = (0..50)
        .map(|_| Receipt::sign(&KeySet::new(), network, None, ben, 1, 0, [0; 32]).unwrap())
        .collect();
    let long = vec![junk[0].clone(); MAX_LIST + 1];
    let ben_id = n.id(1);
    n.nodes[0].send_to(&ben_id, &Message::Redeemed(long)).unwrap();
    n.nodes[0].send_to(&ben_id, &Message::Redeemed(junk)).unwrap();
    n.run();
    assert_eq!(n.nodes[1].redeemed().len(), before);
    assert!(n.nodes[1].journal.iter().any(|z| z.contains("too long")));
}

#[test]
fn lists_spread_with_the_offers() {
    // Measurement for the docs: how many offer rounds until everyone knows everything.
    let mut n = Mesh::chain(5, SUPPLY);
    for i in 0..20u128 {
        let target = (i % 4 + 1) as usize;
        let (k, id) = (n.account(target), n.id(1));
        let z = if target == 1 {
            Delivery::Neighbor { id }
        } else {
            Delivery::Route { route: n.ids(&(1..=target).collect::<Vec<_>>()), budget_per_byte: 0 }
        };
        n.nodes[0].transfer(k, 100 + i, z).unwrap();
        n.run();
    }
    let mut rounds = 0;
    while n.nodes.iter().any(|k| k.redeemed().len() < 21) {
        n.announce();
        rounds += 1;
        assert!(rounds <= 4, "at most as many rounds as hops");
    }
    let json = serde_json::to_vec(&Message::Redeemed(n.nodes[4].redeemed().to_vec())).unwrap().len();
    println!("MEASUREMENT rounds until everyone knows everything: {rounds}, entries at Eva: 21, JSON {json} bytes");
    assert_eq!(n.nodes[4].redeemed().len(), 21, "genesis + 20 payments, known everywhere");
}
