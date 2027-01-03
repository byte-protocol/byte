# Capacity with confirmers (measurements 2026-12-15, replaces the 2026-12-10 projection)

![Capacity versus number of devices: today with confirmers, and the ceiling with channels](capacity-scaling.png)

**Short answer, stated honestly:** since the confirmers with a stake (0.39, 14.12.2026) every **online** payment is secure only with a certificate, and **every confirmer votes on every certificate in the whole network**. On top of that every receipt and every certificate is gossiped to every node, and every node writes its whole ledger file after every new receipt it hears. These three costs are paid **per payment of the whole network on every node**, so capacity **no longer grows with the number of devices**. Today (0.46): about **5 to 10 secure payments per second for the whole network** measured in the lab, a calculated sustained ceiling in the single digits with a phone in the network, and at most about **100 to 1,300 per second** once the saving is fixed. **Millions per second are not reachable with this design**; they need payment channels (confirmers only when a channel is opened or settled), relay invoices bundled per epoch and confirmers split by account (sharding). None of that is built.

The 2026-12-10 projection (15,000 / 1.5 million / 15 million TPS for 1,000 / 100,000 / 1,000,000 devices) assumed «no step of a payment touches a global ledger». That was true before the confirmers; it is not true now. It remains the ceiling only for payments that need no confirmer (offline payments among own devices and contacts, TPM chip receipts) and for the channel design in section 5.

## 1. The path of one payment today (0.46, byte-mesh `d28784f`)

| Step | Who | Cost scales with | Code |
|---|---|---|---|
| Sign the receipt (number, amount, recipient) | payer | the pair | `balance.Ledger.pay` |
| `vote_ask` with the receipt, flooded 4 hops (free control message) | every node within 4 hops forwards it | **the whole network** | `node.collect_cert`, `node._vote_ask`, `VOTE_TTL = 4` |
| Vote: format + signature check, coverage from its own list, record, sign | **every confirmer, for every payment** | **the whole network** | `balance.Ledger.vote_for` |
| Certificate: votes of more than 2/3 of the stake; the payer checks every vote (today up to 4 signature checks per vote: `_take_vote` 2, `make_cert` 1, `take_cert` 1) | payer | number of confirmers | `notary.make_cert`, `check_cert` |
| Onion over the relays to the recipient; recipient checks receipt + certificate, writes its ledger | recipient | the pair | `node.pay`, `_accept_payment` |
| **Relay invoice:** each paid relay (wage > 0, standard 100 %) invoices 1 BYTE for the flat-priced payment; the debtor pays with a **second receipt that is certified the same way** | relay + debtor + every confirmer | **certificates per payment = 1 + paid relays = 4 with the standard 3 relays** | `pricing.PAY_UNITS`, `node._send_invoice`, `_invoice` |
| Gossip: the receipt (`ledger` message) and the certificate (`cert`) travel to every node | every node | **the whole network** | `node._spread`, `_spread_certs` |
| Save: a node that hears a new receipt writes its **whole** ledger state (receipts + certificates since the last checkpoint) as one JSON file, synchronously | every node | **the whole network times the list length** (grows quadratically within an epoch) | `node._ledger_list` -> `save_ledger` |
| Checkpoint every 10 minutes deletes the receipts before it | confirmers, then all | per epoch | `node._checkpoint_round` |

Layer view (byte `docs/LAYERS.md`): steps 2 to 4 and 7 to 9 are layer 4 (ledger), the onion and the invoice are layer 3.

## 2. Measured per device (Python node, the code that runs on the devices)

`tools/node_capacity_bench.py` with the byte-mesh code of build 0.46 (`d28784f`, the same build was installed on all three devices). One thread, median of three slices of 3 s. The PC was shared with other agents: three runs, range given. The phone A ran the benchmark with the app's own Python (`libbytepy.so`, Python 3.11) while its node kept running.

| Per second, one thread | PC (Windows, 32 threads, shared) | the laptop (Ubuntu, i7-4650U) | phone A 9 (MT6762G, Android, armv7 Python) |
|---|---|---|---|
| Sign a receipt | 11,000 to 31,400 | 13,400 | 1,130 |
| Check a receipt signature | 1,400 to 8,700 | 5,300 | 605 |
| **Confirmer vote** (`vote_for`: check, coverage, record, sign) | 820 to 5,200 | 1,940 | **456** |
| Check a certificate with 3 votes | 960 to 2,460 | 980 | 275 |
| Check a certificate with 21 votes (30 equal confirmers) | 64 to 446 | 122 | 36 |
| Accept a payment with a 3-vote certificate | 1,880 to 2,060 | 820 | 165 |
| Check receipt signatures on all cores | 28,000 to 37,800 (32 processes) | 6,100 (4) | not possible (the app's Python has no multiprocessing) |

Saving (`tools/ledger_save_bench.py`, `json.dumps(ledger.state)` only, without the disk write): with receipts and 3-vote certificates the state is about 2.3 kB per receipt.

| Receipts held (with certificates) | PC | the laptop | phone A |
|---|---|---|---|
| 1,000 (2.3 MB) | 13 ms | 15 ms | 133 ms |
| 5,000 (11.7 MB) | 64 ms | 67 ms | 724 ms |
| 10,000 (23.3 MB) | 157 ms | 511 ms | 1,346 ms |

Sizes: receipt 430 bytes (JSON), certificate with 1 / 3 / 7 / 21 votes 0.9 / 1.9 / 3.8 / 10.4 kB.

## 3. Measured in the local test network (PC, real nodes, one process per node)

`tools/confirmer_lab.py`: hub H, k confirmers, 1 to 4 payers and one recipient R, all linked to H over 127.0.0.1 (star; votes travel P -> H -> N -> H -> P). Free ports (the fixed test ports 1847x were held by another agent's test run), every node with `hotspot.json` `enabled: false` and `nearby.on: false`, relays 0, checkpoint rounds off. All processes share the one PC, so the hub and the confirmers compete for the same CPU: a lower bound, not a device figure.

| Run | Result | Median / p95 time |
|---|---|---|
| Certificates only (sign + collect), 1 confirmer, 4 payers x 4 threads, 15 s | **145 certificates/s** | 20 / 469 ms |
| same, 3 confirmers | **103 /s** | 35 / 611 ms |
| same, 7 confirmers | **41 /s** (5 to 7 votes per certificate) | 79 / 1,831 ms |
| Full payment P -> H -> R (1 relay), 1 confirmer, 1 payer, one at a time | **4.9 and 6.7 secure payments/s** (two runs) | 112 ms (certificate 50, onion 21, rest saving and route) / 186 ms |
| same, 4 payers x 4 threads | **9.7 and 10.8 /s** | 0.99 s / 4.7 s |
| same, 3 confirmers | **4.4 /s** | 2.5 s / 7.3 s |
| same, 1 confirmer, 16 parallel, **180 s** | **4.9 /s**, and 1,059 of 1,964 attempts failed («Connection lost», «No route»): under sustained load the hub's links broke | 2.5 s |

Every full payment over one relay produced **two certificates** at the confirmer (the payment and the relay invoice: 13.4 certificates/s for 6.7 payments/s).

Real devices, measured by task 8d98 on 14.12.2026 (0.39, not repeated here, see byte-mesh `docs/NOTARY.md`): PC -> the laptop 48.5 /s with the PC as the only confirmer, 25.3 /s with 3 confirmers (the PC alone held more than 2/3); the laptop -> PC 7.8 /s and phone A -> PC 7.0 /s with 2 to 3 votes per certificate. Short runs of 10 to 40 payments.

Not measured: a network larger than about 10 nodes, real radio links under this load, checkpoint rounds under load.

## 4. Calculated: the ceiling today (whole network, independent of the device count)

Assumptions: (a) standard 3 paid relays, so **4 certificates per payment** (1 with 0 relays or free relays); (b) one checkpoint every 10 minutes, so a node holds about «receipts per second x 600» receipts; (c) every node hears every receipt and certificate (gossip) and every confirmer votes on every certificate; (d) Wi-Fi link 1.2 MB/s (the streamed rate measured on 10.12.); (e) the per-device figures of section 2.

| Bound | Formula | phone A in the network | the laptop-class | PC-class |
|---|---|---|---|---|
| **Saving** (whole file after every new receipt) | at the end of an epoch a node holds r x 600 receipts and spends r x 600 x c seconds per new one; it saturates at r = 1/sqrt(600 c); c = save time per held receipt (phone A 135 us, the laptop 13 to 51 us, PC 13 to 16 us) | 3.5 receipts/s = **0.9 payments/s** (3.5 with 0 relays) | 5.7 to 11 receipts/s = 1.4 to 2.8 /s | 10 to 11 receipts/s = **2.5 to 2.8 /s** |
| Confirmer CPU (every confirmer votes on everything) | votes/s / 4 | 114 /s | 486 /s | about 1,300 /s |
| Bandwidth per node | per payment 4 x (receipt 0.43 kB + certificate 1.9 kB + vote request 0.5 kB) = 11.3 kB | about 105 /s (420 with 0 relays) | same | same |

Reading it:

- **The weakest node sets the figure for everyone**, because every node does the work of every payment. With today's code that is the save step: below 3 payments per second sustained even on the PC, below 1 with a phone A-class phone. Short bursts are faster (the list is short at the start of an epoch), which is what the lab and the device runs above show.
- **More devices do not help**: none of the three bounds contains N. More confirmers make it slower (more votes to send and check: 145 -> 103 -> 41 certificates/s for 1 -> 3 -> 7 confirmers in the lab).
- With the save step fixed, the next bounds are confirmer CPU and bandwidth: **about 100 payments/s with phones as confirmers, up to about 1,300/s with PC-class confirmers**, network-wide.
- Demand check with the 10.12. assumption (10 payments per device per day, peak hour x 10): 1,000 devices = 1.2 TPS peak (fits today, barely; above about 2,500 devices the sustained ceiling of today is exceeded), 100,000 devices = 116 TPS (needs proposal A), 1,000,000 devices = 1,157 TPS (needs A + B or C).

## 5. Proposals to reach millions (not built, rough numbers, calculated)

| | What | Effect | Rough figure | Decision needed? |
|---|---|---|---|---|
| A | **Housekeeping:** append-only ledger store (or SQLite) instead of the whole file after every receipt; check each vote's signature once (cache); gossip receipts in batches | removes the save bound, about 3 x less checking at the payer | network ceiling becomes the confirmer/bandwidth bound: **about 100 to 1,300 TPS** | no (code quality) |
| B | **Bundled relay invoices** (Sammel-Quittungen): a relay invoices once per epoch or per session (running sum, already planned as stage 1 in byte-mesh `docs/NOTARY.md`) instead of one certified 1-BYTE receipt per payment | certificates per payment 4 -> about 1 | **x 4: about 400 to 5,000 TPS** | small: the relay is paid later (end of epoch) |
| C | **Sharding by account:** confirmers split by the payer's account prefix into k shards, each with its own committee; `vote_ask` routed to the shard instead of flooded; receipts and certificates gossiped within the shard and to the recipient; one checkpoint per shard | each confirmer and node carries 1/k of the load | **about k x 1,000 TPS** with laptop-class confirmers (k x 450 with phones). 1 million TPS: about 1,000 shards (2,200 with phones only), 10 to 20 confirmers each = 10,000 to 20,000 confirmers | yes: a shard is secure only while an attacker holds less than 1/3 of **that shard's** stake; shards must be drawn at random per epoch, with a minimum stake per shard |
| D | **Confirmers only when settling** (payment channels with a deposit): the confirmers certify once that a deposit is locked for one contact; after that the payer sends signed running balances directly (secure: the deposit cannot be spent twice); the final balance is certified when the channel is settled, with a dispute window | the volume no longer touches the confirmers; capacity grows with the devices again | per pair limited by signing and the link (30 to 60 acknowledged receipts/s over Wi-Fi, measured 10.12.): ceiling **N/2 x 30 = 15,000 / 1.5 million / 15 million TPS** for 1,000 / 100,000 / 1,000,000 devices; confirmers see only openings and settlements (one per device and day = about 12 to 23 certificates/s at 1 million devices) | yes: money in a channel is bound to one contact until settled; the recipient (or a helper) must be online within the dispute window |
| E | **Rust node** (or the Rust core as the ledger engine) instead of the Python node | 5 to 20 x per core (Rust: 17,500 to 38,000 signatures and 9,000 to 10,600 checks per s and thread on 10.12. vs. 1,130 / 605 on the phone A in Python) | multiplies A to C | no (large work) |

**Path to millions:** D carries the volume (it is the only proposal whose ceiling grows with the number of devices), B and C carry the one-off payments outside channels, A comes first because without it everything stays in the single digits. Without D, millions per second would need about 1,000 shards and tens of thousands of confirmers (C), which is possible on paper but makes each shard much easier to attack than one large committee.

## 6. Older link measurements (2026-12-10, still valid)

| Link | Result | Status |
|---|---|---|
| Wi-Fi / LAN (PC to the laptop over a phone hotspot network, TCP, `tools/link_capacity.py`) | streamed: 5,500 receipts/s at 216 bytes (9.8 Mbit/s), 4,500 /s at 344 bytes; with one acknowledgement per receipt: 30 to 60 /s (round trip about 16 to 30 ms) | ✅ working (measured) |
| Sound, ultrasound band 18.3 to 19.85 kHz, robust / fast step | 216-byte receipt: 34.1 s / 23.6 s airtime | 🔧 in development (offline in memory, `tools/sound_capacity.py`) |
| Sound, audible modem over the air between real devices | byte-exact on five device pairs | ✅ working |
| ESP32 USB serial | 115200 baud, about 2.7 receipts/s with badge | ✅ working |
| Rust core per device (`examples/capacity_bench.rs`) | sign 17,500 (PC) / 22,800 (the laptop) / 37,900 (phone C) per s; check with chip badge 7,400 / 4,800 / 6,000 per s | ✅ working (the devices run the Python node, not this core) |

**Comparison** (sources: [Bitcoin Wiki: Scalability](https://en.bitcoin.it/wiki/Scalability) and TPS explainers found by web search on 2026-12-10, contents not checked in full): Bitcoin about 7 TPS sustained; Visa about 1,700 to 2,000 TPS on average, claimed capacity more than 65,000 TPS. Today's BYTE network with confirmers is in Bitcoin's range, not Visa's.

## Reproduce

- Per device: `python tools/node_capacity_bench.py BYTE_MESH_DIR 3` (PC, the laptop: `python3 -s`; phone A: the app's `libbytepy.so` with `PYTHONHOME`/`PYTHONPATH` of the app and the code in `files/node-py/code`).
- Saving: `python tools/ledger_save_bench.py BYTE_MESH_DIR`.
- Lab: `python tools/confirmer_lab.py BYTE_MESH_DIR OUT.json --mode cert|pay --confirmers 3 --payers 4 --threads 4 --secs 15`.
- Raw results: `docs/measurements/confirmers-capacity-2026-12-15.json`; chart: `python tools/capacity_chart.py`.
- Older link figures: `cargo run --release --example capacity_bench 3`, `tools/sound_capacity.py`, `tools/link_capacity.py`.
