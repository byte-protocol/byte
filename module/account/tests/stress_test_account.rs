//! Stress test account module (10.12.2026, task 20261210-062521-265c). Attacks by the review agent:
//! `k1`-`k4` were open during the audit and have since been fixed (regression), `k5`, `k6` demonstrate
//! gaps that this stress test closes, `residual_risk_` records limits without consensus.
use byte_account::{deposit, topup, Account, Maturity, Phrase, MATURITY_S};
use byte_core::balance::Amount;
use byte_core::coins::{keys_needed, CoinGenesis, CoinVault, DeviceKind, Input, Output, Spend};
use byte_core::crypto::{KeySet, NodeId, Signature};
use ed25519_dalek::{Signer, SigningKey};
use rand::rngs::OsRng;
use rand::RngCore;

const SUPPLY: Amount = 1000;

fn world() -> (KeySet, CoinGenesis, CoinVault) {
    let w = KeySet::new();
    let (g, a) = CoinGenesis::create("world", vec![w.id()], SUPPLY, DeviceKind::Chip(w.clone_for_test())).unwrap();
    (w, g, a)
}
fn chip(w: &KeySet, g: &CoinGenesis) -> CoinVault {
    CoinVault::new(g.clone(), DeviceKind::Chip(w.clone_for_test()))
}
fn copy(p: &Phrase) -> Phrase {
    Phrase::from_text(&p.words().join(" ")).unwrap()
}

/// Forged spend: spends the coins `ids`, signed with the attacker's OWN key.
fn forgery(g: &CoinGenesis, ids: &[[u8; 32]]) -> Spend {
    let sk = SigningKey::generate(&mut OsRng);
    let me = NodeId(sk.verifying_key().to_bytes());
    let mut a = Spend {
        network: g.network_id(),
        inputs: ids.iter().map(|m| Input { coin: *m, key: me, credential: None, sig: Signature(vec![]) }).collect(),
        outputs: vec![Output { to: me, tier: 0 }],
        reference: [0; 32],
    };
    let b = a.signed_bytes();
    for e in a.inputs.iter_mut() {
        e.sig = Signature(sk.sign(&b).to_bytes().to_vec());
    }
    a
}

/// All coin IDs from public gossip lists (outputs of all known spends).
fn all_ids(l: &[Spend]) -> Vec<[u8; 32]> {
    l.iter().flat_map(|a| (0..a.outputs.len()).map(move |i| a.coin_id(i))).collect()
}


/// k1 (was critical): a foreign-signed forgery over public coin IDs freezes nothing.
#[test]
fn k1_forgery_from_gossip_does_not_freeze_the_account() {
    let (_w, g, mut a) = world();
    let mut k = Account::new(g.clone(), &Phrase::new());
    deposit(&mut a, &mut k, 300, true).unwrap();
    let ids = all_ids(&k.reconcile_list());
    k.reconcile_learn(&[forgery(&g, &ids)]);
    assert_eq!(k.balance(), 300);
}

/// k2 (was critical): the same forgery blocks no acceptance.
#[test]
fn k2_forgery_does_not_block_acceptance() {
    let (_w, g, mut a) = world();
    let mut k = Account::new(g.clone(), &Phrase::new());
    k.reconcile_learn(&[forgery(&g, &all_ids(&[g.start.clone()]))]);
    let to = k.receiving_keys(keys_needed(300));
    let z = a.pay(300, &to, [0; 32]).unwrap();
    assert_eq!(k.accept(&z, true), Ok(300));
}

/// k3 (was critical): the forgery does not prevent maturity.
#[test]
fn k3_forgery_does_not_prevent_maturity() {
    let (w, g, mut a) = world();
    let mut k = Account::new(g.clone(), &Phrase::new());
    let mut c = chip(&w, &g);
    deposit(&mut a, &mut k, 300, true).unwrap();
    topup(&mut k, &mut c, 100, true).unwrap();
    let list = c.reconcile_list();
    let mut maturity = Maturity::new(g.clone());
    maturity.reconcile(&list, 0, true);
    let account_spend = list.iter().find(|x| x.inputs.iter().all(|e| e.credential.is_none())).unwrap();
    let ids: Vec<_> = account_spend.inputs.iter().map(|e| e.coin).collect();
    maturity.reconcile(&[forgery(&g, &ids)], 1, true);
    maturity.reconcile(&[], 10 * MATURITY_S, true);
    assert!(maturity.is_final(&account_spend.hash()));
}

/// k4 (was high): newest plus old backup do not revive a spent coin.
#[test]
fn k4_new_and_old_backup_do_not_pay_twice() {
    let (w, g, mut a) = world();
    let p = Phrase::new();
    let mut k = Account::new(g.clone(), &p);
    deposit(&mut a, &mut k, 256, true).unwrap();
    let old = k.backup();
    let mut b = chip(&w, &g);
    let z1 = k.pay(256, &b.receiving_keys(1), [0; 32], true).unwrap();
    b.accept(&z1, true).unwrap();
    let mut r = Account::restore(g.clone(), &copy(&p), &[k.backup(), old], &[]).unwrap();
    assert_eq!(r.balance(), 0);
    let mut c = chip(&w, &g);
    assert!(r.pay(256, &c.receiving_keys(1), [0; 32], true).is_err());
}

/// k5 (low): The check prompt ("words written down?") could be passed with a single word
/// or three times the same position.
#[test]
fn k5_check_prompt_needs_three_different_positions() {
    let p = Phrase::new();
    let w = p.words();
    assert!(!p.check(&[(0, w[0])]), "one word suffices");
    assert!(!p.check(&[(0, w[0]), (0, w[0]), (0, w[0])]), "three times the same position suffices");
    assert!(p.check(&[(1, w[1]), (5, w[5]), (11, w[11])]));
}

/// k6 (medium, gossip flood): foreign-signed spends without provenance were stored
/// without limit and passed on to every partner.
#[test]
fn k6_spam_without_provenance_is_limited() {
    let (_w, g, mut a) = world();
    let mut k = Account::new(g.clone(), &Phrase::new());
    let mut v = vec![];
    for _ in 0..2000 {
        let mut id = [0u8; 32];
        OsRng.fill_bytes(&mut id);
        v.push(forgery(&g, &[id]));
    }
    k.reconcile_learn(&v);
    assert!(k.reconcile_list().len() <= 1024, "spam stored: {}", k.reconcile_list().len());
    // Genuine payments to me still arrive.
    deposit(&mut a, &mut k, 300, true).unwrap();
    assert_eq!(k.balance(), 300);
}

/// Residual risk (high, in principle): the same account restored on two devices pays
/// twice; the recipients notice only when their lists meet.
#[test]
fn residual_risk_restored_twice_both_pay() {
    let (w, g, mut a) = world();
    let p = Phrase::new();
    let mut k1 = Account::new(g.clone(), &p);
    deposit(&mut a, &mut k1, 300, true).unwrap();
    let s = k1.backup();
    let mut k2 = Account::restore(g.clone(), &copy(&p), &[s.clone()], &[]).unwrap();
    let mut k3 = Account::restore(g.clone(), &copy(&p), &[s], &[]).unwrap();
    let mut x = chip(&w, &g);
    let mut y = Account::new(g.clone(), &Phrase::new());
    let zx = k2.pay(300, &x.receiving_keys(keys_needed(300)), [0; 32], true).unwrap();
    let zy = k3.pay(300, &y.receiving_keys(keys_needed(300)), [0; 32], true).unwrap();
    assert_eq!(x.accept(&zx, true), Ok(300));
    assert_eq!(y.accept(&zy, true), Ok(300));
    y.reconcile_learn(&x.reconcile_list());
    assert_eq!(y.balance(), 0, "it is noticed on reconciliation");
}

/// Residual risk (medium): only an old backup, without lists, shows what was already spent again.
#[test]
fn residual_risk_only_old_backup_without_lists() {
    let (_w, g, mut a) = world();
    let p = Phrase::new();
    let mut k = Account::new(g.clone(), &p);
    deposit(&mut a, &mut k, 300, true).unwrap();
    let old = k.backup();
    let mut b = Account::new(g.clone(), &Phrase::new());
    let z = k.pay(300, &b.receiving_keys(keys_needed(300)), [0; 32], true).unwrap();
    b.accept(&z, true).unwrap();
    let r = Account::restore(g.clone(), &copy(&p), &[old], &[]).unwrap();
    assert_eq!(r.balance(), 300);
    let with_lists = Account::restore(g.clone(), &copy(&p), &[k.backup()], &[b.reconcile_list()]).unwrap();
    assert_eq!(with_lists.balance(), 0);
}
