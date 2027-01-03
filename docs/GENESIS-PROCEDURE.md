# Genesis procedure: how everybody starts at once and fairly

This page describes exactly how the BYTE main network begins on 3 January 2027 so that strangers and authors start at the
same moment with the same file and the same rules, and what the authors can and cannot prove about it. It also states the
limits honestly. How to join: [`JOIN.md`](JOIN.md). The rules: [`NETWORK-RULES.md`](NETWORK-RULES.md). The plan and the
disclosure at the public start: [`GENESIS-DISTRIBUTION.md`](GENESIS-DISTRIBUTION.md).

Contents: [1. What fairness means here](#1-what-fairness-means-here) · [2. The genesis block](#2-the-genesis-block) ·
[3. Publication order](#3-publication-order) · [4. The headline of the day](#4-the-headline-of-the-day) ·
[5. How the block is cut](#5-how-the-block-is-cut) · [6. Verification steps for strangers](#6-verification-steps-for-strangers) ·
[7. Honest limits](#7-honest-limits) · [8. Starting late](#8-starting-late) · [9. What nobody can promise](#9-what-nobody-can-promise)

## 1. What fairness means here

| Claim | How it holds |
|---|---|
| The authors have **no head start** | They get the same block file, at the same publication time, as everybody; the same start moment (round 0, 18:15:05 UTC) applies to every device |
| Nothing is created before the start | There is **no pre-start round on the real network**. The block allocates nothing; circulation is 0 at the start. Rehearsal networks used earlier have other network ids and their balances do not exist on the real network |
| Rounds nobody saw mint to nobody | The rule mints a round only if devices took part in it; the start moment does not wait for anyone |
| The authors' devices are ordinary devices | They take part with ordinary chip places (one chip, one place), earn by the same rule and by the same weight as any other relay |
| **No private key survives genesis** | The one-time key that signs a block's allocation is created inside `create_genesis` and never leaves the function. The block allocates nothing, so it signs nothing at all. The block carries only the key's public id |
| No special account | The rule account is the SHA-256 of a fixed text: no private key maps to it |
| Nobody can change a rule later | The rules are tags in the block's name; the name is hashed into the network id, which is part of every link key and every receipt. A changed rule is a different network |

## 2. The genesis block

A JSON file, `mesh/mainnet_genesis.json`:

| Field | Content |
|---|---|
| `name` | `BYTE \| 2027-01-03T18:15:05Z \| <headline of the day> \| payout:whole \| lot:place \| seed:chip \| stake:live \| units:8 \| supply:halving:32EB/20000/1YB/1EB/1000s \| commit:node \| pay:traffic \| fees:work` |
| `issuer` | public id of the one-time key (its private half is gone) |
| `network` | the network id: `SHA-256(len-prefixed: "BYTE-network", name, issuer)` |
| `allocation` | `[]`: nothing to anyone. A block that gives anything to anybody is refused by every node |
| `start` | 1799000105 (2027-01-03T18:15:05Z): round 0 |
| `round_s`, `round_reward`, `halving_rounds`, `tail_reward`, `max_supply`, `units_per_byte` | the constants of the rule in the block's own unit; `max_supply` is empty (no upper bound) |
| `thanks` | a thank-you line to Satoshi |

Every node checks these fields against its own copy of the rule when it loads the block; a block whose constants differ is
refused.

## 3. Publication order

The block carries the day's headline, so it can only be cut on 3 January itself, and the builds contain the block, so
they are made after it. The order is:

| Step | What | By whom |
|---|---|---|
| 1 | **Cut the block** offline with the headline of the day ([section 5](#5-how-the-block-is-cut)) and check it | the authors |
| 2 | Put the block into the source (`mesh/mainnet_genesis.json`), commit, build the Windows, Linux, ARM and Android files from that commit; make the source archive and `SHA256SUMS` | the authors |
| 3 | **Publish together, at one fixed time before 18:15:05 UTC**: the genesis block, the source archive, the builds, the hashes, the network id (first 16 characters) and the commit ids | the authors |
| 4 | Anybody rebuilds from the source and compares hashes ([`BUILD-FROM-SOURCE.md`](BUILD-FROM-SOURCE.md)); rebuild notes are signed and spread over BYTE | everybody |
| 5 | Everybody starts their node. At 18:15:05 UTC round 0 begins | everybody |

The publication time is announced beforehand. The authors do not hand the block, a build or an id to anybody earlier:
there is no pre-release, no private test group, no "friends and family" build for the real network.

What the authors do before the day: publish the source of the rules (so that the rules are known), the tests, and the
rehearsal results. What they do not do: start the real network, mint, or pre-run rounds.

## 4. The headline of the day

The block's name contains a headline of that day (a sentence from a newspaper, like the line in Bitcoin's genesis block).
Because the name is part of the network id, the id could not be known before the headline existed; the headline therefore
proves that the block was cut on that day and not earlier. Anybody can look the headline up in the paper of that date.
The headline must not contain the character `|`.

## 5. How the block is cut

From the node source folder, offline:

```
python -m mesh.fairnet new "<headline of the day>" --out mesh/mainnet_genesis.json --pay traffic --fees work
python -m mesh.fairnet check mesh/mainnet_genesis.json
```

`new` writes the block with every rule tag of the main network (`payout:whole`, `lot:place`, `seed:chip`, `stake:live`,
`units:8`, the issuance tag, `commit:node`) and the two flags add `pay:traffic` and `fees:work`; it prints the name and the
network id and warns when a tag is missing. `check` verifies the block and prints `ok`, the id, the name and the rule
account. The start defaults to `reward.START` (18:15:05 UTC on 3 January 2027).

The authors check that the printed name carries all nine tags before they publish.

## 6. Verification steps for strangers

1. **Hashes.** Compare your downloads with `SHA256SUMS` ([`JOIN.md`](JOIN.md) section 3.1).
2. **Id from the file.** Recompute the id with the short script in [`JOIN.md`](JOIN.md) section 3.2; it must equal
   `network` in the file and the id in the announcement.
3. **Check with the node.** `python -m mesh.fairnet check <file>` prints `ok`.
4. **Read the name.** The date is 2027-01-03T18:15:05Z, the headline is of that day, `allocation` is empty, all nine tags
   are present and spelled exactly as in [`NETWORK-RULES.md`](NETWORK-RULES.md) section 11.
5. **Same file everywhere.** The block in the source archive, in your build and the one in the announcement have one
   SHA-256.
6. **Read the rule code.** The files that decide money are small and public: `mesh/reward.py`, `mesh/fairnet.py`,
   `mesh/units.py`, `mesh/lottery.py`, `mesh/rounds.py`, `mesh/notary.py`, `mesh/balance.py` (the six lines of
   `create_genesis` show that the issuer key is never stored or returned). `python tools/supply_check.py` prints the
   schedule of the rule and `python docs/issuance-rule.py` reproduces the control values of
   [`NETWORK-RULES.md`](NETWORK-RULES.md) section 2.
7. **Run the tests** ([`BUILD-FROM-SOURCE.md`](BUILD-FROM-SOURCE.md) section 7).
8. **After the start**, rerun the settlement: every rule receipt is derived from the ledger by the same arithmetic on
   every node, so a stranger's node recomputes every round and refuses a different one.

## 7. Honest limits

- **Solo phase.** If only a few devices are online in the first rounds, those devices share those rounds, and a single
  device alone takes a round alone. This is the rule working, not a back door; it is the same early-adopter effect as
  Bitcoin's first blocks. Because everybody starts the same minute from the same published file, the number of devices
  that can be in round 0 is whoever is online at that time. The size and wording of this effect are in
  [`GENESIS-DISTRIBUTION.md`](GENESIS-DISTRIBUTION.md) section 4; the authors will state their own share at the public
  start.
- **Chips and the shipped list.** A PC place needs its TPM key to be enrolled in a data file that travels inside the build
  (`mesh/roots/tpm_aks.json`). The authors' own TPM keys are already in that file because they enrolled them while
  testing; a stranger's TPM model that is not in the published list has to be enrolled with the enrolment tool and
  published with a later build. Phones, and secure elements with a maker's chain, need no list entry. This is a real
  asymmetry on day one and it is stated here instead of hidden.
- **The authors are first to be fully set up.** They know the code and have devices linked. That is knowledge, not an
  allocation: it earns nothing the rule does not pay to every device with the same chip count.
- **Link key.** Since 0.133 all builds, the published ones and a build from source, link with the same public link key
  (`PUBLIC_JOIN_KEY` in byte-mesh `mesh/network.py`). It is not a secret and gives the authors no advantage: the network
  is open to every device that follows the rules of the genesis block.
- **Cannot be proven from outside.** That the one-time key was not copied can only be checked by reading the code and
  trusting the build you run; rebuilding from source closes that gap for your own device.
- **Few places.** See [`NETWORK-RULES.md`](NETWORK-RULES.md) section 15.

## 8. Starting late

| If you start | What happens |
|---|---|
| a few minutes after 18:15:05 UTC | You join the running network. Rounds that closed before you were there mint to those who were. You earn from the first round in which you relay |
| hours or months later | Same. Your node asks neighbours for every round certificate from round 0 and re-derives the history (a stranger needs no trust); it takes as long as the network has certified rounds. You get nothing for missed rounds, and nobody has to give you anything: you earn by relaying and by staking |
| with a block you cut yourself | A different headline is a different network id. Your node cannot link with the published network. This is how a fork is made on purpose |
| with the rehearsal build | You are on a rehearsal network with another id. When you install the published build the node moves rehearsal files to `networks/` and starts at 0 |

Nothing is owed to a latecomer and nothing is taken from one: the circulation grows by the rule every round, and a newcomer
who relays gets the same weight per unit of traffic as a founder.

## 9. What nobody can promise

The authors cannot promise that the network has users, that BYTE has a market value, or that no flaw remains. The rules are
public so that you can check them yourself and fork away if you disagree. Nothing in this repository is an offer to buy or
sell anything; there is no sale, no airdrop and no faucet.
