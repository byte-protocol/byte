# BYTE: audit preparation (threat model and review scope)

Status 2026-12-14. This document
prepares an external security audit of the BYTE currency layer. **No audit has been ordered**; that costs money and
needs the owner's explicit yes. It names what an auditor would get, what the system promises, what it does not promise,
and where the known gaps are. Decision of 14.12.: no blockchain or token binding for now (`the internal decision log`,
analysis (internal test notes).

The same in plain words for everyone: [`CURRENCY-SECURITY.md`](CURRENCY-SECURITY.md).

Levels as everywhere in BYTE: ✅ tested (real tests pass, or seen on real devices), 🔧 code exists but not tested end to
end, 💡 planned.

## 1. What is in scope

| Layer | Code | Tests (2026-12-14) |
|---|---|---|
| Keys, signatures, sealing | byte-mesh `mesh/crypto.py` (Ed25519, X25519, HKDF, ChaCha20-Poly1305 from `cryptography`) | used by every test |
| Keys at rest | byte-mesh `mesh/keystore.py`, `node._load_keys` | `tests/test_keystore.py` 7 |
| Neighbour link (handshake, join key, heartbeat) | byte-mesh `mesh/link.py` | `tests/test_mesh.py`, `tests/test_ways_off.py` |
| Account ledger: genesis, receipts, acceptance rule, gossip list | byte-mesh `mesh/balance.py` | `tests/test_balance.py` 3, `tests/test_payment_fee.py` 8, `tests/test_tpm_purse.py` 15 |
| Fraud proofs | byte-mesh `mesh/fraud.py`, `balance.py` (`proofs`, `blocked`, `_conflict`), `node.py` (`_proofs`, `_spread_proofs`) | `tests/test_fraud.py` 11 (unit, ledger, three real nodes) |
| Online notion (witnesses) and countersignatures | byte-mesh `mesh/witness.py`, `node.py` (`online`, `_head`, `_vouch_ask`, `_vouch_reply`) | `tests/test_witness.py` 6 (unit, four real nodes) |
| TPM purse (the one chip that exists) | byte-mesh `mesh/tpmchip.py`, `mesh/tpmproof.py`, `tools/tpm_helper/`, `docs/TPM-PURSE.md` | `tests/test_tpm_purse.py` 15, live attack 11.12. (see `SECURITY_REVIEW.md`) |
| Payment over relays (onion, flat price, invoices) | byte-mesh `mesh/node.py` (`_data`, `_relay`, `_accept_payment`, `_invoice`, `_payment_received`), `mesh/pricing.py` | `tests/test_payment_fee.py`, `tests/test_relay_price.py`, `tests/test_invoice_replay.py` |
| Rust core (reference, not on the devices) | byte `src/` (`balance.rs`, `vault.rs`, `coins.rs`, `node.rs`, `link.rs`) | `cargo test --release` 103 (14.12., assistant report c0e0) |

Out of scope for a first audit: the browser view and hosted pages, the chat, Bluetooth/sound/phone ways, the Android
attestation path (not integrated, `SECURITY_REVIEW.md` F2), the ESP32 firmware, the desktop installer. They have their
own findings in `SECURITY_REVIEW.md`.

## 2. Actors and assumptions

- **Owner of a device**: runs the node and the app on PC, laptop or phone. May be careless (backups, cloud sync, a copied
 phone), is not an attacker against himself.
- **Neighbour**: any node linked over Wi-Fi, hotspot, Bluetooth, cable or the internet (own devices only). Knows the join
 key of the test network. May lie in every message.
- **Relay**: a neighbour that forwards onions and earns BYTE. Sees sizes and timing, not content (onion), not both ends
 (from 2 relays on; a single relay knows both ends, byte-mesh `docs/PRIVACY.md`, corrected 14.12.).
- **Thief / cloner**: holds a copy of a device's data folder (backup, sync, stolen phone) or a modified app.
- **Attacker with many node ids**: node ids are free; one person can run any number of nodes (Sybil). Nothing in the
 protocol stops that yet beyond the network-attachment rule for relays (`node._net_tag`) and the own-devices group.
- **Operator**: the holder of the release key (`update.RELEASE_PUB`) and the genesis of the test network. Trusted for
 updates and for the fixed supply; cannot move anybody's balance.

Assumptions the design relies on: Ed25519/X25519/ChaCha20-Poly1305 are sound; the TPM of the PC refuses a reused
counter; the OS keeps one user's DPAPI secrets from another user; an attacker cannot read the memory of a running node.

## 3. Protection goals

| Goal | Mechanism | Level |
|---|---|---|
| G1 Nobody spends what he does not have | receipts signed by the account key, coverage check against the gossip list, no overdraft | ✅ `test_balance.py`, Rust `double_spend` tests |
| G2 A double spend between strangers is detected and the key is useless afterwards | fraud proofs: two receipts of one number = self-contained proof, spread like receipts, key blocked everywhere the proof arrives, neither version accepted any more | ✅ `test_fraud.py` (three real nodes); 🔧 not yet seen on real devices |
| G3 «Online» means several independent lists agree, not «a ping answered» | signed list heads from K distinct nodes (default 3, never below 2) within 90 s; the ping is display only | ✅ `test_witness.py` (four real nodes); 🔧 not yet on real devices; limit: K ids are not K people |
| G4 A received receipt without a chip is confirmed by neighbours before the money moves on | countersignatures («vouches») per receipt, up to 16, signed by the neighbour's node key; a differing version answers a fraud proof | ✅ unit + four nodes; record only, not a consensus |
| G5 Offline payments are safe when the payer has a chip | TPM purse: counter in the TPM, proof per number, history travels with the payment | ✅ PC only (`test_tpm_purse.py`, live attack 11.12.) |
| G6 The data folder alone does not give away the account | `keys.json` version 2: seeds inside a ChaCha20-Poly1305 blob, key from DPAPI (Windows), a device secret (Linux/Android) or a passphrase; public ids in the clear | ✅ `test_keystore.py`; limit: root/same user on the same device still reads it |
| G7 Nothing is created after genesis | fixed allocation signed by a one-time key, every receipt moves existing balance | ✅ |
| G8 A relay cannot alter or read a payment | onion per hop, end-to-end sealed destination layer | ✅ `test_payment_fee.py`, `test_privacy.py` |

## 4. Known limits (to be stated to the auditor, not hidden)

1. **Sybil**: K witnesses can be K network attachments of one attacker (K internet connections, or K Bluetooth devices
 next to the victim). Since 15.12. witnesses count per network attachment like the relays (F18 fixed); own devices count
 each on its own (they are the owner's, never the attacker's). Once anybody holds a stake, the confirmers' certificate
 decides, not the witnesses.
2. **Who bears the loss** after a proof: both holders keep what they recorded; the proof only stops the future. Decided
 on 11.12. («no ban list»); the proof is the refinement, the loss rule is still open.
3. **Chip only on the PC** (TPM). Phones and laptops are software vaults: between strangers offline, nothing protects
 them beyond G2 after the fact.
4. **Keys at rest** protect against a copied folder, not against malware running as the same user on the same device.
 Losing the Windows profile or the device secret without the 12 words = account gone (decision 11.12.; the desktop
 app's 12 words are the backup, `RECOVERY.md`).
5. **Proof store bounded** (1024 proofs). A full store keeps working and drops new proofs (counted in `fraud.dropped`);
 proofs about accounts this list never saw funded are not kept, which bounds a flood of worthless pairs.
6. **Gossip is a public ledger** (`SECURITY_REVIEW.md` F13): every node sees every receipt of the network.
7. **No external audit yet**; everything here was written and tested by the owner's own agents.
8. **LIST_MAX wall (F17)**: a node sends its whole list of redeemed receipts on connect; the receiver refuses any list
 longer than 4096 entries entirely («list too long»). From the 4097th receipt in the network, honest nodes stop
 reconciling. Pinned: byte-mesh `tests/test_security_gaps.py` G1 (today: 4097 → 0 taken; wanted test = expected failure).
9. **Witnesses on one hotspot (F18): fixed 15.12.2026 (task 096e).** Three devices of one attacker on the same hotspot
 were three node ids and made the victim «online». Now the relays' network-attachment rule (`node._net_tag`) applies to
 witnesses: one hotspot = one witness. Pinned: `test_security_gaps.py` G2.
10. **Leaked chip key (F19)**: the TPM purse prevents offline double spending only while the AK key stays in the TPM; with
 the AK key in software one number is proven twice and two offline recipients both accept. Coverage still bounds it to
 the payer's real balance (no money from nothing; the Rust account vault would mint, `byte/tests/stress_test.rs` R1).
 Pinned: `test_security_gaps.py` G3 (residual risk, recorded as such).

## 5. What an auditor would receive

- The repositories `byte` (core, docs), `byte-mesh` (the code that runs on the devices), read-only, private.
- This document, `SECURITY_REVIEW.md` (findings F1-F16 with status), `ARCHITECTURE.md`, `RECOVERY.md`, byte-mesh
 `docs/TPM-PURSE.md`, `docs/PRICING.md`.
- The test suites and how to run them: byte-mesh `python -I -X utf8 -m unittest discover -s tests`, byte `cargo test --release`.
- A lab setup: several nodes on one machine over 127.0.0.1 (as in the tests), no real devices needed for the ledger layer.
- Nothing online, no account at any service: the review happens on the auditor's own machine from a private copy.

## 6. Not decided, not ordered

Ordering the audit (money), choosing the auditor, publishing the result: the owner decides. Until then this document is
kept current with the code (rule «documentation in the same step as the code»).
