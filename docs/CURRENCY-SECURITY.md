# How safe is BYTE credit?

Status 2026-12-14. Written
from the code that runs on the devices (byte-mesh, Python node 0.23 and later) and its tests; nothing here is a promise
beyond them. Levels as everywhere: ✅ tested (real tests pass), 🔧 code exists, not tested end to end, 💡 planned.
Deeper material: [`AUDIT-SCOPE.md`](AUDIT-SCOPE.md) (threat model, goals G1-G8, known limits),
[`SECURITY_REVIEW.md`](SECURITY_REVIEW.md) (findings and their state), [`ARCHITECTURE.md`](ARCHITECTURE.md).

BYTE credit is test credit with a fixed supply. There is no blockchain, no mining, no token (decision 14.12.,
`the internal decision log`). Since 14.12. there ARE confirmers with a stake (block 6): an online payment is secure only
with their certificate; the other building blocks stay underneath.

## In one minute

| # | Building block | In plain words | Code | Level |
|---|---|---|---|---|
| 1 | **Signed, numbered receipts** | Every payment is a receipt: «account A pays B this much, this is my payment number n». Only the holder of A's key can sign it, and every number may be used once. Nothing is created after the start: a receipt only moves existing credit, and nobody can spend more than they have. | byte-mesh `mesh/balance.py`, `mesh/crypto.py` (Ed25519) | ✅ `tests/test_balance.py`, Rust `double_spend` tests |
| 2 | **Fraud proof for a double spend** | If the same key signs two *different* receipts with the *same* number, those two receipts together are a proof that anybody can check alone: only the key holder could have made both. The proof spreads to every neighbour like the receipts do. Wherever it arrives, the key is blocked (no further receipt of it is accepted) and neither version of the disputed number counts any more. | byte-mesh `mesh/fraud.py`, `node.py` (`_spread_proofs`) | ✅ `tests/test_fraud.py` 11/11, incl. three real nodes where a proof made in the middle blocks the key everywhere; 🔧 not yet seen on real devices |
| 3 | **Witnesses instead of «a ping answered»** | A device only counts as *online* for the credit when it has fresh, signed list heads («my list of redeemed receipts has n entries, digest d, time t») from at least 3 different neighbours (never fewer than 2), younger than 90 s. After a payment without a chip arrives, neighbours are asked «do you hold the same version?»; each answers with a countersignature, and a different version becomes a fraud proof at once. | byte-mesh `mesh/witness.py`, `node.py` (`online`, `_vouch_ask`) | ✅ `tests/test_witness.py` 6/6 (four real nodes: two witnesses wait, three accept and countersign); 🔧 not yet on real devices |
| 4 | **Keys encrypted at rest** | The secret keys of a device are no longer plain text in `keys.json`. They sit in one encrypted blob (ChaCha20-Poly1305); the blob key comes from Windows DPAPI (bound to the Windows user), a device secret (Linux, Android) or a passphrase. A copied data folder (backup, cloud sync, a copied phone) alone no longer gives away the account. | byte-mesh `mesh/keystore.py` | ✅ `tests/test_keystore.py` 7/7 |
| 5 | **Two classes: Secure vs. Offline payment** | A payment is *secure* only when the recipient checked it online against the list (3 witnesses) or it came from a real chip. Everything else is an *offline payment · unconfirmed*: it is shown apart (amber clock), never counts as balance, cannot be spent on, and turns secure by itself at the next online check (green shield). The sender is warned before sending without an online check and sees the class of every payment in the history and the chat (decision 14.12.). | byte-mesh `mesh/balance.py` (`available`, `pending_in`, `confirm_online`), `node.py` (`pay_out`, `pay_ok`, `pay_check`); byte-app `ui/sendbyte.js` `PayState`, `ui/mychat.js` | ✅ `tests/test_payment_state.py` 3/3 (ledger + four real nodes), byte-app `tools/sendbyte_test.py` 42/42 (three real nodes, both classes on screen); 🔧 not yet on real devices |

| 6 | **Confirmers with a stake: certified before acceptance** | Anybody can lock BYTE of their secure balance as a *stake* (Wallet > Confirmers; unlocking takes 21 days). From the next epoch (10 minutes) on, that account confirms payments: the payer's node asks the confirmers over the mesh, each signs a receipt's slot (payer + number) at most once, and signatures of confirmers holding *more than 2/3 of the stake* form a *certificate* that travels with the payment. The recipient shows **Secure · N confirmers** at once, also without witnesses; without a certificate the payment is an offline payment until one arrives. Two versions of one slot can never both reach 2/3 while the attacker holds less than 1/3 of the stake; a confirmer that signs both loses its stake (self-contained proof, spread like fraud proofs). Every epoch the confirmers certify a checkpoint; the receipts before it are deleted everywhere (who paid whom disappears, balances stay). Start phase: until the first stake, block 3 decides (decision 14.12.). | byte-mesh `mesh/notary.py`, `mesh/balance.py` (`stake`, `vote_for`, `accept(cert)`, `adopt_checkpoint`), `node.py` (`collect_cert`, `/api/stake`); byte-app `ui/stake.js` | ✅ `tests/test_notary.py` 10/10, `tests/test_notary_nodes.py` 6/6 (six real nodes: certificate of 3 confirmers, double spend gets at most one certificate, committee change at the next epoch, checkpoint); app against real nodes (internal test notes); ✅ REAL DEVICES 14.12. (0.39 build 6aa8e78/03f52b0 on PC, the laptop, phone A; (internal test notes): PC -> the laptop 40/40 certified, 48.5/s with one confirmer and 25.3/s with the committee of three (PC holds 99.8 % of the stake, its own vote is enough); the laptop -> PC 20/20, 7.8/s, certificates of 2-3 confirmers (vote over Wi-Fi 116 ms mean); phone A -> PC 10/10, 7.0/s; the two start payments made before the committee turned secure by the recipients' own ask ; checkpoint of epoch 2995473 certified by the PC and adopted on the laptop and phone A (42 receipts kept, older deleted) |

Checked again 2026-12-14 for this page: `python -X utf8 -m unittest tests.test_fraud tests.test_witness
tests.test_keystore` in byte-mesh: **24 tests, OK**.

## How a double spend is caught

```mermaid
sequenceDiagram
 participant M as Mallory (copied wallet)
 participant B as Bob
 participant C as Carol
 participant N as Neighbours
 M->>B: receipt #7: 50 BYTE to Bob (signed)
 M->>C: receipt #7: 50 BYTE to Carol (signed, other content)
 Note over B,C: offline, each sees only one version
 B->>N: list of redeemed receipts (gossip)
 C->>N: list of redeemed receipts (gossip)
 Note over N: two versions of #7 from one key = fraud proof
 N->>B: proof
 N->>C: proof
 Note over B,C,N: Mallory's key is blocked everywhere the proof arrives;<br/>no new receipt of it is accepted
```

## The honest limit: caught afterwards, not prevented in the moment

- **Detection and blocking happen afterwards.** Two receivers who are offline at the same moment can both accept the
 same number once. The double spend surfaces as soon as their lists meet (directly, through any neighbour, or in a
 countersignature answer), and from then on the key is worthless. It is not stopped in the very second it happens.
- **Who bears the loss is not decided yet.** A receiver who already recorded one version keeps it (shown as disputed,
 not clawed back); the proof stops the future, not the past (`AUDIT-SCOPE.md` limit 2).
- **An offline payment is not money yet.** Until the online check it is shown apart and cannot be spent; the receiver
 who accepts goods for it bears the risk knowingly (the app says «Offline payment · unconfirmed»). The payer's money is
 gone either way; what the payer sees is whether the recipient has confirmed it.
- **Offline protection in the moment needs a chip.** With a hardware counter (today only the PC's TPM purse,
 byte-mesh `docs/TPM-PURSE.md`, ✅ PC only) a number cannot be reused at all. Phones and laptops are software vaults:
 between strangers offline only the after-the-fact proof protects them.
- **Witnesses are network attachments, not people.** Since 15.12. witnesses count like relays, one per network
 attachment (three devices of one attacker on one hotspot = one witness, F18 fixed); an attacker with three separate
 internet connections still makes three. With a stake in the network the confirmers decide, not the witnesses.
- **Confirmers fixed 15.12. (night shift):** a forged checkpoint can no longer smuggle in an uncovered stake, an unlock
 always takes the full 21 days, and nobody outside can get an honest confirmer slashed by asking for far epochs
 (byte-mesh `docs/NOTARY.md`, section «Fixed in the night shift»).
- **Keys at rest** protect a copied folder, not a device where malware runs as the same user. Without the 12 words, a
 lost Windows profile or device secret means a lost account (decision 11.12.; `RECOVERY.md`).
- **Gossip is public inside the network:** every node sees every receipt (`SECURITY_REVIEW.md` F13).
- **No independent audit yet.** Everything was written and tested by the owner's own agents; an audit is prepared
 (`AUDIT-SCOPE.md`), not ordered.

## What a relay sees of a payment

A payment over relays is an onion like every other request: each relay opens only its own layer and passes the rest on.
It cannot read or change the amount or the receiver (`AUDIT-SCOPE.md` G8, `tests/test_payment_fee.py`,
`tests/test_privacy.py`). Directly connected devices pay no fee at all; relays take their wage (1 BYTE per relay at
1:1, nothing when the relay wage is 0 = Free; byte-mesh `docs/PRICING.md`).
