//! Simulation of the coin vault: random payments (fixed supply) and a village that is rarely
//! online (gossip in the village, now and then a narrow connection to the outside).

use std::collections::BTreeSet;

use byte_core::coins::{keys_needed, CoinGenesis, CoinVault, DeviceKind, Payment, ShortId, SHORT_ID_LEN};
use byte_core::crypto::KeySet;
use rand::{Rng, SeedableRng};

fn pay(from: &mut CoinVault, to: &mut CoinVault, amount: u128, shorten: bool) -> Option<Payment> {
    let keys = to.receiving_keys(keys_needed(amount));
    let mut z = from.pay(amount, &keys, [0; 32]).ok()?;
    if shorten {
        z.shorten(&to.state());
    }
    assert_eq!(to.accept(&z, false).unwrap(), amount);
    Some(z)
}

/// Bytes of a reconciliation in both directions: state (SHORT_ID_LEN = 16 bytes per short ID) + missing spends.
fn reconcile(x: &mut CoinVault, y: &mut CoinVault) -> usize {
    let (sx, sy): (BTreeSet<ShortId>, BTreeSet<ShortId>) = (x.state(), y.state());
    let for_y = x.reconcile_for(&sy);
    let for_x = y.reconcile_for(&sx);
    let bytes = SHORT_ID_LEN * (sx.len() + sy.len()) + for_y.iter().chain(for_x.iter()).map(|a| a.binary_size()).sum::<usize>();
    y.reconcile_learn(&for_y).unwrap();
    x.reconcile_learn(&for_x).unwrap();
    bytes
}

#[test]
fn random_payments_fixed_supply() {
    let supply: u128 = 1_000_000;
    let root = KeySet::new();
    let (g, first) = CoinGenesis::create("sim", vec![root.id()], supply, DeviceKind::Chip(root.clone_for_test())).unwrap();
    let mut t: Vec<CoinVault> = vec![first];
    for _ in 0..5 {
        t.push(CoinVault::new(g.clone(), DeviceKind::Chip(root.clone_for_test())));
    }
    let mut rng = rand::rngs::StdRng::seed_from_u64(7);
    let (mut ok, mut refused) = (0, 0);
    for round in 0..100 {
        let from = rng.gen_range(0..t.len());
        let mut to = rng.gen_range(0..t.len() - 1);
        if to >= from {
            to += 1;
        }
        let before = t[from].balance();
        // Mostly part of the balance, sometimes deliberately too much (must fail).
        let amount = if rng.gen_bool(0.1) { before + 1 } else { rng.gen_range(1..=before.max(1)) };
        let (a, b) = if from < to { let (l, r) = t.split_at_mut(to); (&mut l[from], &mut r[0]) } else { let (l, r) = t.split_at_mut(from); (&mut r[0], &mut l[to]) };
        match pay(a, b, amount, true) {
            Some(_) => ok += 1,
            None => {
                assert!(before < amount, "only too little balance may fail");
                refused += 1;
            }
        }
        if round % 10 == 9 {
            for x in t.iter_mut() {
                x.consolidate().unwrap();
            }
        }
        assert_eq!(t.iter().map(|x| x.balance()).sum::<u128>(), supply);
        assert!(t.iter().all(|x| x.coin_values().iter().all(|v| v.is_power_of_two())));
    }
    println!("Payments ok: {ok}, refused for lack of balance: {refused}");
    assert!(ok > 70);
}

#[test]
fn village_rarely_online() {
    let root = KeySet::new();
    let (g, mut outside) = CoinGenesis::create("world", vec![root.id()], 1 << 30, DeviceKind::Chip(root.clone_for_test())).unwrap();
    let chip = || CoinVault::new(g.clone(), DeviceKind::Chip(root.clone_for_test()));
    // Money is already circulating outside (history that the courier brings along).
    let mut world: Vec<CoinVault> = (0..4).map(|_| chip()).collect();
    for (i, w) in world.iter_mut().enumerate() {
        pay(&mut outside, w, 1_000_000 + i as u128, false).unwrap();
    }
    let (w0, rest) = world.split_at_mut(1);
    pay(&mut w0[0], &mut rest[0], 400_000, false).unwrap();

    // The courier: coins from a chip vault, provenance checkable offline up to the genesis.
    let mut courier = chip();
    let z = {
        let (l, r) = world.split_at_mut(1);
        let _ = l;
        pay(&mut r[0], &mut courier, 1_200_000, false).unwrap()
    };
    assert!(byte_core::coins::verify_payment(&g, &z).unwrap(), "courier coins must count as safe offline");

    // In the village: 12 chip phones, contact only among themselves.
    let mut village: Vec<CoinVault> = (0..12).map(|_| chip()).collect();
    for d in village.iter_mut() {
        pay(&mut courier, d, 50_000, false).unwrap();
    }
    let mut rng = rand::rngs::StdRng::seed_from_u64(11);
    let (mut full, mut shortened, mut n) = (0usize, 0usize, 0usize);
    for day in 0..3 {
        for _ in 0..12 {
            let from = rng.gen_range(0..village.len());
            let to = (from + 1 + rng.gen_range(0..village.len() - 1)) % village.len();
            let amount = rng.gen_range(1..2_000u128);
            let (a, b) = if from < to { let (l, r) = village.split_at_mut(to); (&mut l[from], &mut r[0]) } else { let (l, r) = village.split_at_mut(from); (&mut r[0], &mut l[to]) };
            let keys = b.receiving_keys(keys_needed(amount));
            let mut z = a.pay(amount, &keys, [0; 32]).unwrap();
            full += z.binary_size();
            z.shorten(&b.state());
            shortened += z.binary_size();
            n += 1;
            assert_eq!(b.accept(&z, false).unwrap(), amount);
        }
        // In the evening, gossip in the village (neighbors in a ring).
        for i in 0..village.len() {
            let j = (i + 1) % village.len();
            let (a, b) = if i < j { let (l, r) = village.split_at_mut(j); (&mut l[i], &mut r[0]) } else { let (l, r) = village.split_at_mut(i); (&mut r[0], &mut l[j]) };
            reconcile(a, b);
        }
        println!("Day {day}: checked spends at village[0]: {}", village[0].state().len());
    }
    println!("Village payments: {n}, provenance full {} B/payment, shortened {} B/payment", full / n, shortened / n);
    assert!(shortened < full);

    // A connection to the outside (e.g. data call): village[0] reconciles with the world.
    let bytes = reconcile(&mut village[0], &mut world[1]);
    println!("Village reconciliation with the outside (both directions): {bytes} bytes");
    // After that the world knows all village spends that village[0] knew.
    assert!(village[0].state().is_subset(&world[1].state()));
    // Second reconciliation without news: only the states.
    let empty = reconcile(&mut village[0], &mut world[1]);
    println!("Reconciliation without news: {empty} bytes");
    let total: u128 = village.iter().map(|d| d.balance()).sum::<u128>() + courier.balance();
    assert_eq!(total, 1_200_000);
}
