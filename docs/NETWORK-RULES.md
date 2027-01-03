# BYTE network rules: the complete rulebook

This page states every money and consensus rule of the BYTE main network as it starts on 3 January 2027, in one place:
how BYTE come into existence, who gets them, what is paid for what, how rounds are certified, and what is deliberately
not there. The rules are bound into the genesis block (its name carries them as tags and is part of the network id), so
nobody can change one without leaving the network. Numbers behind the rules, simulations and every attack considered are in
byte-mesh [`docs/REWARD.md`](../../byte-mesh/docs/REWARD.md); other pages: [`JOIN.md`](JOIN.md),
[`GENESIS-PROCEDURE.md`](GENESIS-PROCEDURE.md), [`FAQ.md`](FAQ.md).

Contents: [1. At a glance](#1-at-a-glance) · [2. Issuance](#2-issuance-fine-halving-then-a-fixed-tail) ·
[3. Who gets the issuance](#3-who-gets-the-issuance) · [4. Pay by traffic](#4-the-relay-share-is-paid-by-receipted-traffic-paytraffic) ·
[5. The route lot](#5-the-route-lot-decides-who-may-forward) · [6. The chip rule](#6-the-chip-rule) · [7. Relays and prices](#7-relays-and-prices) ·
[8. Fees by work](#8-fees-by-work-feeswork) · [9. Staking](#9-staking) · [10. Round certification](#10-round-certification-in-plain-words) ·
[11. Rule tags](#11-rule-tags-and-the-version-that-introduced-each) · [12. Names](#12-names) · [13. Units](#13-units) ·
[14. What is deliberately not there](#14-what-is-deliberately-not-there) · [15. Honest limits](#15-honest-limits)

## 1. At a glance

| | Rule |
|---|---|
| Round | 1000 seconds; round 0 begins **3 January 2027, 18:15:05 UTC**; nothing is minted for rounds nobody saw |
| Issuance | 32 EB, 16 EB, 8 EB a round in eras of 20,000 rounds until exactly **1 YB** is issued (after about 17.1 months), then **1 EB a round for ever** |
| Split of the issuance | **80 %** to the relays, **20 %** to the stakers (exact integer split) |
| Relay share paid by | the traffic a relay forwarded for others and had receipted in that round (`pay:traffic`); a round without traffic is split equally among the chip places |
| Who may relay for pay | a device with one verified hardware chip is one relay place; a device without a chip relays and earns wages, but takes no part in the pot |
| Fees (apart from the issuance) | 80 % to relays by receipted work, 20 % to stakers by stake; no work means the stakers get it (`fees:work`) |
| Price rule (`price:fee`) | the receiver gets 100 %; every relay gets only its fee, a percentage of the bytes (of the amount for a payment), 1 % by default, at most 100 %, paid by the sender on top; the gateway is a relay; a block without the tag keeps the 1:1-based prices of 11.12.-17.12.2026 |
| Premine, founder share, admin key | none |
| Upper cap on the total | none (the tail never ends) |

EB = 10^18 BYTE, ZB = 10^21, YB = 10^24. One BYTE is 100,000,000 smallest units ([section 13](#13-units)).

## 2. Issuance: fine halving, then a fixed tail

### The rule

- A **round** lasts 1000 seconds. An **era** is 20,000 rounds (2 x 10^7 seconds, about 231 days).
- **Phase 1:** a round of era 0 mints 32 EB, a round of era 1 mints 16 EB, era 2 mints 8 EB (each era half of the one
  before; every halving is a shift by one bit, so it is exact).
- Phase 1 runs **only until the total issued reaches exactly 1 YB**. 20,000 x (32 + 16) EB = 0.96 YB after 40,000
  rounds; then 5,000 rounds of 8 EB give the last 0.04 YB. The line is met at the end of round 44,999 (17.1 months after
  round 0). A round that would cross the line is cut to what is left; in this rule the line falls exactly on a round
  boundary, so no round is cut.
- **Phase 2:** from round 45,000 **for ever** a constant **1 EB per round** (about 31.6 ZB a year, about 3 % of 1 YB a year,
  falling slowly in percent as the total grows). There is no upper bound of the total, so there is no cliff and no day on
  which issuance stops.
- Rounds nobody saw (no device online) mint to nobody, like Bitcoin blocks without miners. The rule never "catches up".

### The eras

| Era | Rounds | Reward per round | Minted in the era | Total at the end | Ends after |
|---|---|---|---|---|---|
| 0 | 0 to 19,999 | 32 EB | 0.64 YB | 0.64 YB | 231 days |
| 1 | 20,000 to 39,999 | 16 EB | 0.32 YB | 0.96 YB | 463 days |
| 2 (cut at the line) | 40,000 to 44,999 | 8 EB | 0.04 YB | 1.00 YB exactly | 521 days (17.1 months) |
| tail | 45,000 onward | 1 EB | 1 EB each round, for ever | no end | never |

A day has 86.4 rounds: 2.76 ZB a day in era 0, 1.38 ZB in era 1, 0.69 ZB in era 2, 86.4 EB a day in the tail.

### Control values

Computed with integers (a year is 365.25 days = 31,557,600 s; `docs/issuance-rule.py` reproduces them and stops if one differs):

| After | Total issued |
|---|---|
| 1 year | 0.825 YB |
| 2 years | 1.018 YB |
| 5 years | 1.113 YB |
| 10 years | 1.271 YB |
| 20 years | 1.586 YB |
| 30 years | 1.902 YB |

![Issuance rule: cumulative supply and reward per round](images/issuance-rule.png)

Regenerate the picture with [`ISSUANCE-GRAPHIC.md`](ISSUANCE-GRAPHIC.md).

### How it is enforced

Nobody signs the issuance. Every node derives the reward receipts of a round from its own ledger with the same
integer arithmetic and refuses any other version. A receipt may not mint more than the reward of its round (plus fees
that were paid into the rule account), and the rule account is a hash with no private key, so nobody can sign for it.
The genesis block names the constants in its own unit (`round_reward`, `halving_rounds`, `round_s`, `tail_reward`); a
block whose constants differ from its rule tag is refused by `python -m mesh.fairnet check`.

## 3. Who gets the issuance

The reward of every round is divided **exactly 80 : 20** with integer arithmetic (the remainder of a division is paid out
unit by unit, so the whole reward of a round that has anyone to pay is minted, `payout:whole`).

| Share | To | Weight |
|---|---|---|
| **80 %** | the relays: the chip places on the round's closing list | the traffic each forwarded for others and had receipted in the round ([section 4](#4-the-relay-share-is-paid-by-receipted-traffic-paytraffic)) |
| **20 %** | the stakers: accounts with a live stake statement from an earlier epoch ([section 9](#9-staking)) | the size of the stake |

If one side has nobody, the other side takes its pot. A device may take part with 0 stake and 0 weight; an account with 0
gets nothing. There is no minimum balance to relay and no payment to enter: a new device with 0 BYTE earns from its first
round on the closing list.

## 4. The relay share is paid by receipted traffic (`pay:traffic`)

Under the tag `pay:traffic` the 80 % pot of a round is split between **all taking-part relays in proportion to what they
forwarded for others in that round and had receipted**.

| | |
|---|---|
| What counts as traffic | a signed relaying receipt of the round whose payer and relay are different accounts and whose money is in the ledger. Wage tickets, rule receipts and receipts of other rounds do not count |
| Weight of a place | the sum of units the place's accounts received in the round from payers that are **not on the same chip place**. One chip is one place, however many accounts it holds |
| A key without a chip | weighs 0 whatever it received; it still earns its wages from the senders |
| A round **without traffic** | the relay pot is split **equally** among the chip places that took part, so a quiet network still pays whoever takes part |
| Round body | the proposer names the traffic sums in the round body; a voter signs only when no named sum is larger than what its own ledger holds (one-way check: a proposer may name less than there was, never more) |

Why: data counts only when it ran over relays and is receipted. Whoever shifts data to and fro without relays uses no
relay, so none is paid. The weak point is stated in section 15.

## 5. The route lot decides who may forward

The place lot is **no longer a payout lot**. Under `pay:traffic` it does not decide who is paid; the idea is that it
decides **who may forward** for a path: among the candidate routes that are within the fair price window of the cheapest,
a draw from the round seed picks the route, not the sender's ranking. The sender may state a speed class as a **wish**
(text, browse, video); when no route has that class the draw falls back to all routes, so a village with only slow links
(Bluetooth, ESP32) still works at its own price. The sender cannot choose his relays, so money going round in a circle
between two own chips closes only with the probability of drawing them.

Status in the node: the draw is built (`route_selection.draw_route`) and switched by the node setting `route_lot`
(since 0.133 default **on** in a network whose name carries `pay:traffic`, off in older networks); the check by relays that they were drawn, and a class measured from receipted throughput instead of
reported by the link, are **not built**. See byte-mesh `docs/REWARD.md` section on `pay:traffic`.

## 6. The chip rule

**One verified hardware chip is one relay place.** The chip proves two things: that the key is inside hardware (so a
device cannot be copied into a thousand virtual ones), and on phones that the system is one the maker signed.

| Device | Chip | Place |
|---|---|---|
| PC | TPM 2.0 (attestation key enrolled against the maker's endorsement certificate; account bound to a TPM counter) | yes |
| Android phone | hardware key attestation with the maker's chain to Google's root, locked boot loader, app id `org.bytenet.app` | yes |
| ESP32 or Raspberry Pi with an ATECC608 secure element (Trust&GO, maker chain) | the chip's device certificate to the maker's root | yes, built but not tested on real hardware |
| Rooted phone, custom ROM, unlocked boot loader | reports "unverified" | no |
| Device without a chip (laptop without TPM, VPS) | none | no place: relays, pays, earns wages, takes no part in the pot |

Rules of a place:

- It is held only while the **chip signs the commitment and the reveal of every round** and the owner has "Relay for others"
  switched on. A key that was attested once and then deleted holds nothing.
- Many accounts on one chip are one place and share one weight.
- Phones: the place is the chip's attestation certificate. Older phones with a batch attestation key share one place per
  batch; phones with per-app keys (Android 13 and newer) hold one place per user profile of the app.
- A place needs no stake and no balance.
- Chip makers' public roots are data files shipped with the build (`mesh/roots/`); the node checks chains offline and asks
  nobody.

Honest limit: a place costs a chip. A 2 to 4 franc secure element makes a place cheap for anybody; nothing in the rule
caps that, because the rule has no caps. What dampens a farm is that a place earns relay share only for traffic that
others paid it for ([section 4](#4-the-relay-share-is-paid-by-receipted-traffic-paytraffic)). Details: byte-mesh
[`docs/SE-PLACE.md`](../../byte-mesh/docs/SE-PLACE.md), [`docs/TPM-PURSE.md`](../../byte-mesh/docs/TPM-PURSE.md),
[`docs/PLACE-LOT.md`](../../byte-mesh/docs/PLACE-LOT.md).

## 7. Relays and prices

Two channels run over the same links:

| Channel | Carries | Paid by |
|---|---|---|
| **Control channel** | payments, receipts, ledger sync, commitments, reveals, certificates, bindings, checkpoints | nobody; free by decision |
| **Data channel** | onion traffic of people: web pages through gateways, chat, calls, files, live channels | the sender, per hop, per byte |

**The receiver gets 100 %, a relay only its fee** (rule tag `price:fee`, every block cut since 0.197; owner 1.1.2027 19:12: the core
idea of BYTE). Every relay sets its **own fee**, a percentage of what it carries: of the bytes for data, of the amount for a
payment; 1 % by default, 0 is free, at most 100 %; each way, such as Bluetooth or hotspot, can have its own fee; the gateway
(Share internet) is a relay and gets its fee alone. The sender pays each hop the next hop's price plus the hop's own fee; the
cheapest route inside the price window wins. A relay passes the money on to the next hop and keeps its fee; the host of a site
gets its own price (1:1 by default) on every byte, the receiver of a payment the full amount (the receiver refuses a payment
that announces fewer bytes to the relays than its amount). A network without the tag (the start network of 31.12.2026 and
older) keeps the rule before 0.197: a wage between 0 and 200 % of the 1:1 base, 1:1 = one BYTE per relayed byte, the gateway
1:1 plus a markup, a payment a flat packet of one byte per relay (byte-mesh `docs/PRICING.md`). The control channel being free means a relay is paid for passing it only indirectly, by the share of the pot
its chip place earns. The smallest receipt is 1.00 BYTE (invoices below it wait). There is **no transaction fee**.

## 8. Fees by work (`fees:work`)

"Fees" here means the amounts paid to the rule account that are not wages: name fees and network fees. They are **not**
part of the issuance and are shown apart from it ("Issuance" and "Fees" in the app). Each round pays out the fees that
joined it:

| In the round | Stakers (by stake) | Relays (by receipted work) |
|---|---|---|
| stake and work | 20 % | 80 % |
| stake, no work | all | 0 |
| work, no stake | 0 | all |
| neither | split equally among the chip places of the closing list | |

Work is the traffic number of [section 4](#4-the-relay-share-is-paid-by-receipted-traffic-paytraffic); **no place lot** is
in it: a chip place that only sits on the closing list earns issuance but no fees. Nothing is burned and nothing is
stranded; the remainder of each pot goes out by largest remainder.

## 9. Staking

| | |
|---|---|
| What | an account locks BYTE with a signed statement; the locked money is neither available nor covering a payment |
| Smallest stake | 1.00 BYTE; staking with 0 is allowed (takes part, no weight) |
| Chip needed | no |
| Weight | the size of the stake and nothing else |
| Live stake (`stake:live`) | a statement weighs only while it is fresh (36 epochs of 10 minutes, 6 hours); the holder's node renews it every 2 hours by itself, so a lost phone stops weighing |
| Unlock | a second statement; the money is free after **21 days** |
| Duty | confirmers (stakers) vote to certify online payments (a certificate needs more than 2/3 of the stake weight) and the checkpoints; voting costs nothing |
| Punishment | a confirmer that signs two versions of one slot produces a proof; its stake is locked for ever and its weight is 0 from the next epoch |
| Reward | 20 % of every round's issuance and of the fees, by stake |

Details: byte-mesh [`docs/NOTARY.md`](../../byte-mesh/docs/NOTARY.md). Until nobody has staked, the older rule of
witnesses covers online payments; the first stake switches the network to certificates.

## 10. Round certification in plain words

BYTE has no blocks and no miners; a **round** is what a chain would call a block.

1. **Commit.** Each chip place with relaying on publishes the hash of a secret random number, signed by its chip.
2. **Reveal.** After that it publishes the number itself. The hash of all reveals that arrived in time is the round's
   random **seed**. A place can only withhold its reveal; it cannot choose the seed. One chip is at most one bit of
   influence (`seed:chip`: free keys without a chip reveal but move nothing).
3. **Closing list.** The places whose reveal arrived in time.
4. **Round body.** A proposer drawn from the places builds the body: closing list, seed, stakes, fees, traffic sums.
5. **Certificate.** The committee, the chip places of the window around the round, signs the body. A round is certified
   when at least **two thirds of the places** (rounded up: with three places, two) have signed. Every node then derives
   the same reward receipts from the certified body. A node whose own view differs mints the certified one.
6. **No certificate, no minting.** A round that stays open pays nobody and blocks nothing; it can still be settled until the
   next checkpoint, after which it is lost for good.
7. **Islands.** If two parts of the network settle one round differently, every node keeps the certificate with more
   distinct signing places (ties: the smaller digest of the body), and the loser's receipts leave the ledger (0.131). A
   certificate that two thirds signed is never replaced by a weaker one.
8. **Checkpoints.** Every 10 minutes the stakers vote on the balances of all accounts; with more than 2/3 on one digest
   (and, since 0.128, with the remembered chip places of the last rounds) it is adopted and older receipts are folded into
   balances. A new device asks its neighbours for all round certificates from round 0 and re-derives the history itself;
   it trusts no one.

Payments do not wait for rounds: a TPM purse stamps a payment with a counter the chip never repeats, and an online payment
is secure once the confirmers have certified it. Layer details: byte-mesh [`docs/NETWORK.md`](../../byte-mesh/docs/NETWORK.md).

The staking epoch (10 minutes: committee clock, stake lifetime) is separate from the 1000-second reward round.

## 11. Rule tags and the version that introduced each

The genesis block's name is `BYTE | 2027-01-03T18:15:05Z | <headline of the day>` followed by the tags below. They are part
of the network id: a node without a rule refuses a block that names it (its name check fails) instead of splitting off.

| Tag | Rule | Built in node version |
|---|---|---|
| `payout:whole` | every round pays out its whole reward and fees, remainders unit by unit | 0.81 (CLI default since 0.111) |
| `lot:place` | every chip place of the closing list takes part for free; with `pay:traffic` it only decides who may forward | 0.90 |
| `seed:chip` | the round seed takes only the reveals of verified chip places | 0.108 |
| `stake:live` | a stake counts only while its statement is fresh | 0.112 |
| `units:8` | 1 BYTE = 10^8 smallest units | 0.122 |
| `supply:halving:32EB/20000/1YB/1EB/1000s` | the issuance of [section 2](#2-issuance-fine-halving-then-a-fixed-tail) | 0.133 (earlier flat tag: `supply:2^80/2^16`, 0.125, superseded) |
| `commit:node` | a beacon commitment binds the account that made it (`H(network, node, round, nonce)`), so a copied commitment verifies nowhere | 0.132 |
| `pay:traffic` | relay share by receipted traffic | 0.132 |
| `fees:work` | fees paid by work, apart from the issuance; needs `payout:whole` | 0.132 |

Version numbers follow byte-mesh `docs/REWARD.md` and the source comments of `mesh/fairnet.py`. The node that knows the
issuance tag together with the other tags is 0.133; check that the build you run names this tag
(`GET /api/status`, `unit.rule` and `network.name`).

## 12. Names

- Every identity has a free short address of three words (`three-words.id.byte`), made from its identity key.
- A **wished name** (`name.byte`, `@name`) is held for one year. The first claim wins; back-dating does not help.
- Price = days by length x the average daily wage of one verified relay place in the round reward of the day before:
  1 day for six or more characters, 30 days for four or five, 365 days for one to three. Renewing costs the price of the
  day it is paid.
- The fee goes to the rule account and is paid out again by the rounds (it is one of the "fees" of [section 8](#8-fees-by-work-feeswork)).
- Names are certified by the confirmers (more than 2/3 of the stake), not by a registry. No name is reserved for anyone.

Details: [`NAMES.md`](NAMES.md), [`IDENTITY-AND-NAMES.md`](IDENTITY-AND-NAMES.md).

## 13. Units

All amounts in the ledger are whole numbers of smallest units; **1 BYTE = 100,000,000 units** (eight decimals). Amounts
in the app are shown in byte units (B, kB, MB, ... EB, ZB, YB) with all non-zero decimals below one. Per-round amounts
above (32 EB and so on) are in BYTE. The smallest receipt is 1.00 BYTE. Details: byte-mesh
[`docs/UNITS.md`](../../byte-mesh/docs/UNITS.md).

## 14. What is deliberately not there

| Not there | Meaning |
|---|---|
| Premine, founder share, team account, fund, sale, airdrop, faucet | the genesis block allocates nothing (`"allocation": []`); the circulation starts at 0 and every BYTE is minted by the round rule |
| Admin key | the one-time issuer key of the block is discarded inside `create_genesis`; the rule account is a hash with no key; no release key decides updates (anybody may publish, anybody may rebuild, every device chooses whom to follow) |
| Upper cap on the total | the 1 EB tail never ends; there is no cliff |
| Special accounts, caps per user, size tiers | the same formula for everybody |
| Blocks and miners | rounds are certified by chip places and stakers |
| Transaction fees | none to the network; every relay on the way gets only its fee (a percentage of the amount, 1 % by default, paid by the sender on top), the receiver 100 % (`price:fee`) |
| A bonus for being early | no pre-start rounds on the real network; the authors' devices are ordinary devices ([`GENESIS-PROCEDURE.md`](GENESIS-PROCEDURE.md)) |
| Burning | fees are paid out again, not destroyed |

## 15. Honest limits

- **Few places, weak network.** With two or three places a committee is two or three devices; one absent device halves the
  reward of the others and two colluding devices could certify what they like. The rule needs many chips.
- **Cheap places.** A secure element makes a place cost a few francs; a farm of chips is possible, and the rule has no cap
  that could forbid it. Pay by traffic dampens it only in rounds with traffic.
- **Circular traffic.** Two own chips that pay each other with the same money are not caught by the weight alone; the route
  lot is the intended cure and its relay-side check is not built ([section 5](#5-the-route-lot-decides-who-may-forward)).
- **Trust in chip makers.** The Sybil protection rests on the maker roots (Intel, Nuvoton, Google, Microchip). No revocation
  list exists for TPMs and secure elements; Google's status list is a snapshot inside the build.
- **Solo phase.** If few devices are online in the first rounds they share those rounds; see
  [`GENESIS-DISTRIBUTION.md`](GENESIS-DISTRIBUTION.md) section 4.
- **Clock.** A device whose clock is off by more than a few minutes misses its commitments and reveals.
- **Audit.** The rules are tested and reviewed by the authors; an independent audit is a separate open point
  ([`STATUS.md`](STATUS.md)).
