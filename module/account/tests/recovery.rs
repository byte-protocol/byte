//! Wallet (chip, not recoverable) and account (wallet without a chip, 12 words), owner decisions
//! 10.12. 06:12, 06:19, 06:23: backup, recovery, loss, theft, separated
//! mesh parts, total supply unchanged, data volume. The core stays unchanged.

use byte_account::{accept_offline, deposit, move_to, topup, Account, Maturity, Phrase, MATURITY_S};
use byte_core::balance::Amount;
use byte_core::coins::{keys_needed, CoinGenesis, CoinVault, DeviceKind, Payment, Spend};
use byte_core::crypto::KeySet;
use byte_core::Error;

const SUPPLY: Amount = 1000;

fn world() -> (KeySet, CoinGenesis, CoinVault) {
    let w = KeySet::new();
    let (g, a) = CoinGenesis::create("world", vec![w.id()], SUPPLY, DeviceKind::Chip(w.clone_for_test())).unwrap();
    (w, g, a)
}

fn chip(w: &KeySet, g: &CoinGenesis) -> CoinVault {
    CoinVault::new(g.clone(), DeviceKind::Chip(w.clone_for_test()))
}

/// The account pays a chip; the chip checks online (core rule without a chip).
fn account_pays(k: &mut Account, to: &mut CoinVault, amount: Amount) -> Result<Payment, Error> {
    let keys = to.receiving_keys(keys_needed(amount));
    let z = k.pay(amount, &keys, [0; 32], true)?;
    to.accept(&z, true)?;
    Ok(z)
}

fn chip_pays(from: &mut CoinVault, to: &mut CoinVault, amount: Amount, online: bool) -> Result<Amount, Error> {
    let keys = to.receiving_keys(keys_needed(amount));
    let z = from.pay(amount, &keys, [0; 32])?;
    to.accept(&z, online)
}

fn copy(p: &Phrase) -> Phrase {
    Phrase::from_text(&p.words().join(" ")).unwrap()
}

fn lists(t: &[&CoinVault]) -> Vec<Vec<Spend>> {
    t.iter().map(|x| x.reconcile_list()).collect()
}

#[test]
fn account_loss_recovery_from_backup() {
    let (w, g, mut a) = world();
    let p = Phrase::new();
    let mut account = Account::new(g.clone(), &p);
    assert_eq!(deposit(&mut a, &mut account, 300, true).unwrap(), 300);
    let mut b = chip(&w, &g);
    account_pays(&mut account, &mut b, 50).unwrap();
    assert_eq!(account.balance(), 250);
    // After every booking the encrypted backup goes to the PC and a second phone.
    let on_the_pc = account.backup();
    assert_eq!(a.balance() + b.balance() + account.balance(), SUPPLY);

    // Phone gone. New device: 12 words + backup from the PC, no network needed.
    drop(account);
    let words = p.words().join(" ");
    let mut fresh = Account::restore(g.clone(), &Phrase::from_text(&words).unwrap(), &[on_the_pc], &[]).unwrap();
    assert_eq!(fresh.balance(), 250);
    assert_eq!(a.balance() + b.balance() + fresh.balance(), SUPPLY, "total supply unchanged");

    // It keeps paying; the recipient checks as with any wallet without a chip.
    account_pays(&mut fresh, &mut a, 33).unwrap();
    assert_eq!(fresh.balance(), 217);
    assert_eq!(a.balance() + b.balance() + fresh.balance(), SUPPLY);
}

#[test]
fn income_after_the_last_backup() {
    let (_, g, mut a) = world();
    let p = Phrase::new();
    let mut account = Account::new(g.clone(), &p);
    deposit(&mut a, &mut account, 300, true).unwrap();
    let backup = account.backup();
    deposit(&mut a, &mut account, 100, true).unwrap();
    // Phone gone before the backup caught up. Backup only: the 100 are missing (they are not lost,
    // they lie at keys from the 12 words). With the lists that nodes have anyway, they are there.
    drop(account);
    assert_eq!(Account::restore(g.clone(), &copy(&p), &[backup.clone()], &[]).unwrap().balance(), 300);
    let fresh = Account::restore(g.clone(), &copy(&p), &[backup], &lists(&[&a])).unwrap();
    assert_eq!(fresh.balance(), 400);
    assert_eq!(a.balance() + fresh.balance(), SUPPLY);
}

#[test]
fn old_backup_revives_nothing_twice() {
    let (w, g, mut a) = world();
    let p = Phrase::new();
    let mut account = Account::new(g.clone(), &p);
    deposit(&mut a, &mut account, 300, true).unwrap();
    let old = account.backup();
    let mut b = chip(&w, &g);
    account_pays(&mut account, &mut b, 120).unwrap();
    drop(account);

    // With the lists: the spend to b is known, the balance is right.
    let fresh = Account::restore(g.clone(), &copy(&p), &[old.clone()], &lists(&[&a, &b])).unwrap();
    assert_eq!(fresh.balance(), 180);
    // Without lists the old backup shows too much. Whoever pays with it fails at the first
    // recipient who knows the lists: nothing exists twice.
    let mut outdated = Account::restore(g.clone(), &copy(&p), &[old], &[]).unwrap();
    assert_eq!(outdated.balance(), 300);
    let mut c = chip(&w, &g);
    let _ = c.reconcile_learn(&a.reconcile_list());
    let _ = c.reconcile_learn(&b.reconcile_list());
    let r = account_pays(&mut outdated, &mut c, 200);
    assert!(matches!(r, Err(Error::DoubleSpend(_))), "{r:?}");
    assert_eq!(a.balance() + b.balance() + c.balance() + fresh.balance(), SUPPLY);
}

#[test]
fn backup_with_a_trusted_person_is_unreadable() {
    let (w, g, mut a) = world();
    let p = Phrase::new();
    let mut account = Account::new(g.clone(), &p);
    deposit(&mut a, &mut account, 300, true).unwrap();
    let mut b = chip(&w, &g);
    account_pays(&mut account, &mut b, 20).unwrap();
    let s = account.backup();
    // No plaintext, no public key of a coin in it.
    assert!(!s.windows(6).any(|x| x == b"inputs"));
    for out in account.reconcile_list().iter().flat_map(|x| x.outputs.clone()) {
        assert!(!s.windows(32).any(|x| x == out.to.0));
    }
    // Foreign words do not open it, a modified backup is noticed.
    assert!(matches!(Account::restore(g.clone(), &Phrase::new(), &[s.clone()], &[]), Err(Error::Crypto(_))));
    let mut evil = s.clone();
    let n = evil.len() - 5;
    evil[n] ^= 1;
    assert!(Account::restore(g.clone(), &copy(&p), &[evil], &[]).is_err());
    assert_eq!(Account::restore(g.clone(), &copy(&p), &[s], &[]).unwrap().balance(), 280);
}

#[test]
fn false_spend_from_a_foreign_node_does_not_empty_the_account() {
    use byte_core::coins::{coin_id_of, Input, Output};
    use byte_core::crypto::Signature;
    let (_, g, mut a) = world();
    let p = Phrase::new();
    let mut account = Account::new(g.clone(), &p);
    deposit(&mut a, &mut account, 300, true).unwrap();
    let s = account.backup();
    // An evil node "spends" the account coins with its own key.
    let evil = KeySet::new();
    let genuine = account.reconcile_list();
    let target = &genuine[0];
    let h = target.hash();
    let mut wrong = Spend {
        network: g.network_id(),
        inputs: (0..target.outputs.len())
            .map(|i| Input { coin: coin_id_of(&h, i), key: evil.id(), credential: None, sig: Signature(vec![]) })
            .collect(),
        outputs: vec![Output { to: evil.id(), tier: 8 }],
        reference: [0; 32],
    };
    let bytes = wrong.signed_bytes();
    for e in wrong.inputs.iter_mut() {
        e.sig = evil.sign(&bytes);
    }
    assert!(wrong.signatures_valid());
    let fresh = Account::restore(g.clone(), &copy(&p), &[s], &[vec![wrong]]).unwrap();
    assert_eq!(fresh.balance(), 300);
}

#[test]
fn old_and_new_backup_together_revive_nothing() {
    // Reviewer finding: coin spent without change, then income, two backups.
    let (w, g, mut a) = world();
    let p = Phrase::new();
    let mut account = Account::new(g.clone(), &p);
    deposit(&mut a, &mut account, 256, true).unwrap();
    let s1 = account.backup();
    let mut b = chip(&w, &g);
    account_pays(&mut account, &mut b, 256).unwrap();
    deposit(&mut a, &mut account, 8, true).unwrap();
    let s2 = account.backup();
    let fresh = Account::restore(g.clone(), &copy(&p), &[s1, s2.clone()], &[]).unwrap();
    assert_eq!(fresh.balance(), 8);
    assert_eq!(a.balance() + b.balance() + fresh.balance(), SUPPLY);
    // A damaged copy does not interfere as long as another one can be opened.
    let mut broken = s2.clone();
    broken[20] ^= 1;
    assert_eq!(Account::restore(g.clone(), &copy(&p), &[broken, s2], &[]).unwrap().balance(), 8);
}

#[test]
fn no_key_twice_after_recovery() {
    let (_, g, mut a) = world();
    let p = Phrase::new();
    let mut account = Account::new(g.clone(), &p);
    deposit(&mut a, &mut account, 10, true).unwrap();
    let s = account.backup();
    let open = account.receiving_keys(3);
    let mut fresh = Account::restore(g.clone(), &copy(&p), &[s], &[]).unwrap();
    let new_keys = fresh.receiving_keys(30);
    assert!(open.iter().all(|k| !new_keys.contains(k)));
}

#[test]
fn maturity_only_for_a_booking_seen_outside() {
    // Reviewer finding: known only in the village, then empty reconciliations with the outside.
    let (w, g, mut a) = world();
    let mut account = Account::new(g.clone(), &Phrase::new());
    let mut wallet = chip(&w, &g);
    deposit(&mut a, &mut account, 100, true).unwrap();
    let topup_payment = account_pays(&mut account, &mut wallet, 50).unwrap();
    let mut maturity = Maturity::new(g.clone());
    maturity.reconcile(&[a.reconcile_list(), account.reconcile_list()].concat(), 0, false);
    maturity.reconcile(&[], 0, true);
    maturity.reconcile(&[], 2 * MATURITY_S, true);
    assert!(!maturity.is_final(&topup_payment.spend.hash()));
    maturity.reconcile(&account.reconcile_list(), 3 * MATURITY_S, true);
    maturity.reconcile(&[], 4 * MATURITY_S, true);
    assert!(maturity.is_final(&topup_payment.spend.hash()));
}

#[test]
fn variant_b_refund_would_let_the_supply_grow() {
    // Not built, only calculated: B refunds the last online state after a period.
    let (w, g, mut a) = world();
    let mut wallet = chip(&w, &g);
    chip_pays(&mut a, &mut wallet, 300, false).unwrap();
    let last_online_state = wallet.balance();
    // The owner spends 250 offline (village without reconciliation) and then reports "lost".
    let mut village = chip(&w, &g);
    chip_pays(&mut wallet, &mut village, 250, false).unwrap();
    // By the end of the period the village payment has not shown up outside: B refunds 300.
    // The "lost" wallet (remainder 50) no longer counts, it is not reachable.
    let refunded = last_online_state;
    let sum_with_b = a.balance() + village.balance() + refunded;
    assert_eq!(sum_with_b, SUPPLY + 250, "B recreates exactly what was spent offline");
    // A (cash): no refund, the reachable supply drops by the remainder in the chip.
    assert_eq!(a.balance() + village.balance(), SUPPLY - wallet.balance());
}

#[test]
fn chip_loss_is_gone_supply_only_downwards() {
    let (w, g, mut a) = world();
    let p = Phrase::new();
    let mut account = Account::new(g.clone(), &p);
    let mut wallet = chip(&w, &g);
    deposit(&mut a, &mut account, 300, true).unwrap();
    chip_pays(&mut a, &mut wallet, 200, false).unwrap();
    topup(&mut account, &mut wallet, 40, true).unwrap();
    assert_eq!((a.balance(), account.balance(), wallet.balance()), (500, 260, 240));
    let s = account.backup();
    let gossip = lists(&[&a, &wallet]);

    // Phone gone: wallet and account. Only the account comes back, nothing is reissued.
    drop(wallet);
    drop(account);
    let fresh = Account::restore(g.clone(), &p, &[s], &gossip).unwrap();
    assert_eq!(fresh.balance(), 260);
    assert_eq!(a.balance() + fresh.balance(), SUPPLY - 240, "the 240 in the chip are gone");
    assert_eq!(g.total_supply().unwrap(), SUPPLY, "genesis unchanged, no new coin");
}

#[test]
fn account_only_with_the_mesh() {
    let (w, g, mut a) = world();
    let mut account = Account::new(g.clone(), &Phrase::new());
    let mut wallet = chip(&w, &g);
    assert!(matches!(deposit(&mut a, &mut account, 10, false), Err(Error::Offline(_))));
    deposit(&mut a, &mut account, 10, true).unwrap();
    assert!(matches!(topup(&mut account, &mut wallet, 5, false), Err(Error::Offline(_))));
    let keys = wallet.receiving_keys(1);
    assert!(matches!(account.pay(4, &keys, [0; 32], false), Err(Error::Offline(_))));
    assert_eq!((a.balance(), account.balance(), wallet.balance()), (990, 10, 0));
}

#[test]
fn back_and_forth_supply_stays_nothing_twice() {
    let (w, g, mut a) = world();
    let p = Phrase::new();
    let mut account = Account::new(g.clone(), &p);
    let mut wallet = chip(&w, &g);
    chip_pays(&mut a, &mut wallet, 400, false).unwrap();
    let steps: [(bool, Amount); 10] =
        [(false, 300), (true, 120), (true, 7), (false, 100), (true, 250), (false, 1), (true, 20), (false, 200), (true, 3), (false, 50)];
    for (to_chip, amount) in steps {
        if to_chip {
            assert_eq!(topup(&mut account, &mut wallet, amount, true).unwrap(), amount);
        } else {
            assert_eq!(deposit(&mut wallet, &mut account, amount, true).unwrap(), amount);
        }
        assert_eq!(a.balance() + wallet.balance() + account.balance(), SUPPLY);
        // After every step: from the backup alone (without network) exactly the account balance.
        let back = Account::restore(g.clone(), &copy(&p), &[account.backup()], &[]).unwrap();
        assert_eq!(back.balance(), account.balance());
    }
    assert_eq!((wallet.balance(), account.balance()), (149, 251));
    // A third party learns all lists: no coin was spent twice.
    let mut witness = chip(&w, &g);
    for l in [a.reconcile_list(), wallet.reconcile_list(), account.reconcile_list()] {
        witness.reconcile_learn(&l).unwrap();
    }
    assert!(witness.proofs.is_empty());
    // And the recovery from the backup finds exactly the account balance.
    let fresh = Account::restore(g.clone(), &copy(&p), &[account.backup()], &[]).unwrap();
    assert_eq!(fresh.balance(), 251);
}

#[test]
fn topped_up_coins_offline_only_after_maturity() {
    let (w, g, mut a) = world();
    let mut account = Account::new(g.clone(), &Phrase::new());
    let mut wallet = chip(&w, &g);
    let mut merchant = chip(&w, &g);
    deposit(&mut a, &mut account, 300, true).unwrap();
    let topup_payment = account_pays(&mut account, &mut wallet, 100).unwrap();
    let h = topup_payment.spend.hash();

    // Offline at the merchant: coins from the account are a check (core rule without a chip).
    let keys = merchant.receiving_keys(keys_needed(10));
    let z = wallet.pay(10, &keys, [0; 32]).unwrap();
    let mut maturity = Maturity::new(g.clone());
    assert!(matches!(accept_offline(&mut merchant, &maturity, &z), Err(Error::Offline(_))));

    // The merchant reconciles with the outside: the maturity starts.
    let gossip: Vec<Spend> = [a.reconcile_list(), account.reconcile_list(), wallet.reconcile_list()].concat();
    assert_eq!(maturity.reconcile(&gossip, 0, true), 0);
    assert_eq!(maturity.reconcile(&[], MATURITY_S - 1, true), 0);
    // Reconciled only in the village mesh: does not count for the period.
    assert_eq!(maturity.reconcile(&[], 5 * MATURITY_S, false), 0);
    assert!(!maturity.is_final(&h));
    assert!(maturity.reconcile(&[], MATURITY_S, true) >= 1);
    assert!(maturity.is_final(&h));

    // Now it accepts the same payment offline, and a second one too.
    assert_eq!(accept_offline(&mut merchant, &maturity, &z).unwrap(), 10);
    let keys = merchant.receiving_keys(keys_needed(5));
    let z2 = wallet.pay(5, &keys, [0; 32]).unwrap();
    assert_eq!(accept_offline(&mut merchant, &maturity, &z2).unwrap(), 5);
    assert_eq!(a.balance() + account.balance() + wallet.balance() + merchant.balance(), SUPPLY);
}

#[test]
fn separated_mesh_parts_double_booking_is_detected_not_prevented() {
    // Whoever has the 12 words (owner on two devices or a thief) books the same coin in
    // two separated mesh parts: city and a village without a connection to the outside.
    let (w, g, mut a) = world();
    let p = Phrase::new();
    let mut k1 = Account::new(g.clone(), &p);
    deposit(&mut a, &mut k1, 300, true).unwrap();
    let mut k2 = Account::restore(g.clone(), &copy(&p), &[k1.backup()], &[]).unwrap();
    assert_eq!(k2.balance(), 300);
    let mut city = chip(&w, &g);
    let mut village = chip(&w, &g);
    let zc = account_pays(&mut k1, &mut city, 200).unwrap();
    let zv = account_pays(&mut k2, &mut village, 200).unwrap();
    // Both mesh parts accept (each is "connected to the mesh"), both only provisionally.
    assert_eq!((city.balance(), village.balance()), (200, 200));
    let (hc, hv) = (zc.spend.hash(), zv.spend.hash());

    // The village reconciles only locally: there the booking never becomes final.
    let mut maturity_village = Maturity::new(g.clone());
    maturity_village.reconcile(&village.reconcile_list(), 0, false);
    maturity_village.reconcile(&[], 10 * MATURITY_S, false);
    assert!(!maturity_village.is_final(&hv));
    // The city reconciles with the outside but does not see the village: final after maturity.
    // Honest limit: without consensus a completely cut-off mesh part can contradict later.
    let mut maturity_city = Maturity::new(g.clone());
    maturity_city.reconcile(&city.reconcile_list(), 0, true);
    maturity_city.reconcile(&[], MATURITY_S, true);
    assert!(maturity_city.is_final(&hc));

    // The village connects: the contradiction is proven, both strands are locked,
    // "final" lapses again in the city.
    assert!(matches!(city.reconcile_learn(&village.reconcile_list()), Err(Error::DoubleSpend(_))));
    assert!(matches!(village.reconcile_learn(&city.reconcile_list()), Err(Error::DoubleSpend(_))));
    maturity_city.reconcile(&village.reconcile_list(), 2 * MATURITY_S, true);
    assert!(!maturity_city.is_final(&hc));
    assert!(!city.disputed_coins().is_empty() && !village.disputed_coins().is_empty());
    let mut third = chip(&w, &g);
    let _ = third.reconcile_learn(&city.reconcile_list());
    let r = chip_pays(&mut city, &mut third, 200, true);
    assert!(matches!(r, Err(Error::DoubleSpend(_))), "{r:?}");
    assert_eq!(g.total_supply().unwrap(), SUPPLY, "no new coin created");
}

#[test]
fn theft_wallet_and_account() {
    let (w, g, mut a) = world();
    let p = Phrase::new();
    let mut account = Account::new(g.clone(), &p);
    let mut wallet = chip(&w, &g);
    deposit(&mut a, &mut account, 300, true).unwrap();
    chip_pays(&mut a, &mut wallet, 100, false).unwrap();
    let pc = account.backup();
    let mut shop = chip(&w, &g);

    // The thief has the unlocked phone: he spends the wallet offline like cash.
    // Only the app's device lock protects against that, not the protocol.
    assert_eq!(chip_pays(&mut wallet, &mut shop, 100, false).unwrap(), 100);

    // Case 1: The owner is faster: 12 words + backup, everything into a new account.
    let mut owner = Account::restore(g.clone(), &copy(&p), &[pc], &[]).unwrap();
    let mut safe = Account::new(g.clone(), &Phrase::new());
    assert_eq!(move_to(&mut owner, &mut safe, true).unwrap(), 300);
    let _ = shop.reconcile_learn(&owner.reconcile_list());
    let r = account_pays(&mut account, &mut shop, 300);
    assert!(matches!(r, Err(Error::DoubleSpend(_))), "thief fails: {r:?}");
    assert_eq!(safe.balance(), 300);

    // Case 2: The thief is faster: the account is empty as soon as the owner sees the lists.
    let (w, g, mut a) = world();
    let p = Phrase::new();
    let mut account = Account::new(g.clone(), &p);
    deposit(&mut a, &mut account, 300, true).unwrap();
    let pc = account.backup();
    let mut fence = chip(&w, &g);
    account_pays(&mut account, &mut fence, 300).unwrap();
    let mut owner = Account::restore(g.clone(), &copy(&p), &[pc], &lists(&[&fence])).unwrap();
    assert_eq!(owner.balance(), 0);
    let mut safe = Account::new(g.clone(), &Phrase::new());
    assert_eq!(move_to(&mut owner, &mut safe, true).unwrap(), 0);
    assert_eq!(a.balance() + fence.balance(), SUPPLY);
}

#[test]
fn measurement_data_volume() {
    // Typical chain: chip -> account -> chip (each with change), then a few handovers.
    let (w, g, mut a) = world();
    let mut account = Account::new(g.clone(), &Phrase::new());
    let mut b = chip(&w, &g);
    let keys = b.receiving_keys(keys_needed(37));
    let chip_z = a.pay(37, &keys, [0; 32]).unwrap();
    b.accept(&chip_z, false).unwrap();
    deposit(&mut a, &mut account, 300, true).unwrap();
    let account_z = account_pays(&mut account, &mut b, 37).unwrap();
    let mut shortened = account_z.clone();
    shortened.shorten(&b.state());
    for _ in 0..5 {
        account_pays(&mut account, &mut b, 3).unwrap();
    }
    let backup = account.backup();
    println!("MEASUREMENT chip_spend_binary={} account_spend_binary={}", chip_z.spend.binary_size(), account_z.spend.binary_size());
    println!("MEASUREMENT chip_spend_json={} account_spend_json={}", serde_json::to_vec(&chip_z.spend).unwrap().len(), serde_json::to_vec(&account_z.spend).unwrap().len());
    println!(
        "MEASUREMENT account_payment_full_json={} full_binary={} shortened_json={} shortened_binary={}",
        account_z.size_bytes(),
        account_z.binary_size(),
        shortened.size_bytes(),
        shortened.binary_size()
    );
    println!("MEASUREMENT backup_bytes={} account_coins={} account_balance={}", backup.len(), account.coin_values().len(), account.balance());
    // Account spends carry no chip credential: never larger than the same chip spend.
    assert!(account_z.spend.binary_size() <= chip_z.spend.binary_size() + 64);
}
