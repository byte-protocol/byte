# Backup and Recovery: Wallet and Account (2026-12-10)

Owner's decisions of 2026-12-10:
- 06:12: Variant A and the two-part split.
- 06:19: The core stays as it is.
- 06:23: The network stores nothing extra. The backup lives on the owner's own devices.

Code: `module/account` (separate crate `byte_account`, outside the core). Tests: `module/account/tests/recovery.rs`. This chapter does not change the core (`src/`, `tests/`, `Cargo.toml`).

*Status levels: ✅ working (really tested) · 🔧 in development (code started, untested) · 💡 planned (idea only); legend in the [README](../README.md#status-levels).*

**Levels:** ✅ working: the account module (derive keys from 12 words, encrypted backup on your own devices, moving between wallet and account), 27 tests pass. 🔧 in development: wiring this 12-word module into the apps (the node serves its own backup words and restore instead: `/api/account/words`, `/api/account/restore`, byte-mesh `mesh/words.py`, tests pass 2027-01-01; no restore on a real device recorded yet), paper QR of the phrase. 💡 planned: nothing else is promised here.

## 1. Two places for balance in the same app

| | **Wallet** | **Account** |
|---|---|---|
| What it is | Coin vault in the chip (`byte_core::coins`), one-time keys | ordinary wallet **without a chip**; its keys come from 12 words |
| Pay offline | yes (chip rule) | no, only with a connection to the BYTE mesh (a village mesh without internet also works) |
| Device lost | **gone, like cash** | back with the 12 words and the backup |
| Core rule | valid offline with an attested chip | without a chip it counts only after the check against the reconciliation lists (a cheque) |

**Back and forth** means: send normally to your own other address.
- `top_up`: account to wallet. The account pays to fresh one-time keys of the own chip.
- `deposit`: wallet to account. The chip pays to fresh keys of the account.

Both are ordinary spends where the sum of outputs equals the sum of inputs. No coin is created, and nothing exists twice.

## 2. Why variant A (cash principle) and not B (refund after a deadline)

The owner's objection : a recovery must not become a path to fraud.

- **B, refund after a deadline (e.g. 90 days):** the owner spends offline, then reports "lost" and has the rest reissued.
 - What was spent offline may show up only after the deadline. A village that does not reconcile for more than 90 days is enough for that.
 - The fraudster gains everything that does not show up within the deadline. The protocol cannot bound this amount.
 - B would also need an authority that issues new coins. That contradicts the fixed supply and "only the genesis creates coins".
- **A, cash:** coins in the lost chip are gone. The reachable supply shrinks and never grows. There is no fraud path via a loss report, because there is no loss report.

**Residual-risk calculation for B:**
- Per fraud case, exactly as much new money is created as the owner spent offline before the loss report and that has not shown up outside by the end of the deadline.
- Test `variant_b_refund_would_grow_the_supply`: 300 in the chip, of which 250 offline into the village, then reported "lost". B refunds 300, and the sum of all wallets is 1250 instead of 1000.
- Example: 1 % of 1000 users cheat once a year with 100 BYTE each. That yields 1000 BYTE of new money per year.
- A longer deadline only reduces the cases with villages that reconcile often. A village that does not reconcile for a long time is never covered. And the deadline locks out honest users for exactly as long.

| Variant | Chip coins on loss | Fraud via loss report | Total supply | Built |
|---|---|---|---|---|
| A: cash | gone | impossible | shrinks at most | yes |
| B: refund after 90 days | rest returned after the deadline | possible, open-ended upward | can grow | no, only calculated (test) |
| **A + account (decision)** | chip gone, account back with 12 words | impossible | shrinks at most | **yes** (`module/account`) |

Anyone who wants to protect balance puts it in the account. That is the precaution.

## 3. The 12 words

- List and checksum per BIP39: 12 English words, 128 bits of randomness and a 4-bit checksum.
 - Upper and lower case and spaces do not matter.
 - A wrong word is usually caught by the checksum, and so is a wrong order (about 15 of 16 cases).
- For paper there is a QR content: `byte-account:1:<12 words>` (`Phrase::qr_text`).
- Derivation: BIP39 seed (no password), then HKDF-SHA256. Key number *i* is Ed25519 from `HKDF(seed, "BYTE-account-key", i)`.
 - The same words always yield the same keys.
 - The keys cannot be linked from outside.
- The 12 words restore **only the account**, never the chip coins.

## 4. Backup and recovery (decision)

**Backup** (`Account::backup`):
- Content: the wallet state, that is the origin of all own coins, all own spends and the key counter. Keys are not included.
 - The own spends must be included: otherwise a recovery, even together with an older backup, would see an already spent coin as present (finding of the verifier, test `old_and_new_backup_together_revive_nothing`).
- Encryption: ChaCha20-Poly1305, the key comes from the 12 words.
- After every account booking, the app sends it to the own devices (PC, second phone), and on request to trusted contacts.
- Without the 12 words it is unreadable, and a modified backup is detected (test `backup_at_trusted_contact_unreadable`).

**Recovery** (`Account::recover`):
1. Enter the 12 words, derive the keys again and open the backup.
2. In addition, if reachable, the reconciliation lists that nodes keep **anyway**. They show what was spent or received since the last backup.
 - Receipt after the last backup: test `receipt_after_the_last_backup`.
 - Spends since the backup: test `old_backup_revives_nothing_twice`.
3. The search goes through the keys in order and stops after 20 unused ones in a row (`GAP`).
4. Then the key counter advances by 20. This way a key that was already handed out after the last backup (for example for an open invoice) is not issued a second time (test `no_key_twice_after_recovery`).
5. A damaged copy is skipped as long as another one can be opened. If none can be opened, there is an error (wrong words or all copies modified).

**The network stores nothing extra for accounts.** An account payment is an ordinary spend like any other. There are no balances in the network and no stock files.

**An old backup creates nothing.** Without lists, an old backup may show too much. Anyone who pays from it fails at the first recipient who knows the lists (`Error::DoubleSpend`), as with any wallet without a chip.

## 5. When is an account booking final? Separated parts of the mesh (addendum)

**Provisional:** the recipient is connected to the BYTE mesh and has checked against its lists. It accepts, as the core rule provides for payments without a chip.

**Final for a device (`Maturity`, app logic, stored only locally):**
1. The device has seen **exactly this booking** in a list from a **reconciliation with the outside**. If it knows it only from the village mesh, the waiting period does not start (test `maturity_only_for_booking_seen_outside`).
2. At a further reconciliation with the outside, at least **1 hour** later (`MATURITY_TIME_S`), no conflict is known.

Only then does this device accept coins from the account offline too (`accept_offline`, calls the core's `accept(p, true)`). Before that, they are a cheque.

**Separated parts of the mesh:** a reconciliation only inside the village mesh does not count for the waiting period. In the village an account booking therefore stays provisional until the village reconciles with the outside once.

**Double booking across separated parts (honestly):**
- **Who can do it?** Only someone who has the 12 words, that is the owner on two devices or a thief.
- **It cannot be prevented.** He can spend the same coin in the city and in the cut-off village, and both parts accept provisionally. Preventing this would need a consensus or confirmers, and the owner ruled those out.
- **It is detected immediately** when the parts reconnect. The two spends of the same coin are proof. Both strands are then blocked, and "final" no longer applies.
- **Damage:** at most the account balance. The recipients of the double booking bear it. Who lifts the block is open, as before.
- **Even "final" is no guarantee** if a part was completely cut off the whole time (test `separated_mesh_parts_double_booking_is_detected_not_prevented`).
- **Recommendation for large amounts:** deliver only once the booking is final.

## 6. Theft (honestly)

**Wallet:** whoever has the unlocked phone spends the chip coins offline like cash. Only the app's device lock protects against this, for example a fingerprint before every payment. The protocol does not protect here.

**Account:** the owner takes a new device with the 12 words and the backup and moves everything into a new account with new words (`migrate`).
- If he is faster than the thief, the thief fails at every recipient who knows the lists.
- If the thief is faster, the account is empty.
- That is why the 12 words never belong on the phone itself. The app holds only the derived keys, protected by the device lock.

Tests: `theft_wallet_and_account` (both orders).

## 7. Data volume (addendum, measured)

Measurement: `cargo test --release --test recovery measurement -- --nocapture` in `module/account`.

| Quantity | Value |
|---|---|
| Account spend (1 coin in, amount 37 + change), binary form | 512 B |
| identically shaped chip spend, binary form (chip attestation per input) | 575 B |
| Account payment with full origin (binary / JSON) | 1120 B / 4252 B |
| the same, shortened (the recipient knows the origin) | 512 B / 1946 B |
| extra storage per account payment on the nodes | **0 B** (ordinary spend, no balances) |
| encrypted backup on own devices (11 coins after 7 bookings, JSON) | 10,198 B |

**Projection** for 1000 users with 10 payments a day over a year (3.65 million payments):
- For accounts the network needs **0 B extra**.
- The backup lives only on the own devices. It grows with the origin of the own coins and with every own account spend (about 2 kB as JSON, 0.5 kB binary). An account with 10 bookings a day would thus reach about 7 MB of JSON a year, about 2 MB binary, on the own PC.
- What the network keeps today **independently of the account** (full spends in the provenance book) would be about 3.65 million x 0.5 kB = 1.9 GB per node per year. This is an open point of the core ("compact list" in `docs/COINS.md`), not of the account.

The idea with stock and epochs (addendum) is **not implemented**, following the owner's decision .

## 8. UX sketch (for the app agent)

Sketch: `docs/app/sketches/11-account-backup.svg`. Completely simple, never type IDs:

1. **Create account:**
 - The 12 words appear **once**, large and numbered. Screenshots are blocked.
 - Button "Written down". Optionally "Print as paper QR".
2. **Check question:**
 - Three random positions (`Phrase::check_question`). For each position you tap one of four word cards, no typing.
 - Wrong: show the words once more.
3. **Back and forth:** two large tiles, "Wallet" (offline, chip symbol) and "Account" (cloud/network symbol).
 - Choose an amount and swipe from one tile to the other.
 - Without a connection the account tile is gray with "only with network".
4. **Recover:**
 - "Scan paper QR" or pick the words one by one with a suggestion list (unique after 3 letters).
 - Then the app fetches the backup from the PC, the second phone or a trusted contact (pairing as in S8, no typing an address) and shows the balance.
5. **Hints without jargon:**
 - "Wallet = cash: phone gone, money gone."
 - "Account = recoverable with 12 words, only with a network."
 - "Put large amounts in the account."

**Handover to the app agent :** the concept contains S9 "Backup" and section 8.2 "Device lost: like cash". Both still apply to the wallet. New are the account tile, the backup of the account state to own devices after every booking, and screens 1 to 4 above. I did not change the file `docs/app/BYTE-APP-CONCEPT.md`.

## 9. Independent review (2026-12-10)

A dedicated review agent attacked the module with throwaway tests.

- **No path creates balance.** Forged lists from foreign nodes can neither empty nor fill an account, because entries are kept per coin and key, as in the core (test `wrong_spend_from_a_foreign_node_does_not_empty_the_account`).
- **Fixed:**
 - Old and new backup together let a spent coin come back to life.
 - The maturity started without having seen the booking outside.
 - After recovery a key was issued a second time.
 - A damaged copy aborted the recovery.
 - There is now one test per finding.
- **Remains open (low):**
 - If acceptance fails in `top_up`, `deposit` or `migrate`, the function does not return the already signed payment. The app then has to fetch it again; the spend is in the payer's list.
 - `Account::accept` reports `Replay` if the same payment already arrived via a list. The balance is still correct, as in the core.

## 10. Open

- **Node (`node.rs`):** the node must report "reconciled with the outside" to the maturity logic. Today there is only the switch `set_online` for this. This belongs to the network work.
- **Real storage of the backup:** pairing to a PC, phone or trusted contact; transport, storage location and cloud are still missing.
- **Key in the device:** in the prototype the seed sits in memory. In the app it belongs in the keystore, unlocked by fingerprint, even when the account runs without the chip rule.
