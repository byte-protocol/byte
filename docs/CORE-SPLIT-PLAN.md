# BYTE like Bitcoin Core + Wallets: plan for splitting core / app

Draft 16.12.2026 (task 9384, plan only, nothing built). The owner's idea 17:28: do not publish BYTE as one big app,
but as (1) a lean core with a "Core Wallet" and (2) our app on top as a suggestion.
Anyone should be able to build their own apps that use the same core. Basis: `LAYERS.md` (core = four layers,
14.12.), `OWNER-DECISIONS.md`, byte-mesh `mesh/layers.py`.

## 0a. Decision 22.12.2026 15:21 (task 5874): ONE app, variant A

The owner, after the first real day with two APKs: "Variant A. ONE standard BYTE app with everything built in: wallet, chat,
browser etc. Core API and pairing stay internal and open, so that third-party apps can dock on later; an app store comes
only later. No more two APKs that have to be paired." Finding beforehand: after the core update, Phone A only had
Home/Wallet/Settings left (the second APK was missing), and on Phone C the pairing was withdrawn by accident under Apps with "Tap again to withdraw"
and there was no visible way back. Implementation 0.98: `build.sh BYTE_FLAVOR=full` (default) =
one APK `org.bytenet.app`, label "BYTE", node inside, whole interface; `tools/byte_gesamtbau.py` builds only this one;
core API v1 (C1), Settings › Apps (C3) and `--core-only` (C5) stay as an open interface for third parties; the flavors
`core`/`app` stay as build options for other publishers. Withdrawing an app now asks in plain language and names the way
back. Assessment of the two variants (report 5874): A = one app, core API open (recommendation of the assistant, the owner's decision);
B = core + separate apps/store (more steps for first-time users, two Play Protect dialogs, own update channel needed, no
gain as long as there is only our app). C4 below is therefore **history**, not current state.

## 0. State 22.12.2026 (task a046): what became of the plan

| Stage | State | Evidence |
|---|---|---|
| **C1 API cut** | ✅ **built in 0.92** (branch byte-mesh `core-api-a046`): core API v1 = byte-mesh `docs/CORE-API.md`, service API = rest of `INTERFACE.md`; `mesh/apps.py`: token **per app** with limited rights (read, pay per_call/per_day, send, kinds, settings, services), pairing without owner token (`POST /api/apps/pair`, owner confirms), `GET /api/events` (running `seq`, long poll), `GET /api/receipts`, `POST /api/send` (message of its own kind to the app on another device, paid by the one price rule), `GET /api/kinds`; owner: `GET /api/apps`, approve/decline/revoke/rights. Deviation from the plan: `POST /api/kinds` at runtime does not exist, the kinds are part of the rights (the owner confirms them); no reply from the receiving app in the same call (apps answer with a message of their own) | `tests/test_core_api.py` 12/12, `tests/test_layers.py` 5/5; UI unchanged (own token, all rights), "Apps" card still missing (C3) |
| **C2 chip rule** | ✗ **not needed, superseded** by the owner's decision 16.12. 17:55 (task e6fa, built in 0.74): a phone's seat is the attestation intermediate certificate of its **chip**, no matter which app made the key; "nobody decides which app counts" (17:26: no app signing key as master key). This removes the question "which core builds count", and the rule `core-signer:<digest>` from §6 way (b) will not be built. The only consequence for the split: on phones with Remote Key Provisioning only the package name `org.bytenet.app` counts (`attest.APP_PACKAGE`, no key, every rebuild keeps it): the **core APK** of the split must carry this name, the reference app gets a different one | byte-mesh `mesh/attest.py` lines 19–37 and 265–274; `OWNER-DECISIONS.md` 16.12. 17:26/17:55 |
| **C3 Core Wallet** | ✅ **built in 0.93** (22.12.2026, the owner's yes 08:11, task 45cd): same interface in two flavors (byte-app `ui/flavor.js`): Core Wallet = Home (circle, relay, internet over BYTE), Wallet (balance, send, receive, history, staking, explorer), Settings (ways, devices, **Apps**, privacy, appearance, updates, advanced, backup); no chat/browse/names/hosting. New card **Settings › Apps** (`ui/apps.js`): request with name and rights in words, ✓/✗, allowed apps with rights and daily spending, withdrawal. Desktop: `BYTE_CORE=1` | `tools/core_wallet_test.js` 5/5; byte-app `docs/CORE-WALLET.md` |
| **C4 Android split (two APKs)** | ✅ **built in 0.93**: `build.sh BYTE_FLAVOR=core` → **BYTE Core** `org.bytenet.app` (node, ways, VPN, chip signer, Core Wallet; name stays, see C2), `BYTE_FLAVOR=app` → **BYTE App** `org.bytenet.byteapp` (full interface, without node, a few MB); `Flavor.java` decides by package name, `CoreLink.java` fetches its own token on first start via `POST /api/apps/pair` (rights: read, pay without limit, send, settings, services, kind `byteapp`), the owner allows it in BYTE Core › Settings › Apps; until then a card on Home with a button "Open BYTE Core". Both APKs in `tools/byte_gesamtbau.py`. Deviation from plan §9: the app does not offer to install the core, it only says that the core is missing; the app's own update channel is open (a new platform name in the manifest would break nodes ≤ 0.92) | ✅ real 22.12.2026 on Phone C (0.95: app asks, owner side allows under Apps, app fetches token, reads the core node; core survives behind the app thanks to `NodeService` 0.94) and Phone E (Core Wallet, toast "App "BYTE" asks to be allowed"); byte-app `docs/CORE-WALLET.md` |
| **C5 packages/repos** | ✅ **built as a cut list in 0.93**, files deliberately not moved: byte-mesh `layers.core_modules()` / `service_modules()` / `is_core_file()` (core = four layers + assembly + `update`, `versions`, `transfer`, `buildinfo`), `python -m mesh.node --core-only` or config `core_only` = byte-core without service API (404 for everyone, including the owner). No repo of its own, no topic gossip (names/search keep running in the node) | `tests/test_layers.py` 6/6, `tests/test_core_api.py` CoreOnly |

The owner's yes of 22.12.2026 08:11 ("Keep building the BYTE plan for splitting into Core Wallet and apps on top, C3 to
C5") is implemented: all five stages stand, C2 as superseded. What remains open is stated honestly in byte-app
`docs/CORE-WALLET.md` "Open": update channel of the BYTE App, core installation from within the app, moving files into subpackages.

## 1. Result in three sentences

On the desktop the split is already almost reality: the node (byte-mesh) runs as its own process on
`127.0.0.1:8480`, the desktop shell only forwards `/mesh/*` there, and two foreign programs already use this
interface (byte-mesh `apps/pc_app.pyw`, the assistant's `tools/bytesearch_knoten.py`). On Android, by contrast, the
node sits inside the app APK (`NodeRunner.java`, `node_runtime.py`), and the way drivers (hotspot, Bluetooth, VPN) are
Java parts of the app. For the chip proof only the core has to be checked; which core builds count can be decided by the confirmers
with more than 2/3 stake, which is the same way as for the money rules (15.12. 18:23), and no master key.

## 2. Three products

| Product | Bitcoin comparison | What is inside | For whom |
|---|---|---|---|
| **byte-core** (node) | `bitcoind` | the four core layers, the way drivers, the chip proof, the core API, self-update over BYTE | runs on every device, without interface |
| **BYTE Core Wallet** | `bitcoin-qt` | byte-core plus a small interface: connect, balance, send, receive, history, staking, relay switch + wage slider, device/chip, updates | whoever only wants money and relay; on Android the mandatory APK |
| **BYTE App** (reference) | a wallet like Electrum, with more | today's app: chat, calls, contacts, browse, hosting, programs, live, ByteSearch, explorer, names | our suggestion; every third-party app stands beside it as an equal |

On Android byte-core + Core Wallet is **one** APK (like Bitcoin Core with interface): one installation suffices for the
minimum. The BYTE App is a second APK and talks to the core. On the desktop the core is a service
(`byte-app --service` already exists), the apps are programs beside it.

## 3. What belongs in the core (today's modules)

Source: `mesh/layers.py` (the list is tested, `tests/test_layers.py`). None of it has to be reinvented.

| Layer | byte-mesh `mesh/` | Android (today in byte-app `platforms/android/src/org/bytenet/app/`) | Desktop |
|---|---|---|---|
| 1 Keys | `crypto`, `keystore`, `address` (+ `words/`), `anonname`, `owndevices` | – | – |
| 2 Link + ways | `link`, `codebook`, `codebook_data`, `nearby`, `hotspot`, `ble_auto`, `ble_chat`, `bt_bridge`, `bt_rfcomm`, `esp32_bridge`, `p2p`, `meet`, `sneakernet`, `sms`, `phone/`, `numberplan` | `HotspotManager`, `BleLink`, `BleFrame`, `BleTransport`, `BtLinkBridge`, `Packets`, `ByteVpnService`, `TunBridge`, `WholeDeviceWatch`, `NearLookup`, `Connection` (approx. 2,300 lines of Java) | `node_run.rs` (start node) |
| 3 Relay + price | `pricing`, `route_selection`, `privacy`, `fairshare`, `relayways`, `hub`, `units` | – | – |
| 4 Ledger | `balance`, `fraud`, `witness`, `notary`, `tpmchip`, `tpmproof` (+ `roots/`), `testnet`, `fairnet`, `reward`, `lottery`, `sortition`, `network`, `rounds`, `places`, `attest` | `PlaceKey` (chip key), `Chip` | TPM helper (`\BYTE\TPM-Helper`) |
| Assembly + API | `node` (slimmed down: core calls, gossip, onion distributor), `appauth`, `layers` | `NodeRunner`, `NodeAuth`, `BuildVersion` | `/mesh/*` forwarding |
| Distribution of the core | `update`, `versions`, `transfer`, `buildinfo` | `UpdateInstaller` | `updater.rs` |

Two things deliberately belong **in the core, although layers.py today calls them "service"**: the update distribution
(`update`, `versions`, `transfer`), because the core has to redistribute itself over BYTE without an app (decision 15.12. 18:23,
everyone publishes, everyone rebuilds), and `buildinfo`. Everything else from the service row stays outside.

Rust core (`byte/src/`, 3,846 lines): stays a reference. The split needs no Rust; a Rust core would be a later
replacement behind the same API.

## 4. What belongs in the reference app

| Area | byte-mesh service modules (Python, run in the node today) | byte-app `ui/` |
|---|---|---|
| Chat, calls, contacts, profile | `contacts`, `call/` | `mychat`, `chatui`, `contacts`, `call`, `phone-call`, `phone-contacts`, `profiles`, `qr` |
| Browse, ByteSearch client, gateway use | `search`, `search_select`, `finder`, `webgate` (use) | `finder`, `paths`, `sound-search` |
| Hosting, files, programs, live | `shares`, `filegrant`, `programs/`, `livestream` | `hosting`, `shares`, `files`, `programs`, `live` |
| Names, identity | `names`, `nameprice`, `identity`, `idnode` | `names`, `nick`, `identity` |
| ByteSearch service, gateway provider, crawler | `search_service`, `crawler`, `rank_guard`, `popular`, `search_pay`, `internet_exit`, `whole_device` (provider side) | `wholedevice`, `connect` (gateway parts) |
| Explorer, welcome | `explorer`, `welcome`, `ble_lookup` | `explorer`, `explorer-tabs`, `world` |
| Android shell | – | `ChatService`, `Badge`, `PhoneBook`, `Diag`, `LocationChrome`, `MainActivity` (WebView) |

**Where do the Python services run after the split?** Proposal: as a second package `byte-services` in the same
Python process as the core, which the core only loads if it is installed (the reference app brings it along). Reason:
hosting, live and programs need the onion channel with a per-byte invoice in real time; across a second process boundary
that costs too much on the weakest phone (phone A, 1.8 GB RAM, node API there 0.8 to 29 s under load). A
third-party app may do the same or compute its services entirely in its own app; the core forces nothing.

The Core Wallet from existing parts: `ui/connect` (shortened), `sendbyte`, `history`, `stake`, `payout`, `place`,
`update`, `owndevices`, `unit`, `core`, `settings-hub` (Me, ways, devices, updates). Without chat, browse, names, explorer.

## 5. The core's interface (for third-party apps)

Today: 129 `/api/...` calls in `node.py`, one token per device (`appauth.py`, HMAC per request, response proof),
docs `byte-mesh/docs/INTERFACE.md`. The split turns this into two lists.

**Core API "byte-core v1"** (frozen, versioned, JSON over HTTP on `127.0.0.1`, identical on every platform, usable from
any language):

| Group | today's calls (stay) | new |
|---|---|---|
| State | `/api/status` (shortened to core fields), `/api/info`, `/api/measurements` | `GET /api/events?since=` (event stream, long poll: payment in, link up/down, round settled) |
| Keys, devices | `/api/address`, `/api/resolve`, `/api/suggestions`, `/api/own/*`, `/api/identity` | – |
| Link, ways | `/api/nearby/*`, `/api/hotspot/*`, `/api/wifi/*`, `/api/bluetooth/*`, `/api/sms/*`, `/api/stick/*`, `/api/phone` | – |
| Relay, price, route | `/api/routes`, `/api/privacy`, `/api/settings` (wage, relay_free, way switches), `/api/exit` (switch only; the gateway service itself is a service) | `POST /api/send` (onion message with its own `kind` to a node, paid by the one price rule), `POST /api/kinds` (app announces which `kind` values it accepts; the core passes incoming onion messages of this kind on to it) |
| Ledger | `/api/pay`, `/api/pay_check`, `/api/wallet/*`, `/api/stake`, `/api/place`, `/api/explorer` (ledger view), `/api/genesis` | `GET /api/receipts` (own receipts raw, for bookkeeping of third-party apps) |
| Distribution | `/api/update/*` | – |
| Admission | – | `POST /api/apps/pair` (app fetches a token of its own; the Core Wallet shows "App X wants: read balance, send up to N BYTE/day, messages of kind Y", user taps yes), `GET /api/apps`, `POST /api/apps/revoke` |

**Rights per app** after the pattern of `mesh/programs/rights.py` (`pay` with `per_day`/`per_call`, `net`, `store`, `cpu`):
every app has its own token and its own limits, the reference app too (no special right). Today all
interfaces share one token; that changes.

**Service API** (everything else: `/api/chat*`, `/api/contacts*`, `/api/browser`, `/api/search*`, `/api/shares*`,
`/api/files`, `/api/programs`, `/api/live*`, `/api/names*`, `/api/call*`, `/api/whole_device`, `/api/map*`,
`/api/demo`) belongs to the package `byte-services` and may change without breaking third-party apps.

**Gossip for services:** names (`name_certs`), search, offers run today as messages in the free control channel that the
core knows. After the split the core needs a **neutral topic gossip** (topic + signed body, core forwards,
checks only size and fair share, does not understand the content), otherwise a core without services cannot carry names
further. This is the one real protocol rebuild in this plan.

## 6. Wage and chip proof after the split

**Gap today (audit K3, task e6fa):** the Android seat is the hash of a chip key (`attest.py`, `A:<hash>`).
On a locked stock phone **any** app in the TEE may create any number of attested keys; the attestation
does say which package with which signature fingerprint made the key (`TAG_APP_ID`, field `app`), but
today this is only displayed, not checked. `unique_id` is empty in real certificates (e6fa finding), the
ID attestation (IMEI) needs system rights: a device identifier without app reference does not exist on Android.

**Answer 1: only the core is checked.** In the split, byte-core alone holds the seat key (`PlaceKey` moves into the
core package). Apps never touch the chip, need no attestation, and their signing key is irrelevant to the network: there can be
any number of apps without one of them having to be "the real one". The attestation then names package and fingerprint
of the **core** package. This shrinks the question from "which app is real" to "which core builds count", and
core builds are few, with source, reproducibly rebuildable (UPDATE-OPEN.md §3).

**Answer 2: who decides which core builds count? Nobody with a key.** Three ways were examined:

| Way | How | Verdict |
|---|---|---|
| (a) fixed fingerprint in the genesis | one signing key, entered once | **no**: master key, contradicts 15.12. 18:23 and "no special positions"; the owner 17:26 |
| (b) **set of counting core signers as a ledger rule** | every publisher of a core puts their version on the network with source (exists: `versions.py`), others rebuild and confirm "same file" (exists: rebuild notes). Its signer fingerprint is proposed as rule `core-signer:<digest>`; it applies as soon as confirmers with **more than 2/3 stake** signal it (exists: `versions.sign_signal`, `active_rules`, decided 15.12. 18:23 for money rules). Several signers possible at the same time, withdrawal the same way. The seat check `attest.check_record` rejects a key whose `app.digests` contains no active signer | **yes**: no holder, no special account, same mechanism as for every money rule; effort small (`KNOWN_RULES` is still empty) |
| (c) every node counts only signers from its own follow list | as with updates: device follows whom it wants | **not viable alone**: the wage settlement has to be identical network-wide (audit K4); once round-closing certificates of the confirmers arrive (E3), their view applies anyway, i.e. (b). The follow list stays for "what do I install" |

This is also the answer to W7 for the PC: the currently **bundled** list `roots/tpm_aks.json` (whoever builds decides
whose TPM counts) becomes the same kind of rule (`tpm-root:<digest>` for manufacturer roots), no longer a file in the build.

**What concerns part 1 of e6fa** (chip key signs the beacon every round): stays useful unchanged, the
seat lives only as long as a core with this key runs. Part 2 (fingerprint in the genesis) is replaced by (b).
This plan does not touch the files of e6fa.

**Honestly, what remains open:**
- At the start the owner holds almost all the stake (audit W8, SECURITY_REVIEW N5: 99.8 %). Then the owner de facto decides alone
  which core signers count, like Satoshi in the first blocks. The **mechanism** is decentralized, not the first day.
  This belongs in the disclosure at the start (E7 in GENESIS-DISTRIBUTION.md).
- An admitted publisher who turns bad (other code under the same signature) can mint fake seats until the
  confirmers withdraw them; rebuild notes show the difference, they do not prevent it.
- Android multi-user profiles: two installations of the core on one phone = two seats (named in the code).
- No blocklist check of the Google roots (BYTE asks no service). Stays that way, deliberately.
- Phones with an open bootloader (phone A) and Linux phones (phone B) stay without relay wage (decision 13:52).
- The rule needs round-closing certificates (audit E2/E3) so that all nodes apply the same signer set at the same
  round; without them the timing rule applies with the same risk as today.

## 7. Effort, rough (agent work, without the owner's manual steps on the devices)

| Stage | Content | Effort | Needed before 3.1.? |
|---|---|---|---|
| **C1 API cut** | split `INTERFACE.md` into core API v1 and service API, `CORE-API.md`; token per app + rights (`/api/apps/*`), `/api/send`, `/api/kinds`, `/api/events`; tests | 2–3 days | recommended (the promise to third-party apps then stands from the beginning) |
| **C2 chip rule** | `PlaceKey` into the core package; `attest.check_record` checks `app.digests` against active rule `core-signer:*`; rule in `versions.KNOWN_RULES`; sim "third-party app on locked phone = 0 seats"; TPM roots same kind of rule | 2 days, coordinate with e6fa | **yes**: seats count from round 1 |
| **C3 Core Wallet** | small interface from existing `ui/` modules, first start = wage slider as today | 2–3 days | no |
| **C4 Android split** | APK byte-core (node, way drivers, VPN, PlaceKey, Core Wallet WebView) + APK BYTE App (WebView, ChatService, Badge, phone book); pairing via `/api/apps/pair`; test on PC, laptop, phone A–E | 1–2 weeks | no |
| **C5 packages/repos** | byte-mesh into `mesh/core/` + `mesh/services/` per the list in `layers.py`, topic gossip, desktop core as service package; possibly own repo `byte-core` | 1 week, only once the open branches are in (otherwise merge conflicts, LAYERS.md "not done, on purpose") | no |

Together roughly three to four weeks. C1 and C2 together about one week.

## 8. Effect on the start on 3.1.2027

- The genesis entry does not depend on the split. Today's app contains the core and stays the reference until C4 is there.
- **C2 must come before**, otherwise the seat proof counts from round 1 under a rule that we would have to change afterwards
  (seats are `A:<key>` entries; re-attesting after C4 is possible, but old rounds stay settled).
- C1 beforehand is wise, not a must: an API that breaks after the start loses the first third-party developers.
- C3 to C5 after the start, without pressure. Whoever forces C4 before the 3.1. postpones the 3.1.

## 9. Risks

- **Two APKs on Android** are one more step for laypeople. Mitigated: byte-core + Core Wallet = one APK, which suffices;
  the BYTE App offers on first start to install the core (installer dialog, one tap, like `UpdateInstaller`).
- **Two processes on weak phones** (phone A: 47 MB free, 588 MB swap). Hence services in the core process (§4), not
  as a third process.
- **An API promise binds.** From v1 on, every change to core calls needs a version number and a transition; today
  we change them daily. That costs speed, but is exactly the point.
- **Master key through the back door**: rule (b) is de facto the owner's vote on the first day (§6). Disclose, do not
  hide.
- **Third-party apps with payment right**: without rights per app a third-party app could drain the balance. Hence pairing with
  limits before everything else (C1).
- **Topic gossip** can carry spam; fair share per link (`fairshare.py`) applies there too, no new limit.
- **Parallel work**: e6fa is currently changing `attest`, `lottery`, `rounds`; C2 may only begin after its merge.

## 10. Decision question for the owner (one, yes/no)

Shall we lay out the split so that **only the core** holds the chip key and the **confirmers with more than 2/3
stake** decide which core builds count for relay seats (way (b), no fixed signing key), and build C1 + C2 before
the 3.1., the rest afterwards?

Recommendation: **Yes.** It is the only examined way without a key holder, it uses only what is already decided and
built, and it closes the Android gap without endangering the start date.
