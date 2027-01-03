# Coin vault: coins with a single-use key (software simulation, 2026-12-10)

Owner decision (recommendation from `docs/research/BUILT-IN-CHIPS-OFFLINE.md`, section 7):
BYTE balance offline as **coins with a single-use key** instead of an account. Code: `src/coins.rs`,
tests there and in `tests/coins_sim.rs`. The account vault (`src/vault.rs`) stays alongside for now;
the node (`src/node.rs`) still uses it (see "Open").

*Status levels: ✅ working (really tested) · 🔧 in development (code started, untested) · 💡 planned (idea only); legend in the [README](../README.md#status-levels).*

**Levels:** ✅ working: the coin vault in the software simulation (tests in `src/coins.rs` and `tests/coins_sim.rs` pass). 💡 planned: a one-use key in a real hardware chip (no tested device qualifies) and using the coin vault in the node.

## Rules (unchanged)

- Fixed supply: only the genesis creates coins, and it does so in the first vault. After that, in every
 spend the sum of outputs = the sum of inputs.
- No negative balance, no credit: you can only spend coins you have.
- Offline, a payment is valid only if **every** signature of its whole provenance comes from an
 attested single-use key. Otherwise it is valid only after the online check.
- Reconciliation by gossip during DISCOVER/OFFER/CONNECT. No confirmers, no amount limits,
 no extra hardware, no vendor.

## Building blocks

- **Coin:** Value 2^level (a power of two, up to 2^127). Each coin belongs to its own
 single-use key in the chip (Android `setMaxUsageCount(1)`).
- **Spend** (the receipt in the coin model): Inputs are coins, each signs the
 spend exactly once. Outputs are new coins to fresh keys.
- **Denominations and change:** An amount x goes to the recipient as the binary decomposition of x
 (e.g. 300 = 256+32+8+4, so 4 coins). The remainder goes back to new keys of the payer as a binary
 decomposition. Beforehand the recipient supplies `keys_needed(x)` fresh
 keys (= the number of ones in x). That is the necessary back and forth.
- **Splitting and consolidating:**
 - Splitting happens by itself when paying: a 512 coin pays 300 and gives 212 as change.
 - `consolidate` exchanges many small coins for the binary decomposition of the balance. Afterwards
 the vault has at most 128 live coins, usually far fewer. This is necessary because the
 chip memory (RPMB) holds only a few live keys.
- **Single-use key:** Once it has been used, the chip refuses a second signature.
 Restoring an app backup does not help either: the coin list comes back, but the
 key stays used up (test `chip_refuses_second_signature_even_after_restore`).
- **Single-use credential:** It simulates key attestation. Offline it is valid only with three things:
 a root from the genesis, a genuine signature and `one_shot_in_chip`.
 - `one_shot_in_chip` corresponds to `USAGE_COUNT_LIMIT=1` in the hardwareEnforced list.
 - Devices are named after the traffic light of the measurement app: `Chip` (green), `SoftwareLimitOnly` (yellow,
 e.g. phone C) and `NoChip` (red).

## Who brings BYTE into an offline community (addendum, owner)

The bringer must be secured. Their first coins therefore come from an
**attested single-use-key vault** and carry their **provenance chain back to the genesis** with them.

**How a recipient recognizes offline whether a coin is safe** (`verify_payment`, result `true`):

1. Every spend in the chain is correctly signed, namely by the key of the coin it spends.
2. Each of these signatures has a single-use credential with `one_shot_in_chip`, issued by a
 root from the genesis. Since spend format v2 (2026-12-11) the digest of each credential is part of
 the signed bytes, so a relay cannot strip it and downgrade the payment to "online check only"
 (same pattern as security review F4; test `coins::tests::f4_coin_credential_strip_breaks_signature`).
3. In every spend the sums are equal, and no coin is spent twice in the chain.
4. The chain ends at the genesis spend, which the genesis one-time key signed.

If even a single link has no chip (yellow or red), the result is `false`. Then the
payment is valid only after the online check, and that stays so for the whole strand.

Test: `village_rarely_online` (the bringer gets coins from the world, `verify_payment` = `true`,
then 12 village phones) and `provenance_checkable_offline_up_to_the_genesis` (30 hand-overs).

## Double spend: only the affected strand is marked

If a chip is broken, the same coin can be spent twice. Offline every recipient accepts that;
this is the residual damage of a chip vulnerability.

At the next reconciliation there are two valid spends of the same coin with the same key.
That is a **proof** (`proofs`). Exactly these two spends are marked (`disputed`):

- Every coin whose provenance contains a marked spend is disputed, that is,
 the follow-up payments of this coin (`disputed_coins`).
- All other coins stay valid, even with the same owner.
- Whoever knows the proof no longer accepts payments from the disputed strand. The proof
 spreads by gossip.
- How a disputed strand is resolved later (who bears the loss) has not been decided.
 Without confirmers it stays blocked for now.

Test: `broken_chip_is_detected_in_reconciliation_only_the_strand`. The 64 coin is spent
twice, a clean 1 coin with the same recipient stays valid and can be passed on.

## Rarely online instead of fully offline (addendum, owner)

The goal is "rarely online": Every connection to the outside should **automatically in the background**
take part in the reconciliation for the whole local network, even an expensive, short or narrow one (data call,
SMS, satellite). In addition there is a "reconcile now" button. In the village the result then spreads
by gossip.

**In the code (`coins.rs`):**

- **Provenance book:** Every vault remembers which spends it has already verified back to the genesis.
- **State:** From it comes `state`, a list of short IDs with 16 bytes per spend (`SHORT_ID_LEN`).
 Until 11.12. they were 8 bytes: with about 2^32 hash attempts a double spender could give a second spend
 the same short ID as the first, and reconciliation then never forwarded it. With 16 bytes that costs
 about 2^64 attempts (test `coins::tests::n3_short_id_prefix_collision_still_reconciled`).
- **Reconciliation as a delta:** `reconcile_for(partner_state)` sends only what the partner is missing.
 `reconcile_learn` checks what was learned and enters it in the book as soon as the provenance is complete.
- **Shortening history:** `Payment::shorten(recipient_state)` leaves out what the recipient has already
 verified. If something is still missing, it rejects (`Proof`), never wrongly accepts. No party has to
 confirm anything: every device has verified for itself.

**Measurement** (`village_rarely_online`, release run): 12 chip phones, 36 payments over 3 days,
gossip among neighbors in the evening.

| Quantity | Value |
|---|---|
| Payment with full provenance | about 8000 bytes |
| the same payment shortened (recipient already knows the rest) | about 1250 bytes |
| first reconciliation of the village with the outside (both directions, about 50 new spends) | about 36,100 bytes |
| Reconciliation with nothing new (just the two states, 16 bytes per short ID) | 1696 bytes |
| one spend in binary form | about 700 bytes |

**Estimate for a village:** 300 people pay 3 times a day each. That is about
900 spends per day.

- **Full reconciliation after a week:** 6300 × 700 B ≈ 4.4 MB. Over a data call at
 9.6 kbit/s that takes about an hour. Over satellite or mobile it is fast.
 By SMS it does not work.
- **Compact list (next step, not yet built):** For detecting double spends,
 24 bytes per spent coin are enough (8 bytes coin + 16 bytes spend, the spend part as long as a short ID).
 With about 2 inputs per spend that is 6300 × 48 B ≈ 300 KB per week upstream.
 - Downstream, only entries for coins the village has are needed. For that the village sends along a
 Bloom filter of its coins: for 20,000 coins and a 1% error rate about 24 KB.
 - Full spends (700 B) are needed only as proof in a conflict, and when coins leave
 the village.
 - Calculated daily: about 43 KB upstream and a few KB downstream. That fits in a short
 data call. By SMS (140 B) it would be about 300 messages, so only in an emergency.

**Trigger:** Every connection to the outside and the "reconcile now" button. Belongs in the node
(`node.rs`) and is **not yet wired up** there, see "Open".

## Open

- **Switch the node to coins:** Gossip and acceptance still run over the account receipts
 (`vault.rs`). Where needed, they should use `CoinVault`, `state`, `reconcile_for` and
 `reconcile_learn`, as well as the trigger "connection to the outside".
- Compact 16-byte list and Bloom filter for the outside reconciliation (see above).
- Real Android vault:
 - The measurement app (`android/messapp`) shows whether a phone is green.
 - The phone C is yellow: the second signature fails, but only because Android software
 refuses it. `USAGE_COUNT_LIMIT` appears in neither of the two attestation lists.
- A provenance that once passed through a device without a chip stays invalid offline. Without
 confirmers there is no clean checkpoint for this.
- Whether and how a disputed strand is resolved is up to the owner.
