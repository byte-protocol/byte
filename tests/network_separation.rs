//! Network separation (10.12.2026): A copied network with its own genesis stays completely separate.
//! Its receipts are never accepted and its handshake fails, even when root keys, name and supply
//! were copied. All routes (LAN, audio, Bluetooth, ESP32 collector) lead into the same core
//! checks, so the tests at the core are enough.

use byte_core::balance::{Credential, Genesis};
use byte_core::crypto::KeySet;
use byte_core::node::{Delivery, Node, Wallet};
use byte_core::sim::Mesh;
use byte_core::transport::MemoryTransport;
use byte_core::vault::{SoftwareVault, Vault};
use byte_core::Error;

const SUPPLY: u128 = 1_000_000;

/// A "copied" network: same root, same name, same supply, same start account,
/// but its own genesis (different one-time key).
fn copy_of(n: &Mesh, start: &KeySet) -> Genesis {
    Genesis::create(&n.genesis.name, n.genesis.roots.clone(), &[(start.id(), SUPPLY)]).unwrap()
}

#[test]
fn copied_genesis_has_a_different_id() {
    let n = Mesh::new(2, SUPPLY);
    let copy = copy_of(&n, &KeySet::new());
    assert_ne!(copy.network_id(), n.genesis.network_id());
}

#[test]
fn receipt_from_test_network_is_rejected_and_vice_versa() {
    let n = Mesh::chain(2, SUPPLY);
    let k = KeySet::new();
    let copy = copy_of(&n, &k);
    let target = KeySet::new();
    // In the test network k pays honestly with a chip credential of the same root.
    let mut v_foreign = SoftwareVault::new(k.clone_for_test(), Credential::issue(&n.root, k.id()), copy.clone()).unwrap();
    v_foreign.accept(&copy.allocation[0], true).unwrap();
    let q = v_foreign.pay(target.id(), 10, [0; 32]).unwrap();
    assert!(q.verify(&copy).is_ok());

    // Our network rejects it on every level: check, vault, node.
    assert!(matches!(q.verify(&n.genesis), Err(Error::Proof(_))));
    let mut ours = SoftwareVault::new(target.clone_for_test(), Credential::issue(&n.root, target.id()), n.genesis.clone()).unwrap();
    assert!(ours.accept(&q, true).is_err());
    assert_eq!(ours.balance(), 0);
    let mut ours_mesh = Mesh::chain(2, SUPPLY);
    let before = ours_mesh.nodes[1].balance();
    let mut q_to_node = q.clone();
    q_to_node.to = ours_mesh.account(1);
    assert!(ours_mesh.nodes[1].accept_receipt(q).is_err());
    assert!(ours_mesh.nodes[1].accept_receipt(q_to_node).is_err());
    assert_eq!(ours_mesh.nodes[1].balance(), before);

    // The other way round: a genuine receipt of our network is not valid in the test network.
    let mut own = Mesh::chain(2, SUPPLY);
    let target_account = own.account(1);
    let target_id = own.id(1);
    let genuine = own.nodes[0].transfer(target_account, 5, Delivery::Neighbor { id: target_id }).unwrap();
    own.run();
    assert!(genuine.verify(&own.genesis).is_ok());
    assert!(genuine.verify(&copy).is_err());
}

#[test]
fn network_id_is_part_of_the_signature() {
    let n = Mesh::new(2, SUPPLY);
    let k = KeySet::new();
    let copy = copy_of(&n, &k);
    let mut v = SoftwareVault::new(k.clone_for_test(), Credential::issue(&n.root, k.id()), copy.clone()).unwrap();
    v.accept(&copy.allocation[0], true).unwrap();
    let target = KeySet::new();
    let mut q = v.pay(target.id(), 10, [0; 32]).unwrap();
    // Rewriting only the "network" field to our ID is not enough: the signature then no longer matches.
    q.network = n.genesis.network_id();
    assert!(!q.signature_valid());
    assert!(q.verify(&n.genesis).is_err());
}

#[test]
fn node_with_foreign_genesis_does_not_join_the_mesh() {
    let mut n = Mesh::chain(2, SUPPLY);
    let copy = copy_of(&n, &KeySet::new());
    // The stranger hangs on the same ether (same radio range) but speaks its own network.
    let t = MemoryTransport::new(&n.ether, "mem:stranger");
    let mut stranger = Node::new(KeySet::new(), Wallet::collector(KeySet::new().id()), copy, Box::new(t));
    let anna = n.nodes[0].address();
    stranger.connect(&anna).unwrap();
    for _ in 0..20 {
        let a = n.nodes[0].step();
        let b = stranger.step();
        let c = n.nodes[1].step();
        if !(a || b || c) {
            break;
        }
    }
    assert!(stranger.neighbors().is_empty(), "stranger has no open connection");
    assert!(!n.nodes[0].neighbors().iter().any(|id| *id == stranger.id()), "Anna does not know the stranger");
    // Anna's request to the stranger fails as well.
    n.nodes[0].connect(&"mem:stranger".to_string()).unwrap();
    for _ in 0..20 {
        let a = n.nodes[0].step();
        let b = stranger.step();
        if !(a || b) {
            break;
        }
    }
    assert!(stranger.neighbors().is_empty());
    assert!(!n.nodes[0].neighbors().iter().any(|id| *id == stranger.id()));
}

#[test]
fn nodes_with_the_same_genesis_still_connect() {
    let mut n = Mesh::chain(2, SUPPLY);
    let t = MemoryTransport::new(&n.ether, "mem:guest");
    let mut guest = Node::new(KeySet::new(), Wallet::collector(KeySet::new().id()), n.genesis.clone(), Box::new(t));
    guest.connect(&n.nodes[0].address()).unwrap();
    for _ in 0..20 {
        let a = n.nodes[0].step();
        let b = guest.step();
        if !(a || b) {
            break;
        }
    }
    assert!(guest.neighbors().contains(&n.id(0)));
}
