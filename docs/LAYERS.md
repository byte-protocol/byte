# BYTE layers: four core layers, services above (2026-12-14)

Owner's decision 14.12.2026 («Zusammenziehen, ja»): the core is pulled together to **four layers**: keys, link,
relay with price, ledger. Everything else (ByteSearch, hosting, programs, live channels, chat, profile, names, gateway …)
is a **service above the core**, replaceable, and uses the core; the core never uses a service. This page is the one
layer picture of BYTE; the older pictures (ARCHITECTURE.md «Overview» with six layers, the seven-layer image of report
457b, the eight Rust modules in ARCHITECTURE.md §2) are mapped onto it below.

Picture: [`layers.png`](layers.png) ([`layers.svg`](layers.svg), drawn from this page's table). The four layers inside the whole picture of BYTE
(how BYTE flows and the core on one page): [`byte-overview.svg`](byte-overview.svg), [`OVERVIEW.md`](OVERVIEW.md).

```
 ┌─────────────────────────────────────────────────────────────────────────────────┐
 │ Apps BYTE app (Chat, Wallet, Earn, Browse, Host) · Explorer · web app │
 ├─────────────────────────────────────────────────────────────────────────────────┤
 │ Services Chat · Files · Hosting · Names (.byte, @name) · ByteSearch │
 │ (replaceable) Live channels · Programs (sandbox) · Calls · Contacts, profile │
 │ Gateway (= relay into the internet) · Updates · Welcome page │
 ╞═════════════════════════════════════════════════════════════════════════════════╡
 │ 4 Ledger (BYTE) fixed genesis amount · the signed numbered receipt IS the money │
 │ coverage (never more than there is) · two classes: secure / │
 │ offline payment · fraud proof + block · confirmers with a stake │
 │ (vote per slot, certificate > 2/3, checkpoints) · │
 │ witnesses as the start rule · chip as optional signer │
 ├─────────────────────────────────────────────────────────────────────────────────┤
 │ 3 Relay + price onion relaying · ONE rule: bytes × factor per forwarder (0…any) │
 │ invoice per link, paid with a receipt · route choice · number │
 │ of relays (privacy) · fair share per link │
 ├─────────────────────────────────────────────────────────────────────────────────┤
 │ 2 Link handshake, replay protection · neighbours · free control channel│
 │ ways = drivers: Wi-Fi · hotspot · Bluetooth · cable · internet │
 │ P2P · sound · phone call · SMS · USB stick · ESP32 │
 ├─────────────────────────────────────────────────────────────────────────────────┤
 │ 1 Keys account key (12 words) = identity = ledger account · device key │
 │ = certificate of the account · keys encrypted at rest · │
 │ anonymous device name · own devices │
 └─────────────────────────────────────────────────────────────────────────────────┘
 ═══ = the core boundary: one spec, one wire format, nothing above it is needed to pay
```

**The one rule everything stands on:** `Y receives data from X → Y pays X: bytes × factor(X)`, factor 0 to any, and
`send bytes`. Relay, host, gateway, crawler, viewer: all the same rule, no special case (byte-mesh `mesh/pricing.py`).

## The four core layers

| # | Layer | What it is | Python node (`byte-mesh/mesh/`) | Rust core (`byte/src/`) |
|---|---|---|---|---|
| 1 | **Keys** | Identity = account. Account key from 12 words is the ledger account; the device key is the account's certificate; keys encrypted at rest; anonymous device name; own devices by signed pairing | `crypto`, `keystore`, `address` (+ `words/`), `anonname`, `owndevices` | `crypto.rs`, `module/account` |
| 2 | **Link** | Encrypted neighbour connection (SIGMA handshake, ChaCha20-Poly1305, replay protection), finding neighbours, the free control channel (offers, lists, invoices); the ways are drivers under it | `link`, `codebook`, `codebook_data`, `nearby`, `hotspot`, `ble_auto`, `ble_chat`, `bt_bridge`, `bt_rfcomm`, `esp32_bridge`, `p2p`, `meet`, `sneakernet`, `sms`, `phone/` | `transport.rs`, `link.rs` |
| 3 | **Relay + price** | The paid data channel: onion relaying, the one price rule, invoice per link paid with a receipt, route choice, number of relays (privacy, Sybil guard by network attachment), fair share per link, hub relay | `pricing`, `route_selection`, `privacy`, `fairshare`, `relayways`, `hub` | `relay.rs`, prices and invoices in `node.rs` |
| 4 | **Ledger (BYTE)** | The currency: fixed genesis amount; the signed, numbered receipt is the money; coverage; two classes secure / offline payment; fraud proofs and blocking; **confirmers with a stake** (owner 14.12.: an online payment is secure only with a certificate of confirmers holding more than 2/3 of the stake, one vote per slot, stake slashed on a double vote, checkpoints delete old receipts; byte-mesh `docs/NOTARY.md`); witnesses = the start rule while nobody has staked; the chip (TPM purse) as an optional signer; fair genesis and round reward (20 % to the stakers by stake, 80 % to the relays: a free place lot per verified chip that takes part plus drawn wage traffic, tasks fe48, a2db) | `balance`, `fraud`, `witness`, `notary`, `tpmchip`, `tpmproof` (+ `roots/`), `testnet`, `fairnet`, `reward`, `lottery` | `balance.rs`, `vault.rs`, `coins.rs` (no confirmers in Rust yet) |

Order: a layer uses only layers below it. Relay (3) does not import the ledger (4); the node (`node.py`) connects the
two: a relay's invoice is paid with a receipt. Checked by test (below): no core layer imports a core layer above it.

## Services above the core| Service | Python node | Why it is not core|
|---|---|---|
| ByteSearch (crawler, index, rank, popularity, lookups over BLE) | `search`, `search_pay`, `search_select`, `finder`, `rank_guard`, `crawler`, `popular`, `ble_lookup` | the «Google» of the network: a client that reads pages and pays for them; Google is not part of TCP/IP either |
| Hosting and files | `shares`, `filegrant`, `transfer` | content on top of relay + ledger; `transfer` = the common piece layer (checksum per piece, resume, several sources) that updates and files use (byte-mesh docs/TRANSFER.md) |
| Programs (wasmtime sandbox) | `programs/` | content |
| Live channels | `livestream` | content, paid per byte by the one rule |
| Chat, calls, contacts, profile | `contacts`, `call/` (chat lives in `node.py` today) | people features; the ledger does not need them |
| Names (.byte, @name), explorer | `names`, `explorer` | like DNS: a service, fees are a price for a name |
| Gateway (= relay into the internet), whole device, web gateway | `internet_exit`, `whole_device`, `webgate` | a relay whose next hop is the internet; same price rule |
| Updates, build id, hotspot welcome page | `update`, `buildinfo`, `welcome` | distribution, not protocol |
| Assembly | `node`, `appauth`, `apps`, `layers` | the node puts everything together; the app interface; since 0.92 the core API v1 for foreign apps (a token and bounded rights per app, byte-mesh `docs/CORE-API.md`): the HTTP calls are split the same way as the modules, core calls frozen, service calls free to change. 0.93: `layers.core_modules()` = the four layers + assembly + `update`, `versions`, `transfer`, `buildinfo` (the core spreads itself without an app) is the package cut of byte-core; `node --core-only` runs it without the service API (byte-app `docs/CORE-WALLET.md`) |

Rust core: `stats.rs` (voluntary statistics) is a service; `node.rs` and `sim.rs` assemble.

## Where the old pictures went wrong (report 4bd6, 14.12.)

- **Circle instead of stack.** Old layer 2 «relay» earned through old layer 5 «ledger»; names (4) paid fees through the
 ledger (5); the crawler (4) bought pages from hosting (6). Now relay and ledger are two independent core layers joined
 only in the node, and names, crawler and hosting are services.
- **ByteSearch was in the core (old layer 4).** It is a client of the network, now a service.
- **Identity sat too high.** The encrypted link and the onion already need the keys: keys are layer 1.
- **The coin was hidden** as «settlement of bytes». The signed, numbered receipt with a fixed genesis amount IS the
 money; it is layer 4 by name. There is no separate coin object (`src/coins.rs` is a simulation the node does not use).
- **Three layer models in the docs** (six, seven, eight parts). This page is the one model; ARCHITECTURE.md points here.

## Code structure: what was done, what was not

Done (byte-mesh branch `schichten-0ffc`): `mesh/layers.py` names the layer of every module and package of `mesh/`, and
`tests/test_layers.py` checks against the real imports (AST, nothing executed):

- every module has a layer (a new file without a place fails),
- no core module imports a service, except three **known debts** listed in `layers.KNOWN_DEBTS` with the reason
 (`nearby → ble_lookup` BLE lookups for phones without a node; `hotspot → welcome` captive portal page;
 `testnet → names` test genesis seeds names). Fixed 15.12. (task 096e): `link → update` (the version exceptions live in
 the handshake, `update.py` re-exports them) and `phone → node` (the measurement script moved to byte-mesh `tools/`). A new such import fails; a fixed one fails too until it is removed from the list,
- no core layer imports a core layer above it.

Not done, on purpose: **no files were moved** into sub-packages (`mesh/core/...`). Two other agents work on live
branches of byte-mesh today (genesis-9914, 8181); a move would make every one of their merges conflict. The move is a
separate later step once those branches are in; `layers.py` is then the list to follow.

## Security tasks (byte-mesh `tests/test_security_gaps.py`; F17 and F18 fixed, F19 open)

| ID | Gap | Today (test) | Wanted |
|---|---|---|---|
| F17 | **LIST_MAX wall: FIXED 14.12. (tasks ec13/8d98).** The list goes out in pages of 4096 (`Ledger.pages`, `node._new_link`); one message above 4096 is still refused (flood guard) | `G1ListMaxWall.test_fixed_a_long_honest_list_reconciles_in_pages` (4097 in two pages, all taken) | done |
| F18 | **Witnesses on one hotspot: FIXED 15.12. (task 096e).** Witnesses count per network attachment (`node._net_tag`, the relays' rule), own devices each on its own; three devices on one hotspot are one witness | `G2WitnessesOnOneHotspot.test_fixed_witnesses_behind_one_attachment_count_once` | done |
| F19 | **Leaked chip key.** The TPM purse prevents offline double spending only while the AK key stays in the TPM; with the AK key in software one number is proven twice, two offline recipients both accept. Coverage still bounds it to the payer's real balance (no money from nothing, unlike the Rust account vault: `tests/stress_test.rs` R1) | `G3LeakedChipKey.test_residual_risk_…` (both accept 800 of 1000; 5000 refused; the two versions are a fraud proof once lists meet) | design: per-chip revocation, a second chip, or online-only above a sum; owner decides |

Details and status: `SECURITY_REVIEW.md` §2 (F17-F19), `AUDIT-SCOPE.md` §4 (limits 8-10).

## Decided 14.12.: confirmers with a stake, in layer 4

«Online payments must be confirmed before acceptance» (owner, «Okay, setz das um.») is decided and built:
confirmers with a stake are part of **layer 4 (ledger)**, next to coverage, fraud proofs and witnesses: they do not
touch keys, links or relaying. A vote request and a vote are free control messages of layer 2 (like list heads and fraud
proofs), the certificate travels inside the payment of layer 3 and is checked by the ledger. No blocks, no global order:
the receipt's slot (payer, number) stays the unit, as in every layer picture above. Among contacts and own devices an
offline payment stays the trust class of 14.12.. `mesh/layers.py` maps `notary` to the ledger layer and
`tests/test_layers.py` keeps it there (no core module imports a service). Details: byte-mesh `docs/NOTARY.md`.

«BYTE money as cash among contacts, no Bitcoin promise between strangers» (the second half of the question in report
4bd6) is thereby answered for strangers (certificate) and contacts (offline/trust class).
