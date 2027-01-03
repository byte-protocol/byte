//! Attacks from the independent security review (10.12.2026, findings F3 to F8).
//! Each test checks that the attack fails after the fix. F1, F2 and N3
//! concerned the double-spend proof, which was dropped from the core with the owner's decision 05:19.

use byte_core::balance::{Credential, Genesis};
use byte_core::crypto::{seal, KeySet};
use byte_core::link::Link;
use byte_core::node::{Content, Message, Wallet, Delivery, MAX_HANDSHAKES};
use byte_core::relay::{build_onion, envelope_encode, Hop, Layer};
use byte_core::sim::Mesh;
use byte_core::transport::{MemoryTransport, Transport};
use byte_core::vault::{SoftwareVault, Vault};
use byte_core::Error;

const SUPPLY: u128 = 1_000_000;

fn new_vault(n: &Mesh) -> SoftwareVault {
    let k = KeySet::new();
    SoftwareVault::new(k.clone_for_test(), Credential::issue(&n.root, k.id()), n.genesis.clone()).unwrap()
}

fn profile(n: &Mesh, from: usize, target: usize) -> byte_core::crypto::Profile {
    n.nodes[from].known.get(&n.id(target)).expect("offer known").profile.clone()
}

/// F3: Honest payments of the same chip in two networks do not interfere.
#[test]
fn f3_two_networks_do_not_interfere() {
    let root = KeySet::new();
    let k = KeySet::new();
    let x = KeySet::new();
    let g1 = Genesis::create("main", vec![root.id()], &[(k.id(), 100)]).unwrap();
    let g2 = Genesis::create("test", vec![root.id()], &[(k.id(), 100)]).unwrap();
    let aw = Credential::issue(&root, k.id());
    let mut t1 = SoftwareVault::new(k.clone_for_test(), aw.clone(), g1.clone()).unwrap();
    let mut t2 = SoftwareVault::new(k.clone_for_test(), aw, g2.clone()).unwrap();
    t1.accept(&g1.allocation[0], false).unwrap();
    t2.accept(&g2.allocation[0], false).unwrap();
    let qa = t1.pay(x.id(), 10, [0; 32]).unwrap();
    let qb = t2.pay(x.id(), 10, [0; 32]).unwrap();
    let mut recipient = SoftwareVault::new(x.clone_for_test(), Credential::issue(&root, x.id()), g1).unwrap();
    assert_eq!(recipient.accept(&qa, false).unwrap(), 10);
    assert!(matches!(recipient.accept(&qb, false), Err(Error::Proof(_))));
    let q_next = t1.pay(x.id(), 1, [0; 32]).unwrap();
    assert_eq!(recipient.accept(&q_next, false).unwrap(), 1);
}

/// F4: A collector does not accept a receipt that was already handed over a second time.
#[test]
fn f4_collector_does_not_forget_handed_over_receipts() {
    let mut n = Mesh::chain(3, SUPPLY);
    let s = n.add_collector(1);
    n.connect(0, s);
    n.run();
    let (ben, s_id) = (n.account(1), n.id(s));
    let q = n.nodes[0].transfer(ben, 40, Delivery::Neighbor { id: s_id }).unwrap();
    n.run();
    let handed_over = n.nodes[s].hand_over_collection();
    assert_eq!(handed_over.len(), 1);
    assert!(matches!(n.nodes[s].accept_receipt(q), Err(Error::Replay(_))));
    assert_eq!(n.nodes[s].balance(), 0);
}

/// F5: A foreign receipt (gift) does not settle someone else's invoice.
#[test]
fn f5_courier_cannot_pay_own_invoice_with_a_foreign_gift() {
    let mut n = Mesh::new(4, SUPPLY); // Anna(0), Ben(1) relayer, Cleo(2) destination, Dora(3)
    n.connect(3, 1);
    n.connect(1, 2);
    n.connect(0, 3);
    n.run();
    n.nodes[1].set_price(1);
    n.announce();
    // Dora gets some balance and sends data via Ben.
    let (dora, dora_id) = (n.account(3), n.id(3));
    n.nodes[0].transfer(dora, 100_000, Delivery::Neighbor { id: dora_id }).unwrap();
    n.run();
    n.nodes[1].settings.invoice_from = u128::MAX;
    let route = n.ids(&[1, 2]);
    let cost = n.nodes[3].send_data(&route, &Content::Text("x".into()), 1).unwrap();
    n.run();
    n.nodes[1].issue_invoice(dora_id).unwrap();
    // Dora ignores the invoice (her message is not processed) ...
    n.nodes[3].to_pay.clear();
    n.run();
    assert_eq!(n.nodes[1].unpaid_from(&dora_id), cost);
    // ... and instead brings Ben a gift from Anna for the same amount.
    let ben = n.account(1);
    n.nodes[0].transfer(ben, cost, Delivery::Manual).unwrap();
    let gift = n.nodes[0].to_carry.pop().unwrap();
    let ben_id = n.id(1);
    n.nodes[3].send_to(&ben_id, &Message::Receipt(gift)).unwrap();
    n.run();
    assert_eq!(n.nodes[1].balance(), cost, "Ben has the gift");
    assert_eq!(n.nodes[1].unpaid_from(&dora_id), cost, "Dora's debt stays open");
}

/// F6: Fake senders without money can cost a relayer at most its
/// entire service risk, not an arbitrary amount.
#[test]
fn f6_fake_senders_do_not_drain_the_relayer() {
    let mut n = Mesh::new(4, SUPPLY); // Anna(0) gives Ben(1) money; Mallory(2) price 5; Cleo(3)
    n.connect(0, 1);
    n.connect(1, 2);
    n.connect(2, 3);
    n.run();
    n.nodes[2].set_price(5);
    n.announce();
    let (ben, ben_id) = (n.account(1), n.id(1));
    n.nodes[0].transfer(ben, 500_000, Delivery::Neighbor { id: ben_id }).unwrap();
    n.run();
    let start = n.nodes[1].balance();
    let max_total = n.nodes[1].settings.max_unpaid_total;
    let route = vec![
        Hop { profile: profile(&n, 0, 1), price: 0 },
        Hop { profile: profile(&n, 0, 2), price: 5 },
        Hop { profile: profile(&n, 0, 3), price: 0 },
    ];
    for _ in 0..10 {
        let d = n.add_node(Wallet::Vault(Box::new(new_vault(&n))));
        n.connect(d, 1);
        n.run();
        for _ in 0..200 {
            let (z, bytes) = build_onion(&route, b"{\"Text\":\"x\"}").unwrap();
            let before = n.nodes[1].journal.len();
            n.nodes[d].send_to(&ben_id, &Message::Data { onion: hex::encode(&z), price_per_byte: 5, bytes }).unwrap();
            n.run();
            if n.nodes[1].journal[before..].iter().any(|l| l.contains("too much unpaid")) {
                break;
            }
        }
    }
    let loss = start - n.nodes[1].balance();
    assert!(loss <= max_total, "Ben lost {loss}, limit {max_total}");
}

/// F7: Contradictory layers create no invoice and block nothing.
#[test]
fn f7_contradictory_layers_are_refused() {
    let mut n = Mesh::new(4, SUPPLY); // Anna(0), Ben(1) price 0, Mallory(2) price 5, Cleo(3)
    n.connect(0, 1);
    n.connect(1, 2);
    n.connect(2, 3);
    n.run();
    n.nodes[2].set_price(5);
    n.announce();
    let (ben, ben_id) = (n.account(1), n.id(1));
    n.nodes[0].transfer(ben, 100_000, Delivery::Neighbor { id: ben_id }).unwrap();
    n.run();
    let (ben_p, mal_p, cle_p) = (profile(&n, 0, 1), profile(&n, 0, 2), profile(&n, 0, 3));
    for _ in 0..20 {
        let inner = build_onion(
            &[Hop { profile: mal_p.clone(), price: 5 }, Hop { profile: cle_p.clone(), price: 0 }],
            b"{\"Text\":\"x\"}",
        )
        .unwrap().0;
        let bytes = inner.len() as u64 + 200;
        let s = Layer { next: Some(mal_p.id), promised: 0, price_next: 0, bytes, inner };
        let z = envelope_encode(&seal(&ben_p.dh, &s.encode()).unwrap());
        n.nodes[0].send_to(&ben_id, &Message::Data { onion: hex::encode(&z), price_per_byte: 0, bytes }).unwrap();
        n.run();
    }
    assert_eq!(n.nodes[2].unpaid_total(), 0);
    assert!(n.nodes[2].journal.iter().any(|l| l.contains("does not match the layer")));
    let route = n.ids(&[1, 2, 3]);
    n.nodes[0].send_data(&route, &Content::Text("genuine".into()), 5).unwrap();
    n.run();
    assert!(n.nodes[3].inbox.iter().any(|t| t == "genuine"));
}

/// F8: A forged Hello1 from Ben's address does not replace the open connection.
#[test]
fn f8_hello1_does_not_replace_the_open_connection() {
    let mut n = Mesh::chain(2, SUPPLY);
    let (ben_adr, anna_adr) = (n.nodes[1].address(), n.nodes[0].address());
    let mut evil = MemoryTransport::new(&n.ether, &ben_adr);
    let (_l, h1) = Link::start(&n.genesis.network_id());
    evil.send(&anna_adr, h1.encode()).unwrap();
    while n.nodes[0].step() {}
    let (ben, ben_id) = (n.account(1), n.id(1));
    let before = n.nodes[0].to_carry.len();
    n.nodes[0].transfer(ben, 1, Delivery::Neighbor { id: ben_id }).unwrap();
    assert_eq!(n.nodes[0].to_carry.len(), before);
    // Ben's genuine answer to the foreign Hello1 does not reach Anna; the payment arrives.
    n.run();
    assert_eq!(n.nodes[1].balance(), 1);
}

/// F6/a6 (review 10.12.): a flood of unauthenticated Hello1 from many addresses keeps the table of
/// unfinished handshakes bounded; a genuine neighbour still connects afterwards.
#[test]
fn f6_hello_flood_keeps_handshake_table_bounded() {
    let mut n = Mesh::new(2, SUPPLY);
    let victim = n.nodes[1].address();
    let network = n.genesis.network_id();
    let mut sources = vec![];
    for i in 0..(3 * MAX_HANDSHAKES) {
        let mut t = MemoryTransport::new(&n.ether, &format!("flood:{i}"));
        let (_l, h1) = Link::start(&network);
        t.send(&victim, h1.encode()).unwrap();
        sources.push(t);
    }
    while n.nodes[1].step() {}
    assert!(n.nodes[1].pending_handshakes() <= MAX_HANDSHAKES);
    n.connect(0, 1);
    n.run();
    assert_eq!(n.nodes[1].neighbors(), vec![n.id(0)]);
    let (ben, ben_id) = (n.account(1), n.id(1));
    n.nodes[0].transfer(ben, 2, Delivery::Neighbor { id: ben_id }).unwrap();
    n.run();
    assert_eq!(n.nodes[1].balance(), 2);
}

#[test]
fn simultaneous_connection_setup_works() {
    let mut n = Mesh::new(2, SUPPLY);
    n.connect(0, 1);
    n.connect(1, 0);
    n.run();
    assert_eq!(n.nodes[0].neighbors(), vec![n.id(1)]);
    assert_eq!(n.nodes[1].neighbors(), vec![n.id(0)]);
    let (ben, ben_id) = (n.account(1), n.id(1));
    n.nodes[0].transfer(ben, 3, Delivery::Neighbor { id: ben_id }).unwrap();
    n.run();
    assert_eq!(n.nodes[1].balance(), 3);
}

#[test]
fn duplicate_onion_is_delivered_only_once() {
    let mut n = Mesh::chain(3, SUPPLY);
    let route = n.ids(&[1, 2]);
    let before = n.ether.borrow().capture.len();
    n.nodes[0].send_data(&route, &Content::Text("once".into()), 0).unwrap();
    n.run();
    // Ben (or whoever knows the inner onion) sends it to Cleo again.
    let _ = before;
    let sent: Vec<_> = n.ether.borrow().capture.clone();
    assert!(!sent.is_empty());
    let cleo_p = profile(&n, 0, 2);
    let (z, bytes) = build_onion(&[Hop { profile: cleo_p, price: 0 }], b"{\"Text\":\"twice\"}").unwrap();
    let cleo_id = n.id(2);
    for _ in 0..2 {
        n.nodes[1].send_to(&cleo_id, &Message::Data { onion: hex::encode(&z), price_per_byte: 0, bytes }).unwrap();
        n.run();
    }
    assert_eq!(n.nodes[2].inbox, vec!["once".to_string(), "twice".to_string()]);
}
