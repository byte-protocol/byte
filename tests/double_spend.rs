//! Test cases from the draft (v0.8 section 3, v0.7 section 6), transferred to
//! the single rule (chip offline, otherwise online against the redeemed lists). All with
//! 5 to 7 nodes in memory.

use byte_core::balance::{Credential, Receipt};
use byte_core::crypto::KeySet;
use byte_core::node::{Content, Delivery, Message, Wallet};
use byte_core::sim::Mesh;
use byte_core::vault::{SoftwareVault, Vault};
use byte_core::Error;

const SUPPLY: u128 = 1_000_000;

fn receipt_from_anna(n: &mut Mesh, to: byte_core::balance::AccountId, amount: u128) -> Receipt {
    n.nodes[0].transfer(to, amount, Delivery::Manual).unwrap();
    n.nodes[0].to_carry.pop().unwrap()
}

fn new_vault(n: &Mesh) -> SoftwareVault {
    let k = KeySet::new();
    let a = Credential::issue(&n.root, k.id());
    SoftwareVault::new(k, a, n.genesis.clone()).unwrap()
}

#[test]
fn spending_the_same_balance_twice_is_impossible() {
    let mut n = Mesh::chain(5, SUPPLY);
    let (ben, cleo) = (n.account(1), n.account(2));
    // Anna gives everything to Ben; after that her vault has nothing left for Cleo.
    let target_id = n.id(1);
    n.nodes[0].transfer(ben, SUPPLY, Delivery::Neighbor { id: target_id }).unwrap();
    let second = n.nodes[0].transfer(cleo, SUPPLY, Delivery::Manual);
    assert!(matches!(second, Err(Error::Rule(_))));
    n.run();
    assert_eq!(n.nodes[1].balance(), SUPPLY);
    assert_eq!(n.nodes[2].balance(), 0);
    assert_eq!(n.total(), SUPPLY);
}

#[test]
fn submitting_the_same_receipt_twice_gains_nothing() {
    let mut n = Mesh::chain(5, SUPPLY);
    let ben = n.account(1);
    let q = receipt_from_anna(&mut n, ben, 400);
    assert_eq!(n.nodes[1].accept_receipt(q.clone()).unwrap(), 400);
    assert!(matches!(n.nodes[1].accept_receipt(q.clone()), Err(Error::Replay(_))));
    // Sent again over the network: refused.
    let target_id = n.id(1);
    n.nodes[0].send_to(&target_id, &Message::Receipt(q)).unwrap();
    n.run();
    assert_eq!(n.nodes[1].balance(), 400);
    assert!(n.nodes[1].journal.iter().any(|z| z.contains("already redeemed")), "{:?}", n.nodes[1].journal);
    assert_eq!(n.total(), SUPPLY);
}

#[test]
fn negative_balance_is_impossible() {
    let mut n = Mesh::chain(5, SUPPLY);
    let ben = n.account(1);
    let anna = n.account(0);
    assert!(n.nodes[1].transfer(anna, 1, Delivery::Manual).is_err());
    assert!(n.nodes[0].transfer(ben, SUPPLY + 1, Delivery::Manual).is_err());
    assert_eq!(n.nodes[0].balance(), SUPPLY);
    assert_eq!(n.nodes[1].balance(), 0);
}

#[test]
fn creating_new_byte_is_impossible() {
    let mut n = Mesh::chain(5, SUPPLY);
    let ben = n.account(1);
    let q = receipt_from_anna(&mut n, ben, 10);
    // Amount in the receipt increased.
    let mut more = q.clone();
    more.amount = 10_000;
    assert!(n.nodes[1].accept_receipt(more).is_err());
    // Self-made key without a real chip: waits, and is uncovered even online.
    let forged_key = KeySet::new();
    let forged = Receipt::sign(&forged_key, n.genesis.network_id(), None, ben, 10_000, 0, [0; 32]).unwrap();
    assert!(matches!(n.nodes[1].accept_receipt(forged), Err(Error::Offline(_))));
    n.nodes[1].set_online(true);
    assert_eq!(n.nodes[1].balance(), 0);
    // Credential from a foreign root (forged "chip").
    let foreign_root = KeySet::new();
    let forged2 = Receipt::sign(
        &forged_key,
        n.genesis.network_id(),
        Some(Credential::issue(&foreign_root, forged_key.id())),
        ben,
        10_000,
        0,
        [0; 32],
    )
    .unwrap();
    assert!(n.nodes[1].accept_receipt(forged2).is_err());
    // Redeem the genesis allocation a second time.
    let g = n.genesis.allocation[0].clone();
    assert!(n.nodes[0].accept_receipt(g).is_err());
    n.nodes[1].accept_receipt(q).unwrap();
    assert_eq!(n.total(), SUPPLY);
}

#[test]
fn redirecting_a_receipt_or_one_from_another_network_is_impossible() {
    let mut n = Mesh::chain(5, SUPPLY);
    let ben = n.account(1);
    let q = receipt_from_anna(&mut n, ben, 50);
    // Cleo tries to redeem Ben's receipt.
    assert!(n.nodes[2].accept_receipt(q.clone()).is_err());
    let mut redirected = q.clone();
    redirected.to = n.account(2);
    assert!(n.nodes[2].accept_receipt(redirected).is_err());
    // Same receipt in a second network.
    let mut n2 = Mesh::chain(2, SUPPLY);
    assert!(n2.nodes[1].accept_receipt(q).is_err());
}

#[test]
fn restart_of_the_recipient_does_not_accept_an_old_receipt_again() {
    let mut n = Mesh::chain(5, SUPPLY);
    let mut t = new_vault(&n);
    let q = receipt_from_anna(&mut n, t.account(), 300);
    t.accept(&q, false).unwrap();
    // "Restart": load state from persistent storage.
    let saved = t.backup();
    t.restore(saved);
    assert!(matches!(t.accept(&q, false), Err(Error::Replay(_))));
    assert_eq!(t.balance(), 300);
}

#[test]
fn restoring_an_old_backup_fails_because_of_the_lists() {
    let mut n = Mesh::chain(5, SUPPLY);
    // Felix has a software vault (plays a chip) with 1000 BYTE and is attached to Ben.
    let mut t = new_vault(&n);
    let q = receipt_from_anna(&mut n, t.account(), 1000);
    t.accept(&q, false).unwrap();
    let backup = t.copy_for_test(); // backup before the payment
    let backup2 = t.copy_for_test();
    let felix = n.add_node(Wallet::Vault(Box::new(t)));
    n.connect(felix, 1);
    n.run();
    let ben = n.account(1);
    let ben_id = n.id(1);
    let q1 = n.nodes[felix].transfer(ben, 1000, Delivery::Neighbor { id: ben_id }).unwrap();
    n.run();
    assert_eq!(n.nodes[1].balance(), 1000);
    // Felix restores the old backup and pays Ben again with the same number.
    n.nodes[felix].wallet = Wallet::Vault(Box::new(backup));
    n.nodes[felix].transfer(ben, 999, Delivery::Neighbor { id: ben_id }).unwrap();
    n.run();
    assert_eq!(n.nodes[1].balance(), 1000, "Ben must not be credited twice");
    // After an offer round the whole network knows Ben's redemption (gossip) ...
    n.announce();
    n.announce();
    for i in 0..5 {
        assert!(n.nodes[i].redeemed().iter().any(|e| e.hash() == q1.hash()), "node {i}");
    }
    // ... and Eva, far from Ben, also refuses the same number, even though she is offline.
    n.nodes[felix].wallet = Wallet::Vault(Box::new(backup2));
    let eva = n.account(4);
    n.nodes[felix].transfer(eva, 500, Delivery::Manual).unwrap();
    let q3 = n.nodes[felix].to_carry.pop().unwrap();
    assert!(matches!(n.nodes[4].accept_receipt(q3), Err(Error::DoubleSpend(_))));
    assert_eq!(n.nodes[4].balance(), 0);
}

#[test]
fn key_on_two_devices_honest_limit_and_reconciliation() {
    let mut n = Mesh::chain(5, SUPPLY);
    let mut t = new_vault(&n);
    let q = receipt_from_anna(&mut n, t.account(), 1000);
    t.accept(&q, false).unwrap();
    let copy = t.copy_for_test();
    let g1 = n.add_node(Wallet::Vault(Box::new(t)));
    let g2 = n.add_node(Wallet::Vault(Box::new(copy)));
    n.connect(g1, 1); // device 1 is attached to Ben
    n.connect(g2, 3); // device 2 is attached to Dario
    n.run();
    let (ben, dario) = (n.account(1), n.account(3));
    let (ben_id, dario_id) = (n.id(1), n.id(3));
    let q1 = n.nodes[g1].transfer(ben, 1000, Delivery::Neighbor { id: ben_id }).unwrap();
    let q2 = n.nodes[g2].transfer(dario, 1000, Delivery::Neighbor { id: dario_id }).unwrap();
    n.run();
    assert_eq!(q1.key(), q2.key());
    // Honest limit: the software vault only plays a chip and can be copied;
    // both recipients accept offline. A real chip would never have signed the second one.
    assert_eq!(n.nodes[1].balance(), 1000);
    assert_eq!(n.nodes[3].balance(), 1000);
    // After that the lists travel; every node keeps the version it heard first, nobody
    // accepts the number a third time. Nobody is locked out.
    n.announce();
    n.announce();
    for i in 0..5 {
        let k = &n.nodes[i];
        assert_eq!(k.redeemed().iter().filter(|e| e.key() == q1.key()).count(), 1, "node {i}");
        assert!(matches!(n.nodes[i].accept_receipt(q1.clone()), Err(_)));
    }
    // Both devices have nothing left.
    let eva = n.account(4);
    assert!(n.nodes[g1].transfer(eva, 1, Delivery::Manual).is_err());
    assert!(n.nodes[g2].transfer(eva, 1, Delivery::Manual).is_err());
}

#[test]
fn free_relaying_books_nothing_and_billing_afterwards_is_impossible() {
    let mut n = Mesh::chain(5, SUPPLY);
    let route = n.ids(&[1, 2, 3, 4]);
    let cost = n.nodes[0].send_data(&route, &Content::Text("free".into()), 0).unwrap();
    n.run();
    n.settle();
    assert_eq!(cost, 0);
    assert_eq!(n.nodes[4].inbox, vec!["free".to_string()]);
    for i in 1..5 {
        assert_eq!(n.nodes[i].balance(), 0);
    }
    // Ben sends Anna an invoice afterwards for the free relaying.
    let ben_account = n.account(1);
    let target_id = n.id(0);
    n.nodes[1].send_to(&target_id, &Message::Invoice { amount: 500, account: ben_account, reference: [1; 32] }).unwrap();
    n.run();
    assert_eq!(n.nodes[0].balance(), SUPPLY);
    assert!(n.nodes[0].journal.iter().any(|z| z.contains("higher than my own count")));
}

#[test]
fn repeating_an_invoice_is_paid_only_once() {
    let mut n = Mesh::chain(5, SUPPLY);
    n.nodes[1].set_price(3);
    n.run();
    n.nodes[1].settings.invoice_from = u128::MAX; // Ben bills by hand
    let route = n.ids(&[1, 2]);
    let cost = n.nodes[0].send_data(&route, &Content::Text("x".into()), 3).unwrap();
    n.run();
    assert!(cost > 0);
    let target_id = n.id(0);
    n.nodes[1].issue_invoice(target_id).unwrap();
    let reference = *n.nodes[1].open_invoices.keys().next().unwrap();
    n.run();
    assert!(n.nodes[1].open_invoices.is_empty(), "paid");
    assert_eq!(n.nodes[1].balance(), cost);
    // Send the same invoice again (replay).
    let ben_account = n.account(1);
    let target_id = n.id(0);
    n.nodes[1].send_to(&target_id, &Message::Invoice { amount: cost, account: ben_account, reference }).unwrap();
    n.run();
    assert!(n.nodes[0].journal.iter().any(|z| z.contains("already paid")));
    // Same amount with a new number: higher than Anna's remaining debt (0).
    let target_id = n.id(0);
    n.nodes[1].send_to(&target_id, &Message::Invoice { amount: cost, account: ben_account, reference: [5; 32] }).unwrap();
    n.run();
    assert_eq!(n.nodes[1].balance(), cost);
    assert_eq!(n.total(), SUPPLY);
}

#[test]
fn usurious_price_is_allowed_but_visible_and_refusable() {
    let mut n = Mesh::chain(5, SUPPLY);
    n.nodes[2].set_price(1_000_000_000);
    n.run();
    let route = n.ids(&[1, 2, 3]);
    assert_eq!(n.nodes[0].route_price(&route).unwrap(), 1_000_000_000);
    let r = n.nodes[0].send_data(&route, &Content::Text("x".into()), 10);
    assert!(r.unwrap_err().to_string().contains("budget"));
    // With enough budget, but without enough balance: no credit.
    let r = n.nodes[0].send_data(&route, &Content::Text("x".into()), u128::MAX);
    assert!(r.unwrap_err().to_string().contains("no negative balance"));
    n.run();
    assert_eq!(n.nodes[3].inbox.len(), 0);
}

#[test]
fn fake_nodes_create_no_new_byte() {
    let mut n = Mesh::chain(5, SUPPLY);
    let s1 = n.add_node(Wallet::Vault(Box::new(new_vault(&n))));
    let s2 = n.add_node(Wallet::Vault(Box::new(new_vault(&n))));
    n.connect(s1, s2);
    n.connect(s1, 0);
    n.run();
    n.announce();
    n.nodes[s2].set_price(1000);
    n.run();
    let k1 = n.account(s1);
    let s1_id = n.id(s1);
    n.nodes[0].transfer(k1, 100, Delivery::Neighbor { id: s1_id }).unwrap();
    n.run();
    // S1 sends S2 a lot of traffic back and forth: S2 earns only what S1 has.
    for _ in 0..20 {
        let target = n.ids(&[s2]);
        let _ = n.nodes[s1].send_data(&target, &Content::Text("junk".into()), u128::MAX);
        n.run();
    }
    n.settle();
    assert_eq!(n.nodes[s1].balance() + n.nodes[s2].balance(), 100);
    assert_eq!(n.total(), SUPPLY);
}

#[test]
fn underpaid_onion_is_not_relayed() {
    use byte_core::relay::{build_onion, Hop};
    let mut n = Mesh::chain(5, SUPPLY);
    n.nodes[1].set_price(5);
    n.run();
    let route: Vec<Hop> = [1usize, 2]
        .iter()
        .map(|i| Hop { profile: n.nodes[0].known[&n.id(*i)].profile.clone(), price: 0 })
        .collect();
    // Anna builds an onion that promises Ben 0 instead of 5.
    let (z, bytes) = build_onion(&route, br#"{"Text":"cheap"}"#).unwrap();
    let target_id = n.id(1);
    n.nodes[0].send_to(&target_id, &Message::Data { onion: hex::encode(z), price_per_byte: 0, bytes }).unwrap();
    n.run();
    assert!(n.nodes[2].inbox.is_empty());
    assert!(n.nodes[1].journal.iter().any(|z| z.contains("below my price")));
}

#[test]
fn replayed_link_frame_is_refused() {
    let mut n = Mesh::chain(5, SUPPLY);
    let ben = n.account(1);
    let ben_id = n.id(1);
    let before = n.ether.borrow().capture.len();
    n.nodes[0].transfer(ben, 77, Delivery::Neighbor { id: ben_id }).unwrap();
    n.run();
    assert_eq!(n.nodes[1].balance(), 77);
    // An attacker replays the captured frame.
    let (from, to, frame) = n.ether.borrow().capture[before].clone();
    {
        use byte_core::transport::{MemoryTransport, Transport};
        let mut evil = MemoryTransport::new(&n.ether, &from);
        evil.send(&to, frame).unwrap();
    }
    n.run();
    assert_eq!(n.nodes[1].balance(), 77);
    assert!(n.nodes[1].journal.iter().any(|z| z.contains("old frame")));
}

#[test]
fn collector_without_chip_cannot_spend_and_collects_only_for_its_owner() {
    let mut n = Mesh::chain(5, SUPPLY);
    let r = n.add_collector(2);
    n.connect(r, 0);
    n.run();
    let (cleo, ben) = (n.account(2), n.account(1));
    let r_id = n.id(r);
    n.nodes[0].transfer(cleo, 70, Delivery::Neighbor { id: r_id }).unwrap();
    n.nodes[0].transfer(ben, 5, Delivery::Neighbor { id: r_id }).unwrap();
    n.run();
    assert_eq!(n.nodes[r].balance(), 70);
    assert!(n.nodes[r].transfer(ben, 1, Delivery::Manual).is_err());
    // The receipt for Ben is not lost: Anna does not have it yet, but Ben could get it
    // from Anna again; the collector refused it.
    assert!(n.nodes[r].journal.iter().any(|z| z.contains("not for my owner")));
    for q in n.nodes[r].hand_over_collection() {
        n.nodes[2].accept_receipt(q).unwrap();
    }
    assert_eq!(n.nodes[2].balance(), 70);
}

#[test]
fn eavesdropper_sees_neither_content_nor_accounts() {
    let mut n = Mesh::chain(5, SUPPLY);
    n.nodes[2].set_price(1);
    n.run();
    // Ben relays into a paid hop and needs his own balance for that.
    let (ben, ben_id) = (n.account(1), n.id(1));
    n.nodes[0].transfer(ben, 50_000, Delivery::Neighbor { id: ben_id }).unwrap();
    n.run();
    let eva = n.account(4);
    let route = n.ids(&[1, 2, 3, 4]);
    n.nodes[0].send_data(&route, &Content::Text("SECRET-123".into()), 5).unwrap();
    n.nodes[0].transfer(eva, 4242, Delivery::Route { route, budget_per_byte: 5 }).unwrap();
    n.run();
    n.settle();
    assert_eq!(n.nodes[4].balance(), 4242);
    let ae = n.ether.borrow();
    let eva_json = serde_json::to_string(&eva).unwrap();
    let eva_raw = eva_json.trim_matches(|c| c == '[' || c == ']');
    let mut total_len = 0;
    for (_, _, r) in &ae.capture {
        let t = String::from_utf8_lossy(r);
        assert!(!t.contains("SECRET"));
        assert!(!t.contains(eva_raw));
        assert!(!r.windows(32).any(|w| w == eva.0));
        total_len += r.len();
    }
    assert!(total_len > 0);
}
