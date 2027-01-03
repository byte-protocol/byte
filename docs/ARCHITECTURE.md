# BYTE core: architecture (prototype, 2026-12-10)

Basis: draft v0.8 and the topic register in the internal reports folder, plus the owner's decisions of 2026-12-10. The latest decisions take precedence:

- Protocol only. No sale, no ICO, no fiat. Financial regulation later.
- Fixed total supply, no negative balances, no credit, portable like cash .
- No neighbor slips, no locks across several hops, no Tmax, no dispute rule. "Leave out everything that makes the protocol bigger."
- Double-spend protection as a **chip receipt behind the `Vault` interface**. For now only a software simulation is built; the hardware chip comes later. No global consensus or blockchain logic .
- Prices are free in both directions, including 0. Balance can be gifted freely, across any number of hops, without upper limits.
- Only the protocol core first. Real routes (internet, telephony) come later and must be able to attach without a protocol change .
- Anonymous, encrypted, private. A voluntary, anonymous statistic is planned for a later explorer .
- **The only acceptance rule :** A receipt is valid offline only with the signature of a confirmed hardware chip (attestation). Without a chip, the recipient accepts it only once they can check online. Reconciliation without dedicated nodes, using lists of redeemed receipts that are exchanged during DISCOVER/OFFER/CONNECT (gossip). No confirmers, no amount limits. "At your own risk" warning mode, double-spend proof and chip blocklists are therefore removed from the core.

**Deviation:** Draft v0.8 chose a confirmer group (5 of 7, FastPay) for double-spend protection. The code follows the owner's later directive (vault, no global consensus). Confirmers are not built (section 0).

## Status levels

Every function and feature in this documentation carries exactly one of three levels. Nothing is called "working" without evidence.

| Level | Meaning |
|---|---|
| ✅ **working** | Really tested: on real devices, or by real tests that pass. |
| 🔧 **in development** | Code exists or was started, but it is not tested end to end. |
| 💡 **planned** | An idea only. No code yet. |

### Status of the architecture parts

| Part | Level | Evidence |
|---|---|---|
| Receipts, vault interface, software vault, acceptance rule | ✅ working | core tests (`double_spend`, `attacks`, `stress_test`, `fuzz`) |
| Gossip of redeemed receipts and reconciliation (4a) | ✅ working | `reconcile` and `simulation` tests |
| Encrypted link, network separation | ✅ working | `link` unit tests, `network_separation` tests |
| Prices and relaying through onion layers (5, 6) | ✅ working | simulation tests; Python node on real devices (section 10) |
| Collector for devices without a chip | ✅ working | tests; ESP32 on real hardware, 15 of 15 checks |
| 12-word account module | ✅ working | 27 tests (wiring into apps: 🔧 in development; the node serves its own backup words and restore instead, byte-mesh `mesh/words.py`) |
| Coin vault (4b) | ✅ working | `coins_sim` tests, simulation only |
| Hardware-backed keys (Android TEE, PC TPM) signing receipts in the field-test node | ✅ working | `byte-fieldtest` on real devices (Python, ECDSA P-256) |
| Hardware chip as vault in the Rust core, one-use key per coin | 💡 planned | no code yet; no tested device has a qualifying chip |
| Voluntary statistics (8) | 🔧 in development | only the hook, nothing is sent |
| Real transports for the Rust core (7) | 🔧 in development | only `MemoryTransport`; the Python node and `byte-routes` carry the real transports |
| Telephony and radio routes (7) | 🔧 in development | modem simulated, drivers against mock back ends, nothing tested on a real call or radio |
| Automatic route discovery in the Rust core, return paths, padding of onion sizes, persistent node storage (9) | 💡 planned | not started |
| Names, price suggestion by the core| 💡 planned | not started |

## Overview at a glance (audit 2026-12-11)

Short map of the whole system. Facts are taken from the code; open points are marked *open*.

**Layers, bottom to top** (owner 14.12.2026 «Zusammenziehen, ja»: four core layers, everything else a service above
them; the one picture with module lists, debts and tests: [`LAYERS.md`](LAYERS.md), image `layers.png`)

| # | Core layer | Python node (`byte-mesh/mesh/`) | Rust core (`byte/src/`) |
|---|---|---|---|
| 1 | Keys: identity = account (12 words), device key = certificate of the account, keys at rest, anonymous name, own devices | `crypto`, `keystore`, `address`, `anonname`, `owndevices` | `crypto.rs`, `module/account` |
| 2 | Link: encrypted neighbour connection, neighbours, free control channel; the ways are drivers under it | `link`, `codebook`, `nearby`, `hotspot`, `bt_*`, `ble_auto`, `ble_chat`, `esp32_bridge`, `p2p`, `meet`, `sneakernet`, `sms`, `phone/` | `transport.rs`, `link.rs` |
| 3 | Relay + price: onion relaying, ONE price rule (bytes × factor per forwarder, 0 … any), invoice per link, route choice, number of relays, fair share | `pricing`, `route_selection`, `privacy`, `fairshare`, `relayways`, `hub` | `relay.rs`, prices/invoices in `node.rs` |
| 4 | Ledger (BYTE): fixed genesis amount, the signed numbered receipt is the money, coverage, two classes, fraud proofs, witnesses, chip as optional signer | `balance`, `fraud`, `witness`, `tpmchip`, `tpmproof`, `testnet` | `balance.rs`, `vault.rs`, `coins.rs` |
| — | **Services above the core** (replaceable, use the core, never used by it): ByteSearch, hosting and files, programs, live channels, chat/calls/contacts/profile, names and explorer, gateway (= relay into the internet), updates and welcome page | `search*`, `finder`, `rank_guard`, `crawler`, `popular`, `ble_lookup`, `shares`, `filegrant`, `programs/`, `livestream`, `contacts`, `call/`, `names`, `explorer`, `internet_exit`, `whole_device`, `webgate`, `update`, `buildinfo`, `welcome` | `stats.rs` |
| — | Apps: desktop, Android, ESP32, iPhone web app; tests, build, releases | `byte-app/`, `byte/esp32/`, `byte-routes/esp32/`; `tests/` in every repo, `byte-app/.github/workflows/build.yml`, `byte-mesh/tools/release_manifest.py` | |

Rule: a core layer uses only layers below it; no core module imports a service (three known debts listed in byte-mesh
`mesh/layers.py`, checked by `tests/test_layers.py`). Relay (3) and ledger (4) are joined only in the node: an invoice is
paid with a receipt. ByteSearch is a client of the network, not core (the «Google» of BYTE). Files were not moved yet.

The Rust core (`byte/src`) is the reference for the four core layers and only has an in-memory transport. The Python node
(`byte-mesh`) is what runs on the real devices. `byte-fieldtest` is a separate field-test protocol (ECDSA P-256, coins);
the three wire formats are not compatible (*open*: one protocol).

**Two channels**

| | Free control channel | Paid data channel (BYTE) |
|---|---|---|
| Carries | Rust core: `Offer`, `Redeemed` list, `Invoice`, `Receipt`. Python node additionally: topology, names and addresses, ping, own-device sync, update manifest | `Data`: onion layers with chat, BYTE pages, files, web through the exit |
| Cost | nothing | Python node (devices): the relay's wage as a percentage of the relayed bytes, 0 % free, 100 % = 1:1 (as many BYTE as bytes), up to 500 %; Rust core: price per byte (`set_price`, not yet on this model); the sender sees the route price beforehand |
| Default | free | relay 100 % = 1:1 (off until the owner says yes at the first start); internet sharing off, when on 100 % and never free; a relay may switch to free (switch «Free» or 0 %, e.g. open hotspot) |
| Lean? | Rust core: offers and gossip have caps. Python node: bounded by the fair-share rule below | |

The channel for consensus and control is the free one; user content (also chat) goes through the data channel, which
is free between direct neighbours and over free relays; every other relay asks at least 1:1. *Open:* own devices are
not exempt: a relay that is not free charges its owner's other devices too (`byte-mesh/mesh/node.py` `_relay`). Name fees (`mesh/names.py`) go to the Team
fund; they are a price for a name, not a transfer fee.

**Spam rule (one rule, no fees):** every node splits its forwarding capacity evenly among its direct neighbours
(links); gateways do the same per incoming session. Store and forward for offline receivers is capped per link. Code
and load test: `byte-mesh/docs/FAIRSHARE.md` (✅ for the Python node; web gateway hook 🔧; Rust core 💡).

**Devices and ways** (measured 2026-12-11): Wi-Fi between PC, the laptop (Linux), phone B (Linux armv7) and two phone D
phones (Termux node) ✅; internet through the PC exit ✅; ESP32 ✅; ultrasound the laptop ↔ phone B ✅; Bluetooth RFCOMM
PC → the laptop ✅; hotspot without router ✅ (2026-12-31: a phone without root hosts a Wi-Fi Direct group, a second phone joins, link in 6 s); Bluetooth ✅ between computers (classic Bluetooth (RFCOMM) in the node between computers, measured 2026-12-31: link 65 s after the switch, 238-327 kbit/s, 1 BYTE payment in 286 ms); SMS and phone call: simulation only 🔧; iPhone: web app through a gateway 🔧.

## 0. Core and optional modules 

The **core** stays minimal and has one rule: A receipt with a valid chip credential (or from the genesis) is accepted by the recipient immediately, even offline, exactly once. A receipt without a chip waits until the recipient can check online against the list of redeemed receipts (section 4a).

| Part | Files | Role |
|---|---|---|
| **Core** | `crypto.rs`, `balance.rs` (genesis, receipt, credential), `vault.rs` | identity, receipt, accept exactly once, offline only with a chip |
| **Core** | List of redeemed receipts + gossip (`Message::Redeemed`, `waiting`, `set_online` in `node.rs`) | reconciliation without dedicated nodes, checking of receipts without a chip |
| **Core interface** | `transport.rs`, `link.rs` | exchangeable route, encrypted neighbor connection |
| optional module | `relay.rs` + prices and invoices in `node.rs` | paid relaying through onion layers |
| optional module | `Till::Collector` | devices without a chip carry receipts for their owner; the owner has to verify |
| optional module | `stats.rs` | voluntary, anonymous statistics for an explorer |
| module outside the core| `module/account` (separate crate) | account without a chip, keys from 12 words, encrypted backup on your own devices, maturity; uses only the public core interface (`docs/RECOVERY.md`) |


There are no confirmers or witnesses (5 of 7), not even as an option (owner,, confirmed). Should such a layer ever be added, it would attach at the `Vault` interface or at `Receipt::with_chip` without any core change.

Update 2026-12-14 (owner 10:43: no blockchain or token binding for now, proven security building blocks instead): the Python node (byte-mesh, the code on the devices) carries three such blocks beside the core: fraud proofs (`mesh/fraud.py`: two receipts of one number = a self-contained proof, spread like receipts, the key blocked wherever it arrives), an online notion made of fresh signed list heads from K distinct neighbours plus countersignatures of received receipts (`mesh/witness.py`, the ping is display only), and keys encrypted at rest (`mesh/keystore.py`). They attach at the ledger (`Ledger` in `mesh/balance.py`) and at the node's messages; the Rust core is unchanged. Scope and limits for an audit: `AUDIT-SCOPE.md`.

Update 2026-12-14 (owner's decision: an online payment must be confirmed; a double spend must not be able to happen at all): the Python node has **confirmers with a stake** (byte-mesh `mesh/notary.py`, `docs/NOTARY.md`), which supersedes «no confirmers» (§0 and the sentence above) and «no blockchain» for ONLINE payments: once anybody has locked BYTE as a stake, a receipt without a chip is secure only with a certificate of confirmers holding more than 2/3 of the stake (one vote per slot, no blocks, no global order; a double vote slashes the stake; checkpoints every epoch delete the receipts before them). Without any stake the witness rule below stays (start phase). Offline payments among own devices and contacts stay the trust class The Rust core is unchanged (no confirmers in `balance.rs`); the acceptance rule «offline only with a chip» stands.

Update 2026-12-14 (owner: «a transaction is only a (secure) transaction when it is secure; otherwise it is an offline payment, handled apart and clearly visible as such»): the Python node keeps two classes of a payment. **Secure** = the recipient checked it online against the list (K witnesses) or it carries a real chip credential; **offline payment (unconfirmed)** = everything else, including a receipt to me that reached my list by gossip while I had no online check. Only secure money is *available* (`Ledger.available`, shown as the balance and the only money `pay` and relay promises may spend); offline payments are listed apart (`Ledger.pending_in`, `/api/status` `pending_in`) and become secure by themselves at the next online check (`confirm_online`). The payer learns the class in the answer (`/api/pay` `state`), keeps it per receipt (`payments_out`), and hears when it flips: `pay_ok` from a direct neighbour for free, or by asking (`/api/pay_check`, kind `pay_status` over the normal route). Tests: byte-mesh `tests/test_payment_state.py`, byte-app `tools/sendbyte_test.py`.

`node.rs` and `sim.rs` put everything together for demonstration. The optional modules can later be made switchable as Cargo features.

## Advantage: one network for all your devices

BYTE connects all devices at home without making you choose a device, a route or an operating system each time. The route is chosen by BYTE from the available links (LAN/Wi-Fi, sound, Bluetooth, radio, ESP32 small devices). Platforms: Windows, Linux, Android.

✅ working on real hardware (2026-12-10): sound on five device pairs (the laptop to phone C, phone C to the laptop, PC speakers to the laptop, the laptop to PC, PC speakers to phone C); sending PC to the laptop over the LAN; the ESP32 collector. ✅ since then (2026-12-31): classic Bluetooth (RFCOMM) in the node between computers, measured 2026-12-31: link 65 s after the switch, 238-327 kbit/s, 1 BYTE payment in 286 ms; hotspot without router between two phones. 🔧 in development, not tested on real devices: radio, Bluetooth between two phones, data over phone calls, iOS (simulator build only).

## 1. Language: Rust

- **Runs on all target devices:** Windows, Linux, macOS, Android (NDK, bindings via `uniffi`/JNI) and iOS. On ESP32, Rust runs through `esp-rs`; a `no_std` core is possible there later (profile ETP Micro).
- **Memory safety without a garbage collector.** A protocol that protects balances must not fail because of buffer overflows. Go would need a runtime and is weak on ESP32.
- **Proven crypto building blocks:** `ed25519-dalek`, `x25519-dalek`, `chacha20poly1305`, `hkdf`, `sha2`. There is no home-grown cryptography.
- **Already proposed during the design discussion:** B50, B58 name `byte-core` in Rust.
- Overflows are checked (`checked_add`/`checked_sub`, amounts as `u128`). The Rust types enforce that there is no negative balance.

## 2. Layers

```
 Application (later: BYTE Connect, explorer, names ...)
 ─────────────────────────────────────────────────────
 node.rs Node program: 5 basic operations, list of redeemed receipts + gossip, prices, invoices, till
 relay.rs DATA: onion layers, commitment per hop, same byte count for everyone
 balance.rs Genesis, receipt, credential, chip check (with_chip)
 vault.rs VAULT interface (now SoftwareVault, later a chip)
 stats.rs Opt-in hook for an explorer
 link.rs CONNECT: encrypted neighbor connection, replay protection
 crypto.rs Key identity, envelopes for the recipient only
 transport.rs TRANSPORT interface (now memory, later internet, telephone ...)
```

The five basic operations from B70:

| Operation | Implementation |
|---|---|
| DISCOVER, OFFER | `Message::Offer`: profile and price per byte, signed, passed on for free up to `range` hops; plus `Message::Redeemed` with the part of the list that the neighbor does not have yet |
| CONNECT | `link.rs`: handshake in three messages; afterwards `Message::Redeemed` with the whole list |
| DATA | `Message::Data`: onion |
| TRANSFER | `Message::Receipt`, plus `Invoice` (settlement of relaying) |

## 3. Identity and keys

- **Node key:** Ed25519 for signing, X25519 for encryption. It is the identity in the network (`NodeId`), without a name, number or address. The `Profile` binds both public keys together with a signature.
- **Account key:** It lives in the vault and is separate from the node key. This way network traffic cannot be linked to the balance. A device without a chip (collector) has no account of its own.

## 4. Balance: chip receipt behind the vault interface

**Genesis:** A one-time key signs the allocation (e.g. everything to a start account) and is destroyed immediately. It never leaves `Genesis::create`. In the Rust core nothing is created after that; **in the main network (byte-mesh since 0.67) the genesis allocates nothing and every BYTE is minted by the round reward by the rule of the network (no upper bound since 0.133: 1 YB in 17 months, then 1 EB a round for ever; cap 1.585 ZB in 0.125–0.131, 21 YB in old networks)** (`docs/START-RULE.md`). The network ID is the hash over name, manufacturer roots and issuer key. A receipt from another network is therefore never valid.

**Paying:** `Vault::pay(to, amount, reference)` debits, increments a running counter and signs the `Receipt {network, from, credential, to, amount, counter, reference, sig}`, all in one step. Since receipt format v2 (2026-12-11, protocol version 3) the signature also covers a digest of the chip credential, so nobody on the way can strip or swap it (security review F4; tests `balance::tests::f4_credential_strip_breaks_signature`, `tests/stress_test.rs::repelled_modify_receipt`). There is no negative balance. An amount of 0 needs no receipt (price 0 = no booking).

**Accepting:** `Vault::accept(r, online_checked)` checks:
1. network, amount and signature;
2. whether the ID (payer, counter) is already known: the same receipt is a replay, a different one is a double spend; both are rejected;
3. whether the receipt is addressed to this account;
4. whether it carries a valid chip credential (vault key confirmed by a manufacturer root from the genesis, `Receipt::with_chip`) or comes from the genesis. If not, only with `online_checked`, otherwise `Error::Offline`.

Then it is credited exactly once. There is only one balance, no separate pot.

**Gifting across several hops** is the same receipt; it just travels as `Content::Receipt` inside an onion. Intermediate nodes do not book anything, so no locks, no return path and no Tmax are needed. **Cash route:** `Delivery::Manual` makes the receipt available to carry along (under 2 kB). A bus, a USB stick or a radio message carries it, and the recipient verifies it without a network.

**Collector** (`Wallet::Collector`): Devices without a chip (routers, ESP32, TVs) carry receipts for their owner's vault, including receipts without a chip. They check format and signature, reject duplicates and hand the receipts over later. The owner has to accept and verify. Collectors cannot spend anything.

### Why this form is the simplest workable one

| Variant | Core size | spend offline | Catch |
|---|---|---|---|
| Neighbor slip with frame (v0.2 to v0.7) | large (pair states, locks, Tmax, disputes) | only with a counterpart | credit, struck by the owner|
| Confirmer group 5 of 7 (v0.8) | small, but needs global consensus | no, 5 confirmers needed | contradicts the directive ; an island without a connection cannot pay |
| Blockchain | largest | no | rejected during the design discussion |
| **Chip receipt + gossip (chosen)** | **one rule, lists over existing messages** | **yes, with a chip** | security depends on the chip (below) |

### What a real vault (hardware) has to provide

It only needs a new implementation of the interface, no protocol change:
1. The key is generated in the chip and cannot be exported.
2. Debiting, incrementing the counter and signing are a single, inseparable step.
3. The counter is also protected against restoring a backup (rollback protection).
4. An attestation from which the network root makes a `Credential`.

The feasibility report `reports/byte-feasibility-chip-receipt.md` (2026-12-10) states:
- According to expert sources, double spending without internet can be **made much harder with chips, but not provably impossible**: chips have been cracked before.
- Newer Android phones with single-use keys (`setMaxUsageCount`) are the most suitable. This has not been verified on a device.
- iPhone, PC, TV and ESP32 can only be collectors for now, without a manufacturer contract.

The manufacturer roots are in the genesis. Nobody is blocked: if the same number of a payer shows up twice, the version heard first wins and the second is discarded (section 4a).

The report recommends amount limits for payments without internet. This contradicts the owner's "no limits" (confirmed). The core therefore has no limits on payments.

**Honest limit of the software vault:** In the simulation it only plays a chip and can be copied. The tests show this:
- Two devices with the same key can give the same balance to two different recipients offline; both accept.
- The lists only prevent a third acceptance. A real chip already prevents the second (not verified on a device).

The software vault is therefore only suitable for tests and test balances (B64).

## 4b. Coin vault (owner)

Next to the account vault there is now `src/coins.rs`: balance as coins (powers of two), each with a single-use key in the chip, a provenance chain back to the genesis, valid offline only with an unbroken chain of attested single-use keys, reconciliation as a delta over short IDs, history trimming, and a double spend marks only the affected strand. Software simulation with tests (✅ working); using it in the node is 💡 planned, the node still uses the account vault. Details, measurements and open points: `docs/COINS.md`. Measurement app for phones: `android/measureapp`.

## 4a. Reconciliation (gossip) (owner)

**Rule:** With a chip (or from the genesis) a receipt is valid immediately, even offline. Without a chip the recipient accepts it only once they can check online. No dedicated nodes, no confirmers, no amount limits, nobody is blocked.

**Procedure:**
1. Every node keeps a list of redeemed receipts: its own and learned ones, as full signed receipts (`Node::redeemed`).
2. On CONNECT it sends the neighbor the whole list; on DISCOVER/OFFER (sending or receiving an offer) only what the neighbor does not have yet (pointer per neighbor). Message `Message::Redeemed`, at most 4096 entries; longer ones are rejected entirely.
3. An entry is accepted only if it is validly signed, its number is new and it is covered (chip/genesis always). This way throwaway keys cannot flood the lists, and counterfeit money without a chip is never covered. The first version heard wins.
4. A receipt without a chip goes into `waiting` (at most 1000); the recipient gets `Error::Offline`. As soon as the node is online (`set_online(true)`, set by the app) and on every new list, it checks:
 - Number (payer, counter) already redeemed? Same content = replay, different = double spend, discarded.
 - Covered? Sum of all known receipts of the payer including this one ≤ sum of the known redeemed receipts to the payer. Otherwise it keeps waiting.
 - It is accepted as a normal balance.

**Why full receipts instead of 16-byte entries** (ID + fingerprint): The coverage check without a chip needs amount and signature.

**Measurement** (`tests/reconcile.rs`): 5 nodes in a chain, 20 payments. After 4 offer rounds everyone knows 21 entries, JSON 24,846 bytes (today about 1.2 kB per receipt as JSON; a later binary form makes it much smaller). `cargo run --bin byte-sim`: Felix (without a chip) pays Eva 20; Eva offline: waiting 1; Eva online: waiting 0, balance +20, total supply stays 1,000,000.

**Limits:**
- A copied software vault (or a cracked chip) gets two acceptances through offline; the lists only prevent the third.
- Without a chip only what has already arrived by gossip counts. If someone without a chip pays on two separate islands at the same time, both can go through until the lists meet.
- Neighbors see account pseudonyms and amounts in the lists. The account is separate from the node identity and the connection is encrypted; an eavesdropper sees nothing.
- The lists grow without end; trimming is open.
- "Online" is a switch in the app in the prototype, not a real internet transport.

## 5. Prices and relaying

- **Price:** Every node sets its price per relayed byte freely, including 0 (`set_price`), and announces it signed. The sender sees the route price beforehand (`route_price`). If it is above the budget, the sender declines.
 - Python node on the devices (byte-mesh): the price is the relay's wage in whole percent of the relayed bytes (0 = free, 100 = 1:1, up to 500), announced as a rate in hundredths of a BYTE per byte = the same number (0, 50, 100, 250 …), invoices in whole BYTE (`docs/PRICING.md` there). The Rust core still takes a whole price per byte (💡 planned).
- **Commitment in the onion:** Each layer contains `committed` (what the predecessor pays per byte), `price_onward` (what this hop pays the next one) and `bytes` (the billed size, the same for all hops).
 - A relay forwards only if its margin is at least its own price.
 - It never demands more than the commitment. The price therefore applies only forward.
 - Because `bytes` is the same for all hops, a free relay earns nothing from the onion shrinking either.
- **Settlement:** Everyone counts on their own (`to_receive`, `to_pay`). From `invoice_from` on, the relay sends an `Invoice`. The debtor pays only what their own count covers, with an ordinary receipt. Only after paying does it reduce its debt. The same invoice again is then too high and is rejected. Unpaid invoices are reissued by the relay (`renew_invoices`).
- **No credit:** A sender sends only what its vault balance including open debts covers. A relay advances at most `max_unpaid` for a predecessor. That is its service risk for a small stretch, not a negative balance in the ledger and not an amount limit for payments.
- **Free:** Control messages (offer, list of redeemed receipts, invoice, receipt) cost nothing. Only payload in `Data` has a price. A payment to another device travels as an onion in `Data` too (hidden route); since 12.12. it counts as one byte for every relay (byte-mesh `pricing.PAY_UNITS`, `docs/PRICING.md` «Payments»): about 1 BYTE per relay, free when directly connected, so a gift never costs more than a tiny fraction of the amount (before: 1302 BYTE over one relay for a gift of 1000).

## 6. Privacy

- **Neighbor connection:** One-time X25519, the SIGMA pattern as in Noise XX, and HKDF-SHA256 yield a separate ChaCha20-Poly1305 key for each direction. Every frame carries a counter; a frame with an old counter is rejected. Identities travel only encrypted. An eavesdropper sees randomness and sizes; the test `eavesdropper_sees_neither_content_nor_accounts` checks this.
- **End to end:** Each onion layer is sealed with one-time X25519 for its hop only.
 - A relay sees its predecessor, the next hop, its commitment and the size.
 - It does not see sender, destination or content.
 - Accounts never appear in plain text on the wire.
- **What stays open:**
 - The size reveals the position in the route. Padding to fixed sizes is a later layer.
 - A recipient sees the payer account of the receipt; neighbors see accounts and amounts in the lists of redeemed receipts. Anyone who does not want that uses a different account for each purpose.
 - Colluding relays can correlate traffic by timing and size.

## 7. Transport interface and later routes

```rust
trait Transport {
 fn info(&self) -> RouteInfo; // kind, mtu, bits_per_s, reliable, ordered, proof
 fn own_address(&self) -> Address;
 fn send(&mut self, to: &Address, frame: Vec<u8>) -> Result<, Error>;
 fn receive(&mut self) -> Option<(Address, Vec<u8>)>;
}
```

In the Rust core only `MemoryTransport` is built so far, for tests and the simulation (the real transports live in the Python node and in `byte-routes`). It records every frame and can cut connections.

For later routes to attach without a protocol change, the following is needed:

| Route | Level | What the transport implementation has to provide | What is added in the core (its own layer, no new protocol) |
|---|---|---|---|
| Stage 1: internet (TCP/QUIC) | ✅ working (Python node) | Addresses like `quic:198.51.100.4:443`, length prefix on frames, neighbors via bootstrap list/mDNS | nothing |
| Stage 2: telephony (call tone, about 300 to 1,300 bit/s) | 🔧 in development | Software modem, address `tel:…`, small `mtu`, `reliable = false` | Fragmentation layer (split frames > mtu); counter window instead of strictly increasing in the link (order not guaranteed); compact binary encoding instead of JSON (CBOR/fixed), because a receipt is about 1 kB of JSON today |
| Stage 3: LoRa, ESP-NOW, HaLow, Bluetooth, radio | 🔧 in development | like stage 2, each with its own address | plus: store-and-forward when no neighbor is reachable |
| Bus, USB stick, person | ✅ working (test) | `send` writes to a file, `receive` reads it at the next contact | nothing: receipts can be verified offline anyway |

Further points for later:
- **Several routes:** A node can hold several transports; a dispatcher chooses by `RouteInfo`.
- **Proof level:** `RouteInfo.proof` is in place (B43).

## 8. Voluntary statistics for a later explorer

🔧 **in development:** only the hook exists; nothing is sent yet.

`stats.rs`:
- Off by default (`Consent::active = false`).
- When switched on, `Node::statistics` returns a `Report` with these fields:
 - number of neighbors, relayed and received bytes, number of transfers, BYTE moved, all only as power-of-two buckets;
 - location only if explicitly set, and only as a grid cell of 1 degree, about 100 km.
- No key, no address, no neighbor.
- **Later** the node sends the report as an ordinary `Data` onion to a collection point of its own choosing. This way even the collection point does not learn who it came from.
- The explorer counts reports per grid cell and day (growth, data and BYTE flow, map).
- Further options without a protocol change: add noise (differential privacy) and hide cells with fewer than k nodes.

## 8a. Internal security review (2026-12-10)

✅ **working:** the attack tests pass. 💡 **planned:** an independent audit by a third party.

A review agent attacked the code. It backed every finding with a test and re-checked the fixes afterwards. The attacks are in `tests/attacks.rs`; each one checks that the attack now fails. With the decision of, F1, F2 and N1 to N3 and their tests were dropped, because double-spend proof and warning mode no longer exist; flooding and counterfeit money without a chip are now checked by `tests/reconcile.rs`.

Second review round after the decision of (gossip and online check): 4 findings (P1 to P3, plus minor K2), all proven with a test in `tests/verifier.rs` and fixed. The reviewer did not find counterfeit money without a chip.

State after the second round: 56 tests green. Third round: section 8b.

| Finding | Fix |
|---|---|
| F1, F2 (proofs) | dropped |
| F3 two networks | Receipts are valid only in their own network; honest payments of the same chip in two networks do not interfere |
| F4 collector accepts a handed-over receipt again | Permanent memory of the IDs |
| F5 foreign gift settles one's own invoice | Invoice with random number `reference`, which is co-signed in the receipt |
| F6 fake senders drain a relay | Advance only with own coverage; limits per predecessor and in total |
| F7 contradictory onion layers | The predecessor states price and bytes; they must match the layer |
| F8 forged Hello1 replaces an open connection | Separate slot for handshakes |
| N1 to N3 | dropped ; counterfeit money without a chip is never covered, flooding is limited by `waiting` ≤ 1000, lists ≤ 4096 and the coverage filter (`tests/reconcile.rs`) |
| N4 fake senders exhaust the total limit and lock out honest customers | The total limit applies only to neighbors who have never paid |
| P1 (medium) A courier, collector or payer reports someone else's receipt as "redeemed" in advance, and the recipient then rejects it (money destroyed; also genesis allocation) | If exactly this receipt to my account is already in the list, that does not block it; the vault still accepts it only once |
| P2 (medium) 1000 throwaway receipts fill `waiting`, honest receipts without a chip can no longer wait | When online, check immediately without a waiting slot; when the slots are full, a covered receipt displaces an uncovered one |
| P3 (critical) A reverse-sorted chain of throwaway keys makes the list reconciliation quadratically expensive (chain 150: factor 35) | Coverage via a running balance per account in O(1), verify each signature exactly once; measured factor afterwards 1.0 |

These findings are still open and minor:
- If `waiting` is full offline, an honest receipt without a chip whose coverage the recipient does not know yet cannot wait; waiting receipts never expire.
- A recipient with a copyable software vault who restores an old backup can redeem an already listed chip receipt again (consequence of P1); a real chip refuses the restore.
- A debt at the next hop for which no invoice ever arrives permanently ties up one's own coverage. There is no expiry.
- The memo lists `delivered` and `paid` grow without bound, as does the list of redeemed receipts (section 4a).
- `offer_no` is not stored and starts again at 0 after a restart.
- The rule for simultaneous connection setup can be forced with a forged address (disruption only).
- A very new customer can still be locked out by an attack with fake senders until invoices are written off (`write_off_invoice`).

**Consequence of "no credit" for relaying:** A relay forwards into a paid next hop only if it can cover its cost from its own proven balance. New nodes without a balance therefore at first relay only free stretches. Or the start account or others gift them something. Collectors (without a chip) can only be the last paid hop.

## 8b. Stress test (2026-12-10)

✅ **working:** all stress and fuzz tests pass (`cargo test --release`, 2026-12-10).

Third round: cheat by all means, every gap with a proof test (red beforehand), a fix, then the test green. Tests: `tests/stress_test.rs` (attacks, defended cases, residual risks, load), `tests/fuzz.rs` (proptest: reader with random bytes, mutated messages, raw frames, random sequences with a supply invariant for account and coin vault; `BYTE_FUZZ_TIMES=20` for a long run), `module/account/tests/stress_test_account.rs`.

| Finding | Fix |
|---|---|
| S1 (medium) Ed25519 with `verify`: under a small-order key a fixed signature is valid for every message; anyone can spend money sent to such an account | `verify_strict` |
| S2 (low) A receipt to oneself is credited on a device without a chip | `from = to` is invalid |
| S3 (high) Resending a once-signed throwaway list over and over: 4096 checks each time; broken lists cost just as much | known numbers first, memory of verified signatures (64k), abort at the first invalid entry; measured 4x 4096: fresh 0.66 s, repeat 0.16 s, broken 0.15 s |
| S4 (high) Sybil: 5000 fake offers fill `known` without limit and get passed on | `MAX_KNOWN` 4096; neighbors and known entries always count |
| S5 (medium) Anonymity: `bytes` = size at the first hop, so the first relay can tell the sender for certain | billed bytes random up to 3 layers (121 bytes each) above the size |
| S6 (high) Coin reconciliation: fake spends with own keys land in `learned` without limit and are passed on to everyone | provably false ones (known coin, foreign key) never, unknown provenance at most `MAX_LEARNED` 1024 |
| S7 (low) Coin acceptance aborts midway with two coins on the same key, half credited | Check before any change |
| S8 (medium) Abort: a receipt sent over a route or to a refusing neighbor is debited and gone (evidence: 400 BYTE missing) | `in_flight` keeps it until it shows up in a list of redeemed receipts |
| k5 (low) Account: verification query passed with a single word | three different positions |
| k6 (medium) Account: foreign spends without provenance stored without limit | `MAX_WITHOUT_PROVENANCE` 1024, provably false ones never |

Residual risks (fundamental, recorded with a test):
- **R1 (critical, account vault only):** With a leaked attestation root (keybox), a software key signs arbitrarily large receipts as a "chip" without any balance; everyone accepts them offline (test: 5 million from nothing). The coin vault prevents creation (provenance back to the genesis, R2); there only the double spend of one's own coins remains until reconciliation proves it. The node still uses the account vault: switch to the coin vault.
- **R3 (high):** Without a chip someone pays two recipients before their lists meet (race, islands, eclipse); both accept. Size: the payer's real balance per simultaneous victim. The lists spread only one hop per offer round (chain 300: after 3 rounds everyone knows 4 to 11 entries).
- **R4 (low):** A relay collects without forwarding (no proof of delivery). Size: price x bytes per packet until the route is changed.
- Broken or copied chip: two acceptances offline (known, section 4a). Account restored twice: both copies pay until the lists meet.
- Lists of redeemed receipts grow with every real payment; even ping-pong payments between one's own accounts cost only signatures (trimming open). The wire is currently JSON with bytes as number lists (load test 300 nodes: 38.5 MB).

## 9. What is deliberately missing (later layers)

Each item is 💡 **planned** unless noted: telephony and radio are 🔧 in development (see section 7).

- real transports (internet, telephony, radio) and the fragmentation layer;
- real online state (today the app calls `set_online`), trimming of the lists of redeemed receipts, compact binary form of the receipt;
- automatic route discovery across the whole network (today the sender names the route);
- hardware vaults (Android StrongBox/single-use keys, secure element) and the attestation roots of real manufacturers;
- padding of onion sizes, replies over return paths;
- persistent storage of the node (the vault state is exportable: `SoftwareVault::backup`);
- free control-channel quota (2% of bandwidth, B16) and abuse limits per interface;
- price suggestion by the core (B44/B45), names (BNS), apps.

## 10. Device test: relaying, exit, BYTE pages (2026-12-10)

✅ **working** in the Python node on real devices; 🔧 in development in the Rust core (return-path format and invoice after each response are missing there).

The optional relaying module (section 5) runs as a Python re-implementation on real devices: repo `byte-network` (private), interface for apps in `docs/INTERFACE.md` there.

- **Exit to the internet:** A node offers `exit` at its wage in percent (default 100 % = 1:1, never free, at least 1 %). The request travels as an onion, the response comes back end-to-end encrypted over the return path; every hop counts the same bytes and then invoices its predecessor, paid with an ordinary receipt.
- **BYTE pages:** A node offers services under names; the app shows them as a selection list, and addressing is by key, never by IP.
- **Browser:** Size and cost beforehand (probe request), format by measured connection (reading mode under 3 Mbit/s, otherwise the full page).
- **Route choice:** Profiles Cheap (default), Fast, Offline; a checkbox per transport route; 7% fairness share for rarely used relays.
- **Chat:** Message as an onion; if the next hop is gone, the relay keeps it and delivers it as soon as it is connected again.
- **Measurements on 12/10:** phone C → the laptop (Bluetooth PAN, 0.5 to 1.5 Mbit/s, 25 to 50 ms) → PC (Wi-Fi, 7 to 50 Mbit/s): Wikipedia article in reading mode 38 kB in 237 ms; gift over two hops 31 ms (signature 0.75 ms); verifying a receipt 0.3 to 4.3 ms.
- **Open compared with the core:** The return-path format and the invoice after each response are still missing in the Rust core (section 9: "replies over return paths").

## Network separation (2026-12-10)

The network ID (`Genesis::network_id`, hash of name, roots and the genesis one-time key) is included
in every receipt signature, in the offer and, since protocol version 2, in the handshake hash of the
neighbor connection (`link::PROTOCOL_VERSION`, now 3: version 3 = receipt format v2 with the signed chip
credential; a version-2 node is refused at Hello1 with "old version", test `link::tests::version_2_node_is_refused_after_receipt_v2`). A copied network with its own genesis has a different
ID: its receipts are cryptographically invalid, and its handshake fails with
`Error::Network` ("different network or old version"). What cannot be prevented is someone taking over
the genesis itself together with the allocation: that is the same network, and real chips remain the boundary.
Tests: `tests/network_separation.rs`, `src/link.rs`.
Unfinished handshakes are capped at `node::MAX_HANDSHAKES` = 1024 (oldest dropped first), so a flood of
unauthenticated Hello1 cannot grow memory without bound (security review F6/a6, memory part; test
`tests/attacks.rs::f6_hello_flood_keeps_handshake_table_bounded`). Each Hello1 still costs the responder one
X25519 and one Ed25519 signature; a rate limit or stateless cookie is still 💡 planned.

## 11. Capacity with confirmers (2026-12-15, replaces the 2026-12-10 projection)

Since the confirmers with a stake (0.39) an online payment is secure only with a certificate, and **every confirmer votes on every certificate of the whole network**; every receipt and certificate is gossiped to every node, and every node writes its whole ledger file after each new receipt it hears. With the standard 3 paid relays one payment needs **4 certificates** (the payment plus one certified 1-BYTE invoice per relay). These costs are paid per payment of the whole network on every node, so **capacity no longer grows with the number of devices**; the weakest node sets the figure.

- **Measured per device (Python node 0.46, one thread):** confirmer vote 456 /s (phone A), 1,940 /s (the laptop), 820 to 5,200 /s (PC, shared); certificate with 3 votes checked 275 / 980 / 960 to 2,460 /s; saving 10,000 receipts with certificates 1.3 s / 0.5 s / 0.16 s.
- **Measured in the lab (PC, one process per node):** 145 / 103 / 41 certificates/s with 1 / 3 / 7 confirmers; full payments over one relay 5 to 11 /s in short runs; 16 parallel payers for 180 s: 4.9 /s and more than half of the attempts failed (links lost).
- **Calculated, whole network:** save bound 1 to 3 payments/s sustained (under 1 with a phone A-class phone in the network); after fixing the save step 100 to 1,300 /s (confirmer CPU, bandwidth).
- **Millions per second** need payment channels (confirmers only when a channel is opened or settled; ceiling again N/2 pairs x 30 = 15 million TPS at 1 million devices), bundled relay invoices and confirmers split by account (sharding). Not built; proposals A to E with rough figures in [`docs/capacity/CAPACITY.md`](capacity/CAPACITY.md).

Status: ✅ working: signing, checking, certificates, Wi-Fi/LAN and ESP32 serial measured; ✅ also classic Bluetooth (RFCOMM) in the node between computers, measured 2026-12-31: link 65 s after the switch, 238-327 kbit/s, 1 BYTE payment in 286 ms; 🔧 in development: sound in the ultrasound band, Bluetooth between two phones; 💡 planned: append-only ledger store, bundled invoices, sharding, channels.
