//! Simulations with several nodes in memory.

use byte_core::node::{Content, Delivery};
use byte_core::sim::Mesh;
use byte_core::stats::Consent;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

const SUPPLY: u128 = 1_000_000;

#[test]
fn five_nodes_relay_earn_gift() {
    let mut n = Mesh::chain(5, SUPPLY);
    // The start account distributes something first: relayers need their own balance
    // to cover the next paid hop (no credit).
    const START: u128 = 10_000;
    for i in 1..4 {
        let (k, id) = (n.account(i), n.id(i));
        let route: Vec<_> = n.ids(&(1..=i).collect::<Vec<_>>());
        let z = if i == 1 { Delivery::Neighbor { id } } else { Delivery::Route { route, budget_per_byte: 0 } };
        n.nodes[0].transfer(k, START, z).unwrap();
        n.run();
    }
    let anna_start = n.nodes[0].balance();
    n.nodes[1].set_price(2);
    n.nodes[2].set_price(0);
    n.nodes[3].set_price(1);
    n.run();
    let route = n.ids(&[1, 2, 3, 4]);
    assert_eq!(n.nodes[0].route_price(&route).unwrap(), 3);
    let cost = n.nodes[0].send_data(&route, &Content::Text("Hello Eva".into()), 3).unwrap();
    n.run();
    n.settle();
    assert_eq!(n.nodes[4].inbox, vec!["Hello Eva".to_string()]);
    let bytes = cost / 3;
    // Ben earns 2 per byte, Cleo (price 0) nothing, Dario 1 per byte, Eva as destination nothing.
    assert_eq!(n.nodes[1].balance(), START + 2 * bytes);
    assert_eq!(n.nodes[2].balance(), START);
    assert_eq!(n.nodes[3].balance(), START + bytes);
    assert_eq!(n.nodes[4].balance(), 0);
    assert_eq!(n.nodes[0].balance(), anna_start - cost);
    // All debts settled.
    for k in &n.nodes {
        assert!(k.to_pay.values().all(|b| *b == 0));
        assert!(k.open_invoices.is_empty());
    }

    // Gift to the neighbor, then over three hops (Ben -> Eva).
    let (ben, eva) = (n.account(1), n.account(4));
    let ben_id = n.id(1);
    n.nodes[0].transfer(ben, 50_000, Delivery::Neighbor { id: ben_id }).unwrap();
    n.run();
    let ben_before = n.nodes[1].balance();
    let route = n.ids(&[2, 3, 4]);
    n.nodes[1].transfer(eva, 777, Delivery::Route { route, budget_per_byte: 1 }).unwrap();
    n.run();
    n.settle();
    assert_eq!(n.nodes[4].balance(), 777);
    let fee = ben_before - 777 - n.nodes[1].balance();
    assert!(fee > 0, "Dario earns from relaying the gift");
    assert_eq!(n.nodes[3].balance(), START + bytes + fee);
    assert_eq!(n.total(), SUPPLY);
}

#[test]
fn twelve_nodes_random_gifts_and_data() {
    let mut rng = StdRng::seed_from_u64(42);
    let count = 12;
    let mut n = Mesh::chain(count, SUPPLY);
    for _ in 0..8 {
        let a = rng.gen_range(0..count);
        let b = rng.gen_range(0..count);
        if a != b && !n.nodes[a].neighbors().contains(&n.id(b)) {
            n.connect(a, b);
        }
    }
    n.run();
    n.announce();
    for i in 0..count {
        let p = rng.gen_range(0..3);
        n.nodes[i].set_price(p);
    }
    n.run();
    let mut successful = 0;
    for round in 0..60 {
        let rich: Vec<usize> = (0..count).filter(|i| n.nodes[*i].balance() > 0).collect();
        let from = if round % 2 == 0 { rich[rng.gen_range(0..rich.len())] } else { rng.gen_range(0..count) };
        let neighbors = n.nodes[from].neighbors();
        if neighbors.is_empty() {
            continue;
        }
        let to_id = neighbors[rng.gen_range(0..neighbors.len())];
        let to = (0..count).find(|i| n.id(*i) == to_id).unwrap();
        let target_account = n.account(to);
        let has = n.nodes[from].balance();
        if has > 0 && round % 2 == 0 {
            let amount = rng.gen_range(1..=has.min(100_000));
            n.nodes[from].transfer(target_account, amount, Delivery::Neighbor { id: to_id }).unwrap();
            successful += 1;
        } else {
            // Data to a neighbor of the neighbor (two hops), if affordable.
            let onward = n.nodes[to].neighbors().into_iter().find(|x| *x != n.id(from));
            if let Some(w) = onward {
                let _ = n.nodes[from].send_data(&[to_id, w], &Content::Text(format!("r{round}")), 5);
            }
        }
        n.run();
        assert_eq!(n.total(), SUPPLY, "round {round}");
    }
    n.settle();
    assert_eq!(n.total(), SUPPLY);
    assert!(successful >= 10);
    let with_balance = n.nodes.iter().filter(|k| k.balance() > 0).count();
    assert!(with_balance >= 4, "balance has spread: {with_balance}");
}

#[test]
fn cash_path_without_connection() {
    // Two islands without a connection: Anna hands the receipt along "by bus".
    let mut n = Mesh::new(3, SUPPLY);
    n.connect(0, 1); // island 1: Anna, Ben; island 2: Cleo alone
    n.run();
    let cleo = n.account(2);
    n.nodes[0].transfer(cleo, 1234, Delivery::Manual).unwrap();
    let q = n.nodes[0].to_carry.pop().unwrap();
    // The receipt is a small piece of data that anyone can carry.
    let journey = serde_json::to_vec(&q).unwrap();
    assert!(journey.len() < 2000);
    let arrived = serde_json::from_slice(&journey).unwrap();
    assert_eq!(n.nodes[2].accept_receipt(arrived).unwrap(), 1234);
    assert_eq!(n.nodes[2].balance(), 1234);
    assert_eq!(n.total(), SUPPLY);
}

#[test]
fn price_applies_only_forward() {
    let mut n = Mesh::chain(4, SUPPLY);
    n.nodes[1].set_price(2);
    n.run();
    let route = n.ids(&[1, 2, 3]);
    // Ben raises his price after Anna has calculated with 2 per byte:
    // Anna has the old promise in the onion, Ben may not demand more.
    let z = {
        let r = n.nodes[0].route_price(&route).unwrap();
        assert_eq!(r, 2);
        n.nodes[0].send_data(&route, &Content::Text("a".into()), 2).unwrap()
    };
    n.nodes[1].settings.price_per_byte = 9; // takes effect at Ben immediately, Anna does not know yet
    n.run();
    n.settle();
    // Ben does not relay at the new price, but does not bill anything afterwards either.
    assert!(n.nodes[3].inbox.is_empty());
    assert_eq!(n.nodes[1].balance(), 0);
    assert_eq!(n.nodes[0].balance(), SUPPLY);
    let _ = z;
    // With the new offer Anna sees the price beforehand and can decide.
    n.nodes[1].set_price(9);
    n.run();
    assert_eq!(n.nodes[0].route_price(&route).unwrap(), 9);
}

#[test]
fn statistics_only_with_consent_and_without_identifiers() {
    let mut n = Mesh::chain(5, SUPPLY);
    let route = n.ids(&[1, 2]);
    n.nodes[0].send_data(&route, &Content::Text("x".into()), 0).unwrap();
    n.run();
    assert!(n.nodes.iter().all(|k| k.statistics().is_none()));
    n.nodes[1].consent = Consent { active: true, location: None };
    let b = n.nodes[1].statistics().unwrap();
    assert!(b.relayed_level > 0);
    assert_eq!(b.location, None);
    let text = serde_json::to_string(&b).unwrap();
    let id = serde_json::to_string(&n.id(1)).unwrap();
    assert!(!text.contains(id.trim_matches(|c| c == '[' || c == ']')));
}
