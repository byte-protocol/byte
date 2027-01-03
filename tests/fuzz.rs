//! Fuzzing (proptest) of all message readers and random simulations of the supply invariant
//! (stress test 10.12.2026). No reader may crash, no run may create money.

use proptest::prelude::*;

use byte_core::balance::Receipt;
use byte_core::coins::{keys_needed, verify_payment, CoinGenesis, CoinVault, DeviceKind, Payment, Spend};
use byte_core::crypto::{open, Envelope, KeySet};
use byte_core::link::LinkFrame;
use byte_core::node::{Content, Delivery, Message, Offer, Wallet};
use byte_core::relay::{envelope_decode, open_layer, Layer};
use byte_core::sim::Mesh;
use byte_core::transport::{MemoryTransport, Transport};
use byte_core::vault::SoftwareVault;

const SUPPLY: u128 = 1_000_000;

/// Case count; `BYTE_FUZZ_TIMES=20` multiplies it for a long run.
fn config(cases: u32) -> ProptestConfig {
    let times: u32 = std::env::var("BYTE_FUZZ_TIMES").ok().and_then(|x| x.parse().ok()).unwrap_or(1);
    ProptestConfig { cases: cases * times, failure_persistence: None, ..ProptestConfig::default() }
}

/// Valid example messages as JSON, starting point for mutations.
fn templates(n: &mut Mesh) -> Vec<Vec<u8>> {
    let ben = n.account(1);
    n.nodes[0].transfer(ben, 5, Delivery::Manual).unwrap();
    let q = n.nodes[0].to_carry.pop().unwrap();
    let a = Offer::sign(&KeySet::new(), &n.genesis.network_id(), 7, 1, 3);
    [
        Message::Receipt(q.clone()),
        Message::Redeemed(vec![q.clone(), n.genesis.allocation[0].clone()]),
        Message::Invoice { amount: 3, account: ben, reference: [1; 32] },
        Message::Offer(a),
        Message::Data { onion: "00".repeat(200), price_per_byte: 1, bytes: 200 },
    ]
    .iter()
    .map(|m| serde_json::to_vec(m).unwrap())
    .collect()
}

proptest! {
    #![proptest_config(config(3000))]

    /// Arbitrary bytes into all readers: no crash.
    #[test]
    fn readers_never_crash(b in proptest::collection::vec(any::<u8>(), 0..600)) {
        let _ = LinkFrame::decode(&b);
        let _ = Layer::decode(&b);
        let _ = serde_json::from_slice::<Message>(&b);
        let _ = serde_json::from_slice::<Receipt>(&b);
        let _ = serde_json::from_slice::<Payment>(&b);
        let _ = serde_json::from_slice::<Spend>(&b);
        if let Ok(u) = envelope_decode(&b) {
            let k = KeySet::new();
            let _ = open(&k, &u);
            let _ = open_layer(&k, &b);
        }
        let _ = open(&KeySet::new(), &Envelope { eph: [0; 32], content: b.clone() });
    }
}

proptest! {
    #![proptest_config(config(400))]

    /// Mutated but still readable messages from a connected attacker: the node does not
    /// crash and no money is created.
    #[test]
    fn mutated_messages_from_a_neighbor(
        choice in 0usize..5,
        spots in proptest::collection::vec((any::<usize>(), any::<u8>()), 1..6),
    ) {
        let mut n = Mesh::chain(3, SUPPLY);
        let v = templates(&mut n);
        let mut b = v[choice].clone();
        for (i, x) in spots {
            let l = b.len();
            b[i % l] = x;
        }
        if let Ok(m) = serde_json::from_slice::<Message>(&b) {
            let ben = n.id(1);
            let _ = n.nodes[0].send_to(&ben, &m);
            n.run();
            n.nodes[1].set_online(true);
            n.announce();
        }
        prop_assert!(n.total() <= SUPPLY);
        prop_assert!(n.nodes[1].balance() <= 5);
    }

    /// Raw frames from a foreign address (without a connection): handshakes with random data,
    /// data frames without a key. No crash, no new connection, no money.
    #[test]
    fn raw_frames_from_strangers(kind in 0u8..5, e in any::<[u8; 32]>(), ciphertext in proptest::collection::vec(any::<u8>(), 0..300), z in any::<u64>()) {
        let mut n = Mesh::chain(2, SUPPLY);
        let mut stranger = MemoryTransport::new(&n.ether, "mem:stranger");
        let r = match kind {
            0 => LinkFrame::Hello1 { e, v: (z % 4) as u16 },
            1 => LinkFrame::Hello2 { e, ciphertext },
            2 => LinkFrame::Hello3 { ciphertext },
            3 => LinkFrame::Data { counter: z, ciphertext },
            _ => {
                stranger.send(&"mem:1".to_string(), ciphertext).unwrap();
                n.run();
                return Ok(());
            }
        };
        stranger.send(&"mem:1".to_string(), r.encode()).unwrap();
        n.run();
        prop_assert_eq!(n.nodes[1].neighbors().len(), 1);
        prop_assert_eq!(n.total(), SUPPLY);
    }
}

#[derive(Clone, Debug)]
enum Action {
    Pay { from: usize, to: usize, amount: u128, route: u8 },
    Price { k: usize, price: u128 },
    Data { from: usize, length: usize },
    Online { k: usize, on: bool },
    Gossip,
    Settle,
    Sever { a: usize },
    Reconnect { a: usize },
}

fn action() -> impl Strategy<Value = Action> {
    prop_oneof![
        4 => (0usize..6, 0usize..6, prop_oneof![1u128..2000, Just(u128::MAX), Just(SUPPLY + 1)], 0u8..3)
            .prop_map(|(from, to, amount, route)| Action::Pay { from, to, amount, route }),
        1 => (0usize..6, prop_oneof![0u128..5, Just(u128::MAX)]).prop_map(|(k, price)| Action::Price { k, price }),
        2 => (0usize..6, 1usize..400).prop_map(|(from, length)| Action::Data { from, length }),
        1 => (0usize..6, any::<bool>()).prop_map(|(k, on)| Action::Online { k, on }),
        1 => Just(Action::Gossip),
        1 => Just(Action::Settle),
        1 => (0usize..5).prop_map(|a| Action::Sever { a }),
        1 => (0usize..5).prop_map(|a| Action::Reconnect { a }),
    ]
}

/// What demonstrably lies somewhere: balance, to carry, in transit, waiting.
fn everything(n: &Mesh) -> u128 {
    n.total() + n.nodes.iter().map(|k| k.in_transit().iter().chain(k.waiting.iter()).map(|q| q.amount).sum::<u128>()).sum::<u128>()
}

proptest! {
    #![proptest_config(config(150))]

    /// Random runs in a chain of 5 chip nodes and one device without a chip:
    /// payments (also too high, u128::MAX), prices (also u128::MAX), data, disconnections,
    /// online/offline, gossip, settlement. Money is never created, nothing debited is ever lost
    /// (it lies somewhere as balance, to carry, in transit or waiting).
    #[test]
    fn supply_invariant_in_random_runs(run in proptest::collection::vec(action(), 1..40)) {
        let mut n = Mesh::chain(5, SUPPLY);
        let f = n.add_node(Wallet::Vault(Box::new(SoftwareVault::without_chip(KeySet::new(), n.genesis.clone()))));
        n.connect(4, f);
        n.run();
        n.announce();
        for s in run {
            match s {
                Action::Pay { from, to, amount, route } => {
                    let target = n.account(to);
                    let z = match route {
                        0 => Delivery::Manual,
                        1 => Delivery::Neighbor { id: n.id(if to == 0 { 1 } else { to - 1 }) },
                        _ => Delivery::Route { route: n.ids(&[(from + 1) % 6, to]), budget_per_byte: 10 },
                    };
                    let _ = n.nodes[from].transfer(target, amount, z);
                    // Cash path: the receipt travels by hand to the recipient.
                    if let Some(q) = n.nodes[from].to_carry.pop() {
                        let i = (0..6).find(|i| n.account(*i) == q.to).unwrap();
                        let ok = n.nodes[i].accept_receipt(q.clone()).is_ok();
                        if !ok && !n.nodes[i].waiting.iter().any(|w| w.key() == q.key()) {
                            n.nodes[from].to_carry.push(q);
                        }
                    }
                }
                Action::Price { k, price } => n.nodes[k].set_price(price),
                Action::Data { from, length } => {
                    let route = n.ids(&[(from + 1) % 6, (from + 2) % 6]);
                    let _ = n.nodes[from].send_data(&route, &Content::Text("x".repeat(length)), 20);
                }
                Action::Online { k, on } => n.nodes[k].set_online(on),
                Action::Gossip => n.announce(),
                Action::Settle => n.settle(),
                Action::Sever { a } => n.ether.borrow_mut().sever(&format!("mem:{a}"), &format!("mem:{}", a + 1)),
                Action::Reconnect { a } => n.ether.borrow_mut().reconnect(&format!("mem:{a}"), &format!("mem:{}", a + 1)),
            }
            n.run();
            prop_assert!(n.total() <= SUPPLY, "money from nothing: {}", n.total());
            prop_assert!(everything(&n) >= SUPPLY, "debited amount lost: {} of {}", everything(&n), SUPPLY);
        }
    }

    /// Coin vaults: random payments, consolidation, reconciliation between 4 chip vaults.
    /// The sum stays exactly the genesis supply, every coin is a power of two, and every
    /// payment is checkable by third parties offline up to the genesis.
    #[test]
    fn coin_invariant_in_random_runs(
        supply in 1u128..=u128::MAX,
        run in proptest::collection::vec((0usize..4, 0usize..4, any::<u128>(), 0u8..4), 1..25),
    ) {
        let w = KeySet::new();
        let (g, a) = CoinGenesis::create("t", vec![w.id()], supply, DeviceKind::Chip(w.clone_for_test())).unwrap();
        let mut t = vec![a];
        for _ in 0..3 {
            t.push(CoinVault::new(g.clone(), DeviceKind::Chip(w.clone_for_test())));
        }
        for (from, to, raw, kind) in run {
            match kind {
                0 if from != to && t[from].balance() > 0 => {
                    let amount = (raw % t[from].balance()).max(1);
                    let keys = t[to].receiving_keys(keys_needed(amount));
                    let z = t[from].pay(amount, &keys, [0; 32]).unwrap();
                    prop_assert!(verify_payment(&g, &z).unwrap());
                    prop_assert_eq!(t[to].accept(&z, false), Ok(amount));
                }
                1 => {
                    let _ = t[from].consolidate();
                }
                2 => {
                    let l = t[from].reconcile_list();
                    prop_assert!(t[to].reconcile_learn(&l).is_ok());
                }
                3 if from != to && t[from].balance() < u128::MAX => {
                    // Spending too much never works.
                    let too_much = t[from].balance() + 1;
                    let keys = t[to].receiving_keys(keys_needed(too_much));
                    prop_assert!(t[from].pay(too_much, &keys, [0; 32]).is_err());
                }
                _ => {}
            }
            let sum = t.iter().try_fold(0u128, |s, x| s.checked_add(x.balance()));
            prop_assert_eq!(sum, Some(supply));
            prop_assert!(t.iter().all(|x| x.coin_values().iter().all(|v| v.is_power_of_two())));
        }
    }
}
