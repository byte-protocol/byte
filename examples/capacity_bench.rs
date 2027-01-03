//! Capacity benchmark: how many receipts per second can ONE device sign and verify?
//! Prints one JSON object. Run with: cargo run --release --example capacity_bench [seconds]
//! Measures the real core code (Receipt::sign, signature_valid, with_chip, Vault::pay/accept).

use std::time::{Duration, Instant};

use byte_core::balance::{Credential, Genesis, Receipt};
use byte_core::crypto::KeySet;
use byte_core::vault::{SoftwareVault, Vault as _};

/// Runs `f` repeatedly for about `dur` and returns operations per second.
fn rate(dur: Duration, mut f: impl FnMut()) -> f64 {
    for _ in 0..50 {
        f();
    }
    let t = Instant::now();
    let mut n: u64 = 0;
    while t.elapsed() < dur {
        for _ in 0..100 {
            f();
        }
        n += 100;
    }
    n as f64 / t.elapsed().as_secs_f64()
}

fn main() {
    let secs: f64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(2.0);
    let dur = Duration::from_secs_f64(secs);

    let root = KeySet::new();
    let payer = KeySet::new();
    let payee = KeySet::new();
    let payee_id = payee.id();
    let genesis = Genesis::create("bench", vec![root.id()], &[(payer.id(), u128::MAX / 4)]).unwrap();
    let net = genesis.network_id();
    let badge = Credential::issue(&root, payer.id());

    // One signed receipt for the verify measurements.
    let q = Receipt::sign(&payer, net, Some(badge.clone()), payee_id, 7, 0, [0; 32]).unwrap();
    let q_no_chip = Receipt::sign(&payer, net, None, payee_id, 7, 0, [0; 32]).unwrap();

    let mut counter = 0u64;
    let sign = rate(dur, || {
        counter += 1;
        std::hint::black_box(Receipt::sign(&payer, net, None, payee_id, 7, counter, [0; 32]).unwrap());
    });
    let verify_sig = rate(dur, || {
        assert!(std::hint::black_box(q.signature_valid()));
    });
    let verify_chip = rate(dur, || {
        assert!(std::hint::black_box(q.with_chip(&genesis).unwrap()));
    });

    // End to end on one device: payer vault signs + books, payee vault verifies + books once.
    // Rate is receipts/s when this device plays BOTH roles (sign one, check one).
    let pk = KeySet::new();
    let rk = KeySet::new();
    let g2 = Genesis::create("bench2", vec![root.id()], &[(pk.id(), u128::MAX / 4)]).unwrap();
    // Fund the payer vault by accepting the genesis receipt addressed to its key.
    let pk_clone = pk.clone_for_test();
    let mut payer_vault = SoftwareVault::new(pk_clone, Credential::issue(&root, pk.id()), g2.clone()).unwrap();
    payer_vault.accept(&g2.allocation[0], false).unwrap();
    let mut payee_vault = SoftwareVault::new(rk.clone_for_test(), Credential::issue(&root, rk.id()), g2.clone()).unwrap();
    let rid = rk.id();
    let e2e = rate(dur, || {
        let r = payer_vault.pay(rid, 1, [0; 32]).unwrap();
        payee_vault.accept(&r, false).unwrap();
    });

    // All cores: verify throughput of the whole device.
    let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let total: f64 = std::thread::scope(|s| {
        let hs: Vec<_> = (0..cores)
            .map(|_| {
                let q = q.clone();
                s.spawn(move || rate(dur, || assert!(std::hint::black_box(q.signature_valid()))))
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).sum()
    });

    let json_len = serde_json::to_vec(&q).unwrap().len();
    let json_len_no_chip = serde_json::to_vec(&q_no_chip).unwrap().len();
    // Raw binary size: net 32 + from 32 + to 32 + amount 16 + counter 8 + ref 32 + sig 64 (+ badge: account 32 + root 32 + sig 64)
    let raw_no_chip = 32 + 32 + 32 + 16 + 8 + 32 + 64;
    let raw_chip = raw_no_chip + 32 + 32 + 64;

    println!(
        "{{\"os\":\"{}\",\"arch\":\"{}\",\"cores\":{},\"seconds_per_test\":{},\"sign_per_s\":{:.0},\"verify_signature_per_s\":{:.0},\"verify_with_chip_badge_per_s\":{:.0},\"pay_and_accept_per_s\":{:.0},\"verify_all_cores_per_s\":{:.0},\"receipt_bytes_json\":{},\"receipt_bytes_json_no_chip\":{},\"receipt_bytes_raw\":{},\"receipt_bytes_raw_no_chip\":{}}}",
        std::env::consts::OS, std::env::consts::ARCH, cores, secs, sign, verify_sig, verify_chip, e2e, total, json_len, json_len_no_chip, raw_chip, raw_no_chip
    );
}
