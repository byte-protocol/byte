# Genesis distribution: fair launch like Bitcoin, start 3 January 2027

How BYTE come into existence and reach people, what is built, what is still open, and what will be disclosed at the
public start. The rule itself, number by number, with the attack simulations: byte-mesh [`docs/REWARD.md`](../../byte-mesh/docs/REWARD.md);
the plain-language summary: [`START-RULE.md`](START-RULE.md); the network bootstrap: byte-mesh [`docs/MAINNET.md`](../../byte-mesh/docs/MAINNET.md).
Companion for identities and names: [`IDENTITY-AND-NAMES.md`](IDENTITY-AND-NAMES.md). One-page pictures:
[`identity-and-genesis.png`](identity-and-genesis.png) (identity and names) and [`byte-overview.svg`](byte-overview.svg) (how BYTE flows and the core, [`OVERVIEW.md`](OVERVIEW.md)). Levels as in [`STATUS.md`](STATUS.md). Nothing is online, nothing is real money yet.

## 1. The model

| | Rule | Where |
|---|---|---|
| Supply | **no upper bound** since 0.133, named in the block in its rule: `max_supply` is `null` with «supply:halving:32EB/20000/1YB/1EB/1000s» (task 2b49 + 8990): exactly **1 YB** is minted in the first 45,000 rounds (17.1 months), then 1 EB a round for ever; 1.585 ZB = 2^97 − 2^16 units with «supply:2^80/2^16» (0.125–0.131, task 0a10); 6.338 ZB with «supply:2^82/2^16» (0.122–0.124); **21 YB** = 21 × 10²⁴ BYTE before (21 = 2 × 50 EB × 210,000). The circulation starts at 0 and every BYTE is minted by the round reward | byte-mesh `mesh/reward.py` `schedule`, `TOTAL` (`None`), `cap_at` |
| Genesis block | allocates **nothing**. It carries the date, the headline of the day, the cap and a one-time issuer key that is discarded. A block with an allocation to anyone is refused by every node | `mesh/fairnet.py` (`fairnet.check`) |
| Round | **10 minutes**; round 0 = **3 January 2027, 18:15:05 UTC** (the time of day of Bitcoin's genesis block) | `reward.START`, `ROUND_S` |
| Reward | since 0.133 the **fine halving to 1 YB, then a constant tail**: a round of 1000 s pays **32 EB**, then **16 EB**, then **8 EB** (an era is 2×10⁷ s = 20,000 rounds, 231 days, every halving exact) until exactly **1 YB** is minted (after 45,000 rounds = 17.1 months), then **1 EB a round for ever** (31.5 ZB a year, about 3 % of the circulation a year, falling slowly), never 0, **no upper bound**. Rounds 0–19,999 pay 32 EB, 20,000–39,999 pay 16 EB, 40,000–44,999 pay 8 EB, from round 45,000 every round pays 1 EB; a round that would pass the 1 YB line would be cut to the rest (here the line falls on a round boundary). Circulation: 0.64 YB after 7.6 months, 0.82 YB after 1 year, exactly 1 YB after 17.1 months, 1.02 YB after 2 years, 1.11 YB after 5, 1.27 YB after 10, 1.59 YB after 20, 1.90 YB after 30; growth a year 3.1 % in year 2, 2.5 % in year 10, 1.7 % in year 30 (the share falls slowly, never to 0); peak 32 EB per 1000 s = 32 PB/s. 80 % relays / 20 % stakers; 0.125–0.131 2^80 units ≈ 12.09 PB per round of 600 s, halving every 65,536 rounds (81 eras, last minting round 5,308,415 ≈ 101 years); 0.122–0.124 2^82 units ≈ 48 PB per round (83 eras); before **50 EB per round**, **halving every 210,000 rounds** (73 eras), never below one unit until the sum is exactly 21 YB (last minting round 20,579,999) | `reward.schedule`, `reward.reward(r)`, `reward.emitted` |
| Split | **20 %** to stakers by stake, **80 %** to relays with a verified security chip by drawn wage tickets; while nobody has weight, equal shares to the taking part accounts | `reward.rule_receipts`, `lottery.settle` |
| Fees | a fee with a receiver goes to that receiver (contact request); a fee to the rule account (own name, change of name, network fees) joins the **next round's reward** and is split like it; the cap is untouched | `reward.pots`, `names.pot_fees` |
| Founder | **0**. The maintainers earn like everybody by relaying from round 0 | — |
| Special accounts | **none**: no search account, no fund, no team account (an earlier plan with a search account and a fund was struck as a premine) | `fairnet.check` |
| Genesis entry | cut offline on the day: name = `BYTE \| 2027-01-03T18:15:05Z \| <headline of the day>`, hashed into the network id; thanks to Satoshi in the block | `fairnet.make`, `python -m mesh.fairnet new` |

## 2. What exists today

| | Where | Level |
|---|---|---|
| Units: every amount is a whole number of units, 1 BYTE = 10⁸ with the rule tag `units:8` (every block since 0.122; older networks 1 BYTE = 100); smallest receipt 1 BYTE; amounts shown in byte units B … YB | `mesh/units.py`, byte-app `ui/unit.js`, [`UNITS.md`](../../byte-mesh/docs/UNITS.md) | ✅ |
| Schedule (all four rules: no cap, 1 YB then 1 EB for ever / fine halving / 20,000 rounds an era; 1.585 ZB / 2^80 / 2^16; 6.338 ZB / 2^82 / 2^16; 21 YB / 50 EB / 210,000), exact sum, dates of the eras | `mesh/reward.py` | ✅ `tests/test_reward.py`, `tests/test_supply_audit.py`, `tests/test_halving_8990.py` |
| Rule account without a key; rule receipts derived by every node, never gossiped, never faked, reload-safe, no overdraft, cap enforced | `mesh/reward.py`, `mesh/balance.py` | ✅ |
| Fair genesis block with date and headline in the network id, nothing to anyone; the current builds carry a dress-rehearsal block | `mesh/fairnet.py`, `mesh/mainnet_genesis.json` | ✅ `tests/test_fairnet.py`, `tests/test_mainnet_start.py` |
| Main network by default; the old test network only as a developer option; link key bound to the network id; data of another network moved aside | `mesh/network.py` | ✅ |
| Commit-reveal beacon in the node, closing list per round, wage tickets, settlement two rounds later | `mesh/rounds.py`, `mesh/lottery.py` | ✅ unit + lab (`tools/start_rehearsal.py`, six nodes, 22 steps, three green runs in a row) |
| 20/80 split with stake 0 allowed and the start rule | `reward.rule_receipts` | ✅ `tests/test_payout_split.py`, `tests/sim_payout_ratio.py` |
| One place per device by the security chip: TPM binding (PC), Android key attestation with a locked boot loader (phone); no chip = fees only, no relay share | `mesh/places.py`, `mesh/attest.py` | ✅ unit, attack simulation `tests/sim_sybil_lines.py`; real phones: only the PC has a verified chip in the test fleet |
| Fees of the previous epoch join the next round | `reward.pots`, `names.pot_fees` | ✅ `tests/test_names_free.py`, lab step |
| Explorer: in circulation, max supply, round reward, wage tickets; History: where every BYTE came from | `mesh/explorer.py`, byte-app `ui/payout.js`, `ui/history.js` | ✅ |
| Round-close certificate by the confirmers | `mesh/notary.py`, `mesh/lottery.py` | ✅ `tests/test_late_cert_cap.py`, `test_round_certs_resend.py`, `test_lone_node_0242.py` (2027-01-01); on the devices since the dress rehearsal of 0.180 (stage E3 below) |
| Data ride over the drawn relays | — | 💡 (stage E2b) |
| Rust core with the same rule | `byte/src/balance.rs` | 💡 (the Rust core still has a fixed genesis allocation and no mint) |

## 3. Stages until 3 January 2027 and after

| Stage | What | Done when | Level |
|---|---|---|---|
| E0 | Model decided, rule in the node, tests | tests green | ✅ |
| E1 | Units, main network by default, dress-rehearsal block | suite green, one build on all devices | ✅ |
| E2 | Beacon, wage tickets and settlement in the node; Explorer and History show the reward | lab with six nodes green three times in a row | ✅ |
| E2b | Paid traffic rides over the drawn relays (weight = bytes carried, not tickets received); ticket counted only when certified before the next seed | lab shows a relay without customers earns nothing | 🔧 |
| E3 | Round close: the confirmers certify the digest of a round (closing list, seed, tickets, fees); nodes mint only with the certificate and adopt the certified view; start share only to chip places; checkpoint takes rule receipts by minted round | partition test: two halves settle late, never twice | ✅ (dress rehearsal 10 on the real devices since 2026-12-31: every node mints only certified rounds, nothing is final under two chip places; a late certificate was minted again on every node with equal balances, 0.183) |
| E4 | Dress rehearsal on all real devices from data zero, 48 hours of rounds | balances equal on every device, Explorer and History agree | 🔧 (first rehearsal done, repeated after every rule change) |
| E5 | Audit preparation: scope, fuzzing of rule receipts, honest-limits list, legal question list | documents in `docs/` | 🔧 |
| E6 | **3 January 2027:** genesis block with the headline of the day, round 0 :05 UTC, the own devices start at 0 | block checked, round 0 settled on every device | planned |
| E7 | Public start: code public, genesis block and the whole ledger since round 0 published, the solo-phase share stated, audit and legal answer in hand | the maintainers' explicit yes | open |

## 4. The solo phase, stated plainly

Payout runs from round 0 while only the maintainers' devices run the network. One relay alone receives the whole round
reward until a second place appears: about 0.24 % of the supply per week, 1 % per month, 12.5 % in the first year. If
the public release comes ten months after round 0, the devices that ran alone hold about 10 % of the supply at that
moment, earned by the rule but alone. Bitcoin's early share came the same way, in public; here the network is closed
until E7 (a join key). What makes it a fair launch rather than a silent premine is §6: every rule receipt can be
verified by anyone from the published ledger, the code and the genesis block are public, and the share is stated
before anyone joins. Round 0 does not wait for the public release: the maintainers decided on 14 December 2026 to start with payout on
3 January 2027, as a fair launch without a founder share. The solo-phase share is therefore stated at the public start (§6, item 4).

## 5. How a newcomer gets the first BYTE

Direct connections are free; relays with wage 0 are free; relaying for others earns the wage; a device with a verified
chip earns the round reward; hosting a site earns the host rate from visitors; a friend can send the first BYTE as a
gift. Sharing internet (gateway) is never free. There is no faucet, airdrop or sign-up bonus: each would be a Sybil
target and a special case.

There is no credit either: a relay advances the next hop's price from its own balance before it forwards
(`node._relay`: «own balance does not cover the relaying»), so a fresh device with 0 BYTE can relay only where the next
hop costs 0 or it is the last hop. Its first income therefore comes from the round reward of its verified chip place
(every participating place holds a free minimum lot each round, `lottery.PLACE_LOT`, decided 21 December 2026), from
free relaying and hosting, or from a contact's gift; a node without a chip (a server, for example) has no round
reward and starts with a gift. Decided 14 and 21 December 2026 (`OWNER-DECISIONS.md`).

## 6. Disclosure at the public start (E7)

1. Code of node, app and rule public, with the tests of §2.
2. Genesis block published (the headline proves the date; the network id).
3. The whole ledger from round 0, so anyone can rerun the settlement of every round and get the same receipts.
4. A README row: rounds relayed alone, share received, the accounts that hold it.
5. Audit report and the legal answer, published or summarised.

## 7. Open points

- **Agreement on minted amounts** (E3): until the round-close certificate exists, two nodes with a different view of a
 round mint different amounts; today's lab agrees by timing. Listed in [`START-RULE.md`](START-RULE.md) §9 A to F with
 the other gaps the audit of 16 December 2026 found.
- **Legal:** the treatment of a payment token issued by a rule without an issuer, and of relaying income, in the
 maintainers' jurisdiction; a lawyer before any public start.
- **Audit:** independent review of reward, beacon, Sybil rules, agreement on rounds, before E7.
- **Rust core:** carries the receipt model but not the mint; to be aligned or marked as a simulation of the old rule.
