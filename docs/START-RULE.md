# The start rule: how the BYTE main network begins and how BYTE come into existence

Status of December 2026. This page is the plain-language summary of the rules that are implemented in the node
(byte-mesh `mesh/reward.py`, `mesh/lottery.py`, `mesh/rounds.py`, `mesh/fairnet.py`, `mesh/notary.py`, `mesh/names.py`).
![The issuance rule: the reward of a round halves 32 EB, 16 EB, 8 EB until exactly 1 YB is minted after 17 months, then stays at 1 EB a round for ever; circulation and growth a year](issuance-halving-rule.png)

The rule itself with every number and the attack simulations: byte-mesh [`docs/REWARD.md`](../../byte-mesh/docs/REWARD.md);
the network bootstrap: byte-mesh [`docs/MAINNET.md`](../../byte-mesh/docs/MAINNET.md); the plan and the disclosure at the
public start: [`GENESIS-DISTRIBUTION.md`](GENESIS-DISTRIBUTION.md). Levels as in [`STATUS.md`](STATUS.md).

## 1. One sentence

BYTE starts with nothing in circulation and mints a reward that halves (32 EB, 16 EB, 8 EB per round of 1000 seconds, an era every 20,000 rounds) until exactly 1 YB exists and then stays at 1 EB a round for ever, to the devices that relay
paid traffic and to the accounts that stake, with no upper bound since 0.133 («supply:halving:32EB/20000/1YB/1EB/1000s»; 1.585 ZB cap with «supply:2^80/2^16» in 0.125–0.131, 6.338 ZB with «supply:2^82/2^16» in 0.122–0.124, 21 YB before), with no founder share, no premine, no sale and no special account.

## 2. The genesis block

| | Rule | Level |
|---|---|---|
| Content | name = `BYTE \| <date and time> \| <headline of the day>`, hashed into the network id; a one-time issuer key that is discarded; a thank-you to Satoshi | ✅ `mesh/fairnet.py`, `tests/test_fairnet.py` |
| Allocation | **none**. A block that gives anything to anyone is refused by every node (`fairnet.check`) | ✅ |
| Cap | `max_supply` is written into the block in its own unit and rule: **`null` (no upper bound)** with «units:8 | supply:halving:32EB/20000/1YB/1EB/1000s» (every block since 0.133: exactly 1 YB after 45,000 rounds, then 1 EB a round for ever), 2^97 − 2^16 units = 1.585 ZB with «supply:2^80/2^16» (0.125–0.131), 6.338 ZB with «supply:2^82/2^16» (0.122–0.124), 21 YB = 2.1 × 10²⁷ units before (byte-mesh `docs/UNITS.md`) | ✅ |
| Round 0 | **3 January 2027, 18:15:05 UTC** (the time of day of Bitcoin's genesis block) | ✅ `reward.START` |
| Separation | the network id is bound into every link key; nodes of two networks never finish a handshake; data of another network move aside, nothing is deleted | ✅ `mesh/network.py`, `tests/test_mainnet_start.py` |

The block bundled in the current builds is a **dress rehearsal** block with the real rules and a start in December 2026.
The real block is cut on the day with the headline of the day; every node that installs that build moves its rehearsal
data aside and starts at 0 on the new network id.

## 3. Issuance

| | Rule | Level |
|---|---|---|
| Round | 10 minutes | ✅ |
| Reward | a rule of the network (byte-mesh `docs/REWARD.md` §37): since 0.133 the **fine halving to 1 YB, then a constant tail**: a round of 1000 s pays **32 EB**, then **16 EB**, then **8 EB** (an era is 2×10⁷ s = 20,000 rounds, 231 days, every halving exact) until exactly **1 YB** is minted (after 45,000 rounds = 17.1 months), then **1 EB a round for ever** (31.5 ZB a year, about 3 % of the circulation a year, falling slowly), never 0, **no upper bound**; Circulation: 0.64 YB after 7.6 months, 0.82 YB after 1 year, exactly 1 YB after 17.1 months, 1.02 YB after 2 years, 1.11 YB after 5, 1.27 YB after 10, 1.59 YB after 20, 1.90 YB after 30; growth a year 3.1 % in year 2, 2.5 % in year 10, 1.7 % in year 30 (the share falls slowly, never to 0); peak 32 EB per 1000 s = 32 PB/s; 0.125–0.131 (§29) 2^80 units a round (12.09 PB at eight decimals), halved every 2^16 = 65,536 rounds (455 days) by an integer shift, total 2^16 × (2^81 − 1) units = 1.585 ZB, every halving exact (main payout about 10 years, 99.6 % after ten, then a very long tail of minimal remainders; last minting round 5,308,415, about 101 years); 0.122–0.124 (§26) 2^82 units a round, 6.338 ZB; older networks 50 EB in era 0, halved every 210,000 rounds (73 eras), one unit a round after the halvings until exactly 21 YB (last minting round 20,579,999) | ✅ `reward.schedule`, `reward.reward`, `reward.emitted`, `tests/test_reward.py`, `tests/test_halving_8990.py` |
| Who mints | nobody signs it: every node derives the reward receipts of a round from its own ledger with the same arithmetic and refuses any other node's version of them (`Ledger.record_rule`, `Ledger.absorb_list`) | ✅ |
| Coverage | a mint receipt must fit inside the reward of its round, and the rule account never pays out more than the cap plus what was paid into it (`Ledger._rule_covers`) | ✅ |
| Circulation | `Ledger.total_supply()` = what the rule paid out minus what was paid into it; shown in the Explorer as «In circulation» next to «Max supply» | ✅ |

## 4. Who receives the reward

| Share | Receivers | Weight | Level |
|---|---|---|---|
| **20 %** | stakers: every account with a locked stake statement from an earlier epoch | the size of the stake (0 allowed) | ✅ `reward.STAKE_PERMILLE`, `notary.stake_weights` |
| **80 %** | relays with a **verified security chip** | a **free minimum lot** of 1 B for every chip place that takes part in the round (0.89, the place lot) plus the wage tickets drawn onto it (see below) | ✅ `lottery.derive`, `lottery.PLACE_LOT`, `places.py`, `attest.py` |
| start | networks before 0.89 only: while nobody had weight the reward was split equally among the **chip places** on the closing list; a stake statement of 0 alone takes no part (0.74). Since 0.89 a chip place always weighs its place lot, so a quiet round pays the relays their 80 % | equal | ✅ `reward.rule_receipts` |

**Verified chip** means: an account bound to a TPM with an enrolled attestation key (PC), or an Android key attestation
with the maker's certificate chain and a locked boot loader (phone). Every device may relay and earns its relay fees;
without a verified chip there is no relay share and no start share. Staking does not need a chip.

**One phone = one place (0.74).** The place of a phone is the **chip's attestation certificate** (the certificate that
signed the app's key), not the key itself: every key the chip ever makes, from any app, user profile or clone, lands on
the same place, exactly as every account bound to one TPM shares the TPM's place. Nobody decides which app counts (no app
signing key as a master key, decision of 16.12.2026 17:26/17:55). The place is held only while the chip key **signs the
beacon messages of every round** (commitment and reveal), so a key attested once and then deleted, or a record collected
from a phone that no longer runs the app, is worth nothing. A chain whose certificate is on Google's revocation list
(bundled snapshot, leaked key boxes) gives no place. Honest limits: older phones carry a batch attestation key shared by
at least 10,000 devices, which then share one place (one of them is drawn per round); phones with remote key provisioning
(Android 13 and newer) get a different attestation key for every app and user profile, so there only a key the chip made
for the app named `org.bytenet.app` holds a place (the chip writes the package name into the certificate; a name is no
key, every fork keeps it): one place per user profile of a locked phone, not one per renamed app; a leaked key box that
is not revoked yet is one extra place per key box. Nothing in a chip's certificate names the phone itself (Google's
design, for privacy), so this is the honest reach of «one phone = one place».

**A round is minted from certified inputs (0.74).** With confirmers, the confirmers of the round's epoch vote on the
inputs of the round (seed, closing list, places, wage tickets, stakes, fees); a certificate with more than 2/3 of the
stake fixes them and every node mints exactly that, also a node whose own view differed. Without a certificate a round
mints nothing anywhere. Only while nobody has staked (the bootstrap) does a node mint from its own view by timing. The
confirmers of the epoch are drawn into an order per round (a hash nobody chooses); the proposer of the current slot
(half a round) asks for votes on its view, the others verify it (commitments and reveals carried, tickets a subset of
what they know, seed recomputed) and vote for it, so views that differ at a round's edge still converge; a confirmer
never signs two digests for one round. A
wage ticket counts for a round only if the node held it in its list during that round, so nobody can wait for the next
round's seed and then pay a ticket that is drawn onto his own places.

**The place lot (0.89).** Taking part in the free control channel is the lot: every chip place on the closing list (commit
and reveal of the round in time, signed by the chip, Relay on) holds one free minimum lot of 1 B of weight in the relay
pot, so a device that starts with 0 earns from its first round without paying anything, and a round with stake but
without paid traffic still pays its relays. Bytes of the control channel itself never count per byte (chatter is free to
make); a key without a chip holds no lot; several accounts on one chip are one lot.

**Wage tickets.** Nobody needs a ticket to earn. A sender whose traffic should count for the round reward pays a wage
ticket: a payment of at least 1 BYTE to the rule account with the reference `route:<round>`. After the round, the random
seed of the next round (commit-reveal among the relays) draws three chip places for every ticket; the rule pays the ticket
to them, and their weight grows by what they received that way, on top of the place lot. So a sender cannot steer the
reward to its own relays by sending in a circle: the money of circular traffic lands with strangers. Traffic over relays
the sender chose himself pays the relay fee only. The node's own automatic ticket is off by default since 0.89 (setting
`wage_ticket`).

## 5. Fees

| Fee | Goes to | Level |
|---|---|---|
| Relaying | the relay, per byte at its wage | ✅ |
| Internet gateway | the gateway (never free) | ✅ |
| Contact request from a stranger | the person asked (who sets the price, default 10 MB = 10,000,000 BYTE; kept also when declining) | ✅ `node._pay_fee`, `tests/test_contact_fee.py` |
| Hosting, live channels, programs, search | the host, the owner of the channel, the search service, per byte | ✅ |
| Choosing or changing a name, other network fees | the rule account, and from there into the **next round's reward**, split 20/80 like the reward; paid out by the first round that opens after the epoch of the fee's certificate; the cap is untouched | ✅ `reward.pots`, `names.pot_fees`, `tests/test_names_free.py` |

Nothing is burned. A fee with a natural receiver is paid to that receiver; a fee without one is redistributed by the
round reward.

## 6. Names

Everybody gets a random `@word123456` for free; it never expires. Choosing an own `@word` (which is also the web address
`word.byte`), or changing it, costs the **average daily wage of one verified relay place** (from the round reward of the
day before) times a number of relay days by length: 6 characters and more = 1 day, 4-5 = 1 month (30 days), 1-3 = 1 year
(365 days). The price in BYTE falls with every new relay place (and, in networks with halving, with every halving; the tail of 1 EB a round has none); the price in effort stays the same
for ever, and hoarding is a permanent cost. A paid name is valid one year from its last payment; renewing costs the price
of that day. The claim runs as commit-reveal through the confirmers (hash first, name later), so nobody who sees a request
can take the name first. The fee joins the next round's reward. No cap per wallet, no price ladder, no special account.
Details: [`NAMES.md`](NAMES.md) §14, [`IDENTITY-AND-NAMES.md`](IDENTITY-AND-NAMES.md); code byte-mesh `mesh/nameprice.py`.

## 7. Staking and confirmers

A stake is BYTE of the own secure balance locked by a signed statement (smallest 1 BYTE; several stakes side by side,
each one unlocks alone after 21 days). Confirmers are drawn from the stakers per epoch (10 minutes); an online payment
is **Secure** only with a certificate of confirmers holding more than two thirds of the stake, one vote per receipt slot,
a double vote loses the stake, checkpoints compact old receipts. Details: byte-mesh [`docs/NOTARY.md`](../../byte-mesh/docs/NOTARY.md).

## 8. What is deliberately not there

No founder share. No premine. No sale, airdrop, faucet or sign-up bonus. No cap per account or per line. No special
accounts, no privileged keys, no phases with special rules. No minimum stake for relaying (relaying is free to start).
The same rule for everybody from round 0.

## 9. Open before the start (not solved, not hidden)

The internal audit of 16 December 2026 found these gaps in the implemented rule. They are listed here so that nobody
reads the tables above as more than they are.

| | Gap | Status |
|---|---|---|
| A | **Round close by timing.** Nodes settled a round two rounds later from their own view; two nodes with a different view minted different amounts, for ever. **Closed in 0.74:** with confirmers a round is minted only from the inputs their certificate fixes (> 2/3 of the stake), a node with another view mints the certified body; without a certificate nothing is minted; the timing rule remains for the bootstrap only (nobody staked yet). Test `tests/test_audit_gaps.py` K4, simulation `tests/sim_audit_gaps.py` (before: fork; after: identical). Second pass: a drawn proposer per slot collects the certificate (the lab had six confirmers in three views of one round, none above 2/3, the round stayed open). | ✅ 0.74 |
| B | **Wage tickets without a time check.** A ticket paid after the next round's seed was public still counted; three chip places took 100 % of the relay pot with one late ticket. **Closed in 0.74:** a ticket counts only if the node held it in its list during its round (`Rounds.heard`). Before: 100 % of the relay pot and the whole ticket back; after: 28.6 % (fair 30 %), nothing back. | ✅ 0.74 |
| C | **Start share for stake-0 accounts.** 999 free keys with a 0-stake statement took 99.9 % of a start round. **Closed in 0.74:** the start share goes to the chip places of the closing list only; before 99.9 %, after 0.0 %. | ✅ 0.74 |
| D | **Attestation binds a key, not a phone.** A locked phone could create any number of attested keys, each a place; the device identifier in the certificates is empty for an ordinary app (checked on real phones). **Closed in 0.74 without an app anchor:** place = the chip's attestation certificate (50 keys of one chip = 1 place, before 50), and the chip key must sign the beacon of every round (harvested keys without the chip: 0 taking part). Honest rest: a batch attestation key of an older phone model is one place for the whole batch; a leaked, not yet revoked key box is one extra place (Google's revocation list is bundled as a snapshot and checked); phones with remote key provisioning (Android 13+) give every app its own attestation key, so only a key made for the app named `org.bytenet.app` holds a place there (50 renamed apps = 0 places, before 50; one per user profile remains). | ✅ 0.74 |
| E | **Data do not ride over the drawn relays yet.** The 80 % share is distributed by the place lot and drawn wage tickets; the paid traffic itself still goes over the relays the sender's privacy setting chose. Until the data ride is built, the relay share rewards verified devices that take part (the place lot, 0.89), not bytes carried. | 🔧 |
| F | **Checkpoints forget rule receipts after round 0** (counter scheme). **Closed in 0.74:** rule receipts go into the checkpoint by round (every round settled before the epoch), a round inside the checkpoint can never be minted again. | ✅ 0.74 |
| G | **Solo phase.** If the public release comes months after round 0, the devices that ran the network alone hold a double-digit share of what was minted by then, earned by the rule but alone. The plan is full disclosure at the public start ([`GENESIS-DISTRIBUTION.md`](GENESIS-DISTRIBUTION.md) §6); round 0 does not wait for the public release (decided 14 December 2026: start with payout on 3 January 2027, fair launch, no founder share). | decided |
| H | **Hard caps left in services**: a global cap of certified name records per node, a per-hour cap on incoming contact requests, a price cap for paid pages. They contradict the «no caps» rule and are to be removed. | 🔧 |
| I | **Stake without liveness.** A stake statement weighed in the committee for ever; a lost device with more than a third of the stake stopped every certificate. **Closed in 0.112 for every block cut from then on:** the genesis name carries «stake:live», a statement counts only while fresh (36 epochs = 6 h), the holder renews it every 12 epochs by itself; the rehearsal network (no tag) keeps the old rule. | ✅ 0.112 (new blocks) |

A, B, C, D and F are closed (0.74, with tests that were red before and green after, and an attack simulation before/after
in byte-mesh `tests/sim_audit_gaps.py`); E, G and H are open. Until E is built, the relay share rewards verified devices
that take part, not bytes carried; the round reward stays a dress rehearsal until the maintainer's start decision.
