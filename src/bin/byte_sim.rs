//! Demo with 5 nodes in memory: relaying with price and for free,
//! gifting to a neighbor and over several hops, a device without a chip (online check),
//! and the voluntary statistics. Double-spend cases: tests/double_spend.rs.

use byte_core::node::{Content, Delivery};
use byte_core::sim::Mesh;
use byte_core::stats::{Consent, GridCell};

const NAMES: [&str; 7] = ["Anna", "Ben", "Cleo", "Dario", "Eva", "Felix", "Router"];

fn show(n: &Mesh, supply: u128, title: &str) {
    println!("\n== {title}");
    for (i, k) in n.nodes.iter().enumerate() {
        println!("  {:<6} {:>9} BYTE", NAMES[i], k.balance());
    }
    println!("  Total  {:>9} BYTE (fixed: {supply})", n.total());
}

fn main() {
    let supply = 100_000_000; // units of 0.01 BYTE = 1,000,000 BYTE (14.12.2026)
    let mut n = Mesh::chain(5, supply);
    show(&n, supply, "Start: Anna has the whole supply, everyone else 0");

    // Anna (start account) first gives some away, so that relayers can cover paid next
    // hops from their own balance (no credit).
    for i in 1..4 {
        let account = n.account(i);
        let route: Vec<_> = n.ids(&(1..=i).collect::<Vec<_>>());
        n.nodes[0].transfer(account, 10_000, Delivery::Route { route, budget_per_byte: 0 }).unwrap();
        n.run();
    }
    show(&n, supply, "Anna gifts Ben, Cleo and Dario 10000 each (also over several hops)");

    // Prices are free: Ben 2 BYTE per byte, Cleo free, Dario 1.
    n.nodes[1].set_price(2);
    n.nodes[2].set_price(0);
    n.nodes[3].set_price(1);
    n.run();

    let route = n.ids(&[1, 2, 3, 4]);
    let price = n.nodes[0].route_price(&route).unwrap();
    println!("\nAnna -> Eva via Ben, Cleo, Dario: {price} BYTE per byte (visible beforehand)");
    let too_expensive = n.nodes[0].send_data(&route, &Content::Text("Hello".into()), 2);
    println!("With budget 2 per byte: {}", too_expensive.unwrap_err());
    let cost = n.nodes[0].send_data(&route, &Content::Text("Hello Eva".into()), 10).unwrap();
    n.run();
    n.settle();
    println!("Eva received: {:?} (Anna owes {cost} BYTE for the relaying)", n.nodes[4].inbox);
    show(&n, supply, "After relaying: Ben and Dario earn, Cleo relays for free");

    let ben = n.account(1);
    let ben_id = n.id(1);
    n.nodes[0].transfer(ben, 5000, Delivery::Neighbor { id: ben_id }).unwrap();
    n.run();
    show(&n, supply, "Anna gifts Ben 5000 (neighbor)");

    let eva = n.account(4);
    let route_ben = n.ids(&[2, 3, 4]);
    n.nodes[1].transfer(eva, 300, Delivery::Route { route: route_ben, budget_per_byte: 5 }).unwrap();
    n.run();
    n.settle();
    show(&n, supply, "Ben gifts Eva 300 over three hops");

    // A phone without a chip pays Eva: the receipt waits until Eva can check online.
    let felix_key = byte_core::crypto::KeySet::new();
    let felix_vault = byte_core::vault::SoftwareVault::without_chip(felix_key, n.genesis.clone());
    let felix = n.add_node(byte_core::node::Wallet::Vault(Box::new(felix_vault)));
    n.connect(felix, 4);
    n.run();
    let felix_account = n.account(felix);
    n.nodes[0].transfer(felix_account, 50, Delivery::Manual).unwrap();
    let q = n.nodes[0].to_carry.pop().unwrap();
    n.nodes[felix].accept_receipt(q).unwrap(); // Anna's receipt has a chip: counts offline
    n.announce(); // OFFER: Felix's redemption travels into Eva's list
    let eva_id = n.id(4);
    n.nodes[felix].transfer(eva, 20, Delivery::Neighbor { id: eva_id }).unwrap();
    n.run();
    println!(
        "\nFelix (phone without a chip) pays Eva 20, Eva offline: waiting {}, balance {}",
        n.nodes[4].waiting.len(),
        n.nodes[4].balance()
    );
    n.nodes[4].set_online(true);
    println!("Eva goes online and checks against the list: waiting {}, balance {}", n.nodes[4].waiting.len(), n.nodes[4].balance());
    show(&n, supply, "After the online check it is a normal balance");

    // A router without a chip next to Cleo collects receipts for Cleo.
    let router = n.add_collector(2);
    n.connect(router, 0);
    n.run();
    let cleo = n.account(2);
    let router_id = n.id(router);
    n.nodes[0].transfer(cleo, 70, Delivery::Neighbor { id: router_id }).unwrap();
    n.run();
    show(&n, supply, "Anna pays Cleo 70, the router without a chip collects the receipt");
    for q in n.nodes[router].hand_over_collection() {
        n.nodes[2].accept_receipt(q).unwrap();
    }
    show(&n, supply, "Router hands the receipt over to Cleo's vault");

    n.nodes[2].consent = Consent { active: true, location: Some(GridCell::from_degrees(40.71, -74.01)) };
    println!("Statistics Cleo (consented): {:?}", n.nodes[2].statistics());
    println!("Statistics Ben (not consented): {:?}", n.nodes[1].statistics());
    if std::env::var("BYTE_LOG").is_ok() {
        for (i, k) in n.nodes.iter().enumerate() {
            println!("\n-- Log {}: {:?}", NAMES[i], k.journal);
        }
    }
}
