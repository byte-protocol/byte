# BYTE app: concept and specification (draft 2, 2026-12-10)

Replaces draft 1 Basis: the BYTE core with the single rule of 10 Dec (`byte\docs\ARCHITECTURE.md`, section 0), coins with one-time keys (`byte\docs\COINS.md`, decision), the research on built-in chips (`byte\docs\research\BUILT-IN-CHIPS-OFFLINE.md`), the naming proposals (`byte\docs\research\NAMES-BALANCE-UNIT.md`), the style guide (`byte\docs\ci\STYLE-GUIDE.md`) and the requirements of 10 Dec and .

**Apps built from this concept:** the separate `byte-app` repository (private), screenshots of the real apps under `byte-app\docs\images\`. The ten sketches of draft 1 (`sketches\`) are obsolete; the screens of the built apps are authoritative.

Status markers: **[fixed]** = decision, **[proposal]** = proposal of this write-up, **[open]** = still to be decided or measured, **[not verified]** = taken from documentation, not tested on a device.

Feature levels (separate from the markers above): ✅ working (really tested) · 🔧 in development (code started, untested) · 💡 planned (idea only). Legend in the [README](../../README.md#status-levels); the level of every screen is in section 10.1.

## What changed compared with draft 1

| Draft 1 | Draft 2 (owner) |
|---|---|
| NFC chip card "BYTE card" as the way to a guarantee | **Dropped.** No extra card, no extra hardware. Only the chip already built into the device counts. |
| Warning screen "accept at your own risk" (S5), setting "Unsecured payers" | **Dropped.** No warning mode. There are only two states: "valid" or "cheque". |
| Double-spend proof, block list, blocking payers, confirmers | **Dropped** (core). Reconciliation runs only over lists of redeemed receipts (gossip). |
| Balance as an account in the chip with a counter | **Coins with one-time keys** (core): every coin has its own key that can sign only once. |
| Unit "BYTE" | The network is called BYTE, **the name of the balance is open** (decided 07:15: simply **BYTE**). Configurable in exactly one place in the apps. |
| "Pay", "payment" in the interface | **"Send" and "Receive"** everywhere (buttons, history, messages), owner|
| Route choice per transaction, route checkboxes visible | **One profile: Cheap / Fast / Offline.** Balance and messages automatically travel privately on the cheap route, browsing by bandwidth. Route checkboxes per area only under "Advanced" |
| Privacy switch | **Anonymous always on**, no profile, no setting for it |
| – | **Switch "Gift"** when sending and **switch "Share internet for free"** (price 0) when sharing |
| – | **Chat** over the BYTE network: text, small images, end-to-end, anonymous, offline device to device, store-and-forward on the way; send balance in chat |
| One balance in the chip | **Two wallets: purse** (coins in the chip, offline, gone if lost) **and account** (online, recoverable with 12 words); moving by dragging. The difference is shown only by a small symbol (chip or lock) with an info window, no explanatory text, no gimmicks (, ; core: task 20261210-061111-59e7) |
| Services screen only as an idea | **Internet exit, internal BYTE network and browser with bandwidth adaptation** as its own area "Network" (built in parallel). |

## Terms and operation (fixed, owner to )

| Term | Meaning |
|---|---|
| **online** | the ordinary internet |
| **on BYTE** | connected to the BYTE network (neighbouring devices, list reconciliation) |
| **BYTE** | name of the balance, no extra name |
| **Send / Receive** | the only words for money flows; never "Pay", "Collect", "Gift" |
| **Network cost** | BYTE incurred on the way for relaying. Free routes cost nothing. |

- The header shows both separately: "online / not online" and "on BYTE / not on BYTE".
- Chip hint when sending: ✓ "Arrives immediately because you are on BYTE", or, with a security chip, always immediately; ✗ "Not on BYTE: counts only later because this phone has no security chip". Shown only when it applies.
- Bar: **Wallet · Earn · Settings**. Wallet = balance (purse + account), Send, Receive, Nearby; History and Chat as small icons at the top.
- **Earn:** large switches "Share internet" and "Relay", price by slider (Free = default, quarter, half, three quarters, full; the node calculates whole BYTE per byte, full price = 4 BYTE per byte), "earned today", "Earned by relaying", "Network cost", shared for whom.
- **Share internet "Direct only"** (default when free): whoever uses my internet for free may not pass it on. Enforced in the network node of the sharer: the request carries the user's signature over a key readable only by the sharer; if it does not come from the direct neighbour, the sharer refuses. Switch "Others may pass on my internet" (off = default). Test `byte-network/tests/test_network.py` case 7; proven for real: phone C → the laptop → PC refused.
- **Internet through other people's devices:** the price is shown beforehand and must be confirmed; free access loads directly.
- **Design:** CI variant B "Network" is the default, icons in the "Current" style in network colours; selectable in settings: Network / Current / Handover (large preview tiles, saved).
- **Settings kept simple:** design, backup, recovery; everything technical under "Details".

---

## 1. Goal, target group and core benefit

**Goal.** An app with which anyone holds balance in the BYTE network like cash, pays from device to device (even without internet), relays data for others with their own devices and gets balance for it, and reaches the internet and internal BYTE sites through the BYTE network.

**Target group in one sentence.** People who want to exchange network capacity without a bank, without a phone company and at times without internet: first people with several devices at home, then regions with a weak or expensive network.

**Core benefit in one sentence.** "Pick a device, an amount, a finger: sent; with a chip valid at once, without a chip like a cheque that is redeemed at the next online contact. Plus a chat that works without internet, and my devices earn on the side by sharing."

**What BYTE is not [fixed].** Not meant as money in the legal sense, but a unit for network capacity. No sale, no ICO, no exchange into fiat currency in the app.

### Fixed decisions the app implements

| No. | Decision| Consequence for the app |
|---|---|---|
| E1 | Fixed total supply, no negative balance, no credit | No button can pay more than the coins available. |
| E2 | Portable like cash | Coins live on the device, not on a server. No account opening. |
| E3 | **Single rule:** offline, a payment is valid only if every coin is signed by an attested one-time key in the built-in hardware chip | Receipt with chip origin: "valid" at once. |
| E4 | **Without a chip: only after an online check** (like a cheque) | Receipt without chip origin: "cheque", redeemed automatically at the next online contact. No warning screen, no question to the user. |
| E5 | **Gossip on every connection**; every connection to the outside reconciles automatically for everyone | No "Reconcile" button needed. Reconciliation runs on every contact and is visible in the history. |
| E6 | No amount limits, no blocking, no confirmers, no extra hardware | No maximum amount, no block list, no card. |
| E7 | Relaying with a price per byte, free choice, also 0 | Price selection as a choice (Free / Cheap / Normal / High); the sender sees price and duration beforehand. |
| E8 | Route choice by the sender: fastest, cheapest or balanced (default); fairness: 5–10 % of routes deliberately through new, little-used relays | Three-step selector in the browser and when sending. |
| E9 | Internet exit, internal BYTE network, browser with bandwidth adaptation | "Network" area with browser; reader mode on narrow routes (Bluetooth), full page on wide ones (Wi-Fi). |
| E10 | Anonymous, encrypted, statistics only voluntary | No names, no numbers, no keys to type; statistics off by default. |
| E11 | Name of the balance open (BYTE (owner)) | The unit appears in the apps in a single place (`ui/unit.js`). |

---

## 2. Design rules

According to `byte\docs\ci\STYLE-GUIDE.md`, **variant A "Current"** (glass-like, data stream; closest to the owner's requirement ) **[proposal, until a variant is chosen]**.

1. **Glass-like and calm.** Deep background `#0B1E2D` with soft flow lines (at most 7, 15–30 % opacity), cards of frosted glass (blur, light edge, slight shadow, radius 24–36 px). 3D only through light and shadow.
2. **Data stream as motif.** The balance disc in the middle carries three flowing streams (brand gradient `#1FA8C0` → `#5BE0D0`). When balance or data flows, points of light run along the lines.
3. **Round.** Main actions as round glass buttons with an icon: Send ↗, Receive ↙, Chat. Text only for amounts and short hints (at most three words).
4. **Two states, always shown the same way:** aqua with a checkmark shield = **valid** (chip, valid offline or redeemed). Light blue dashed with a clock = **cheque** (waiting for online check). No orange, no red for warnings; red only for technical errors (e.g. "Device not reachable").
5. **As simple as possible.** Start page: balance, three buttons. Every send takes at most three touches: choose device, amount, finger.
6. **Choice instead of free text, never IDs.** The counterpart as a round tile from "Nearby" or "Recent"; amounts through quick selection (10 / 100 / 1 000 / All) or number pad; sites in the browser from a list; prices as four levels. Keys and addresses never appear in the interface.
7. **Large and legible.** Amounts at least 28 pt (Manrope 700), thousands with a narrow space (1 250 000). Text in Inter.
8. **Accessible.** State never by colour alone (shield or clock as a sign), screen-reader texts for every icon, haptics on receipt (one short = valid, two short = cheque), "Reduce motion" switches the streams off.
9. **Light and dark** follow the system; US English spelling; languages first English, then German, Spanish, French, Italian.
10. **Forbidden** (guide): coin images, "B" in a circle, rockets, neon green on black, chain links, real names.

---

## 3. Screens

Navigation at the bottom as a glass bar with five round icons: **Balance · Chat · History · Network · Share**, settings at the top right (desktop: sidebar). Send, Receive, Move and Pair are flows on top of these.

| No. | Screen | Purpose |
|---|---|---|
| S1 | Setup | Check chip, result in one sentence, bind fingerprint, done |
| S2 | Balance | Total disc with streams, below two calm glass cards **Purse** (chip symbol) and **Account** (lock symbol), Move button, three main buttons Send · Receive · Chat |
| S3 | Send | Choose counterpart, amount, Gift switch, finger; line saying whether it counts at once or arrives as a cheque |
| S4 | Receive | Ready pulse, incoming item as a card with state valid/cheque |
| S5 | History | Network picture with flowing points, list "Sent/Received" with state, reconciliation line |
| S6 | Share | Switch "This device shares", price per byte (4 levels), share internet, switch Free (price 0), paired devices |
| S7 | Pair device | pair once, reward goes to this device, price |
| S8 | Network and browser | Internet through an exit or internal BYTE sites from a list, bandwidth, price and data volume beforehand, reader mode |
| S9 | Settings | **one profile** Cheap / Fast / Offline, "Advanced" with routes per area (Send, Chat, Browse), Anonymous (always on, no switch), statistics, design, chip |
| S10 | Chat | Conversations, add contact (from nearby or QR), conversation with text, small image, send balance; state per message "delivered" or "on the way" |
| S11 | Move | Purse ↔ account, amount, finger |

### S1 Setup

- A large glass disc rotates during the chip check (up to about 10 s on StrongBox devices).
- Result in one sentence, without technical terms:
 - **"What you send counts immediately, even offline."** (attested one-time key present)
 - **"What you send counts after the online check."** (all others)
- No "Connect card" button, no warning, no red: both results are normal operating modes.
- Bind the fingerprint once (where available), otherwise the device lock (PIN).
- No input: no name, no email, no number. New devices start with 0.

### S2 Balance

- Glass disc with amount and unit (BYTE (owner)), three streams flow slowly while the device is connected.
- Below it one line: **"of which 250 as cheque · will be redeemed online"** (only when cheques exist).
- Three round buttons: ↗ Send, ↙ Receive, Chat.
- Glass card "Relaying active · +38 earned today" with a pulse dot.
- Glass card Connection: "online · reconciled 12 s ago" or "offline · 3 neighbours".

### S3 Send

1. **Who?** Round tiles "Nearby" (Bluetooth, Wi-Fi, local network) and "Recent" (reachable through relays). Device name of the counterpart (chosen by them), never an address.
2. **How much?** Quick selection 10 / 100 / 1 000 / All or number pad. No limit.
3. **Finger.** Round button "Place finger". Afterwards a point of light flies to the recipient's tile.
- Below the amount, before sending, it says what happens at the recipient: "counts at once" (my device has a chip and all coins have chip origin) or "arrives as a cheque" (otherwise). This is information, not a warning.
- Gifting is the same flow.

### S4 Receive

- Round disc with arrow ↙ and a pulsing ring: "Ready".
- An incoming item appears as a glass card: "+250 from Laptop · just now" with state **valid** (shield) or **cheque** (clock, "will be redeemed online"). No further click, never "accept/decline".
- If the device goes online or meets a device with a connection to the outside, the cheque is checked: covered → state changes to valid (point of light, short haptic). Not covered (the same coin was already redeemed) → the card shows "Cheque not covered" in grey, and the amount never counts toward the balance. This is the only case in which something "does not work", and it can occur only with cheques.

### S5 History

- **Top:** network picture as a glass card. Centre = this device, neighbours around it. Aqua points = data, light points = balance.
- **Reconciliation line:** "Reconciled with Laptop 4 s ago · 2 new entries". Shows that gossip is running, without any operation.
- **List:** direction, amount, counterpart, state (valid / cheque / not covered), time. Filters as round chips: All · Sent · Received · Cheques.
- Only what this device sees itself (onion principle).

### S6 Relaying

- Main switch "This device shares" (relays).
- **My price per byte:** Free · Cheap · Normal · High (value in small text below, e.g. "1 per kB"). Custom value through a dial, never a keyboard.
- **Route choice:** not here, but through the single profile in S9 (Cheap / Fast / Offline). A small share of routes automatically goes through new relays (4.8).
- **Permissions per route** with plain-language hint: Wi-Fi (on), Bluetooth (on), local network/Ethernet (on), mobile data (off, "uses data from your plan"), share internet exit (off, "foreign traffic runs through your connection"), storage for offline mail (on, 2 GB), "Only when plugged in" (phone: off).
- **My devices:** paired relays (router, laptop, TV, ESP32) with earnings; button "+ Pair device".
- **Earnings:** today / month.

### S7 Pair device (one-time)

1. "+ Pair device" → the app searches the local network and Bluetooth for devices in pairing mode and shows them as round tiles.
2. Confirm on the device (button, scan an on-screen QR); never type a code.
3. "Reward goes to": list of own devices with a balance (default: this one).
4. Price (4 levels) and permissions pre-filled.
5. Checkmark. "Pair once, then everything runs on its own."

Technology [proposal]: pairing certificate "device N collects for account K, price P", signed by the account. The relay itself has no balance and collects receipts for K (core: `Ledger::Collector`). When an own device picks them up, its vault accepts each exactly once.

### S8 Network and browser (E9)

- **Two round tabs at the top:** **Internet** (through an exit in the BYTE network) and **BYTE sites** (services that devices in the network offer, without internet).
- **Choose sites instead of typing:** list "Sites nearby" (name + device, e.g. "Garden · the laptop") and "Recent"; for the internet bookmarks and an address bar only for ordinary web addresses, never for keys.
- **Before loading:** route (e.g. "PC → the laptop → here"), estimated data volume, price and duration: "≈ 180 kB · ≈ 2 · ≈ 3 s".
- **Bandwidth adaptation:** the app measures the route and picks the format:
 - narrow (Bluetooth, < 200 kbit/s): **reader mode**, text only, images strongly reduced or on tap;
 - medium: images reduced, no videos;
 - wide (Wi-Fi, cable): full page.
 The user can override the level with a round switch.
- **Offer your own site** (desktop first): choose a folder (file picker), choose a price, visible to everyone / only my devices.
- Relays see no content (onion layers, with HTTPS additionally for internet sites).

### S9 Settings and backup

- Profile: **Cheap** (default) / **Fast** / **Offline**. Below it expandable "Advanced": routes per area as checkboxes (Bluetooth, Wi-Fi, Wi-Fi Direct, internet, mobile data) for Send, Chat, Browse.
- Anonymous: always on, no switch.
- Confirm: on every send (fingerprint or button).
- Design: system / light / dark. Language. Reduce motion.
- Anonymous statistics: off (default).
- Chip: result of the check in one sentence, details expandable (chip type, attestation, one-time key yes/no).
- **Moving** to a new device: pair the new device, send "All" plus settings.
- **Backup** (optional, encrypted) only of settings, pairings and the list of redeemed receipts: file (USB stick) or the system cloud (Google Drive, iCloud, OneDrive). Never as an identity. Coins cannot be backed up (one-time key), like cash.

### S10 Chat (owner)

- **Conversations:** list with a round device tile, last message, time. Below it a round button "+ Contact".
- **Add contact:** tiles "Nearby" (devices the chat service sees) or show your own QR code or scan someone else's. The QR code contains only an anonymous key. Never type an address.
- **Conversation:** bubbles, text input field, round buttons Image (reduced to a longest side of 480 px, JPEG quality 0.5, typically 10–40 kB) and Send balance (same flow as S3, the result appears as a bubble). Per own message "delivered" (receipt from the recipient) or "on the way".
- **Technology (built, desktop and Android):** device to device on the local network; discovery by UDP broadcast (port 47471), letters over TCP (47472). Every letter is sealed for the recipient (one-time key X25519, HKDF-SHA256, ChaCha20-Poly1305); carriers see only the recipient key and the size. **Every connection reconciles in both directions:** whoever connects hands over their letters and fetches letters for themselves; so it is enough if one side can accept connections. If the recipient is not there, the letter stays in the outbox and every visible device carries a copy until it meets the recipient (store-and-forward, lifetime 7 days). Bluetooth/Wi-Fi Direct as a route: built in the node work, not yet connected in the apps **[open]**.

### S11 Purse and account (owner)

- Two equally calm glass cards side by side, each with amount and unit. No explanatory text below.
- Small symbol at the top right: **chip** on the purse, **lock** on the account. Tapping opens a small info window with one sentence: "In the chip of this device. Usable offline. If the device is lost, it is gone." or "Backed up and recoverable with 12 words. Usable online only."
- **Moving:** drag one card onto the other (or the round button between them), choose an amount, finger. No animations with flying coins.
- Technology: the core builds account and moving; the apps call `/account/status` and `/action/move`. As long as the node cannot do this, the account card shows "–".

---

## 4. Flows step by step

### 4.1 First setup

1. Open the app, language from the system.
2. Chip check: create a one-time key (Android `setMaxUsageCount(1)`, StrongBox if present), read the attestation, check whether `USAGE_COUNT_LIMIT=1` is in `hardwareEnforced` (measurement app `byte\android\messapp`).
3. Result sentence (S1). Node key and coin key kept separate.
4. Bind the fingerprint. Done, balance 0.

### 4.2 Sending nearby

1. Sender: ↗ Send, choose counterpart, amount, finger.
2. Both devices connect encrypted (handshake `link.rs`) and **first reconcile their lists of redeemed receipts** (gossip, E5).
3. The recipient supplies fresh keys for the new coins (number = ones in the amount, `COINS.md`).
4. The payer's chip signs with the one-time keys of the coins spent; every signature uses up its key. Change goes to new own keys.
5. The recipient checks the origin of every coin back to genesis offline:
 - all signatures from attested one-time keys → **valid**, in the balance at once;
 - otherwise → **cheque**, waits.
6. Confirmation of receipt comes back; if the connection breaks, the payer offers the payment again at the next contact and the recipient recognizes "already received".

Measured in the field test: times are in its report; target below 2 s **[open]**.

### 4.3 Sending from a distance

Like 4.2, the payment travels as an onion through relays. Control messages are free. If no route exists, it waits in the own outbox and goes out at the next contact ("on the way").

### 4.4 Cash route without radio

Payment as a QR sequence or a file (USB stick, messenger). The recipient opens it; check as in 4.2 step 5.

### 4.5 Redeeming a cheque (E4)

1. The recipient holds a cheque.
2. As soon as they are online themselves **or** a neighbour with a connection to the outside is present, the cheque is checked against the lists of redeemed receipts.
3. No earlier redemption of the same coins → the cheque is redeemed (added to the list and distributed to all neighbours), state **valid**.
4. Already redeemed → "not covered", never counts. Whoever redeems first has the coin.
5. The user does nothing.

### 4.6 Reconciliation (gossip, E5)

- **On every connection** (DISCOVER/OFFER/CONNECT, also when merely relaying) two devices exchange the differences of their lists of redeemed receipts (delta reconciliation with short IDs, `COINS.md`).
- **Every connection to the outside reconciles for everyone:** if a device has internet or contact with another island, it takes the lists and open cheques of its neighbours along, checks them and brings the result back. A village without internet is thus reconciled with every device that goes out and comes back in.
- Cost: reconciliation is free (control traffic) so that nobody switches it off.

### 4.7 Relaying and reward (runs on its own)

1. Foreign data arrives, with a promise per byte in the onion.
2. The device relays if the promise is at least its price.
3. Above a threshold it issues an invoice; the predecessor pays with an ordinary payment.
4. Paired devices without a balance collect for the owner; the owner's device fetches the payments at the next contact.

### 4.8 Route choice (E8)

- The sender chooses: **fastest** (shortest latency, price irrelevant), **cheapest** (lowest price, duration irrelevant), **balanced** (default: price and duration weighted).
- Price and estimated duration are shown before sending.
- **Fairness [fixed ]:** a small random share of routes (about 5–10 %) deliberately goes through new or little-used relays, provided they stay within the sender's price and quality limit. No obligation, no guarantee.

### 4.9 Browser (E9)

1. Network → Internet or BYTE sites, choose a site from the list.
2. The app measures the route (small probe), picks the format (4 levels), shows route, data volume, price, duration.
3. Load; a counter runs along. If needed, tap "full page".

### 4.10 Moving and loss

Coins cannot be backed up (every copy would be a double spend; the one-time key prevents that anyway). Like cash: device gone = coins on it gone. Moving works by paying the whole balance to the new device. Settings, pairings and the list of redeemed receipts can be backed up.

---

## 5. Technology per platform

### 5.1 Basic structure of the built apps

- **One interface for all platforms** (`byte-app\ui\`: HTML, CSS, JavaScript, fonts Manrope/Inter embedded, no network dependency).
- **One core interface** (`ui/core.js`): balance, neighbours, send, history, reconciliation, relaying, browser. It talks to the BYTE node on the same device (today the field-test node, HTTP on `127.0.0.1`), later directly to the Rust core as a library.
- **Shells per platform** (`byte-app\platforms\`): Android (Java, WebView, BiometricPrompt, chip check through the Android Keystore), Windows/Linux/macOS (Rust with `wry`/`tao`, system web view), iPhone (Swift, `WKWebView`, Face ID/Touch ID through LocalAuthentication).
- **Later:** the Rust core as a library directly in every shell (Android through JNI, iPhone/macOS through a C interface), so that no separate node process is needed any more.

### 5.2 Chip per platform (single rule E3)

Only an **attested one-time key in the built-in chip** makes payments valid offline. Everything else pays with cheques. No extra hardware.

| Platform | Chip | Valid offline? | Status |
|---|---|---|---|
| Android 12+ with a one-time key in hardware (`USAGE_COUNT_LIMIT` in `hardwareEnforced`), StrongBox or TEE | Android Keystore, key attestation | yes | The measurement app shows it per device; phone C = yellow (software limit only), so cheque |
| Android without a one-time key in hardware | Keystore without counter | no, cheque | phone C measured |
| iPhone / iPad | Secure Enclave protects only the key, no one-time counter | no, cheque **[not verified]** | per research no one-time key |
| Mac | Secure Enclave, like iPhone | no, cheque **[not verified]** | |
| Windows | TPM 2.0 (Platform Crypto Provider), no attested one-time limit | no, cheque | TPM measured on the PC (field test) |
| Linux | TPM 2.0 or software | no, cheque | |
| Router, TV, ESP32 | none needed | – (collect only) | |

The research (`BUILT-IN-CHIPS-OFFLINE.md`) notes that even one-time keys only make attacks much harder, not impossible (chip attacks in the lab). That remains residual risk 8.2.

### 5.3 Check on receipt

Offline: chain of origin of every coin back to genesis, every signature from a one-time key with a valid credential (manufacturer root from the genesis) → valid. Otherwise cheque. No block list.

### 5.4 Fingerprint

| Platform | Binding |
|---|---|
| Android | `BiometricPrompt` (built into the app); later `setUserAuthenticationRequired(true)` + `CryptoObject`, so that the chip signs only after biometrics. Fallback: device lock. |
| iPhone / Mac | `LocalAuthentication` (built into the iPhone shell); later key with `.biometryCurrentSet`. |
| Windows | Windows Hello **[open, not built in this version]**; until then a confirm button. |
| Linux | Confirm button (no uniform fingerprint service). |

### 5.5 Radio routes

| Route | Android | iPhone | Windows | Mac | Linux |
|---|---|---|---|---|---|
| Local network (Wi-Fi/cable) | yes | yes (local network permission) | yes | yes | yes |
| Bluetooth | yes | limited in the background | yes | yes | BlueZ |
| Wi-Fi Direct / hotspot | yes | no for apps | limited | limited | yes |
| Internet | yes | yes | yes | yes | yes |
| QR / file | yes | yes | yes | yes | yes |

The field test measures local Wi-Fi between phone C, the laptop and PC; the Bluetooth hop is built by the node work. Other cells **[not verified]**.

### 5.6 Background operation

| Platform | Consequence |
|---|---|
| Android | Foreground service with a persistent notification ("BYTE is relaying"); offer a battery exemption during setup |
| iPhone | no continuous operation; mainly balance and browser, relaying only while the app is open |
| Windows / Mac / Linux | icon in the taskbar/menu bar, good relays and site providers |
| Router, Raspberry, ESP32 | service or firmware, best relays |

### 5.7 Distribution without a store

Android APK directly; Windows/Linux as an executable; macOS as an app bundle; iPhone only with an Apple account (see 10.2). Stores only after legal clarification (section 9).

---

## 6. Data model (device only, never server)

| Data | Where | Backed up? |
|---|---|---|
| Coin keys (one-time) | in the chip | never |
| Coins with origin | app storage | no (worthless without the key, a copy gains nothing) |
| Node key | chip or Keystore | no |
| List of redeemed receipts | app storage | yes (optional) |
| Cheques (waiting) | app storage | yes |
| Pairings, prices, permissions | app storage | yes |
| History | app storage | optional |
| Statistics | only when switched on | – |

---

## 7. Internet exit and internal network (technical)

- **Exit:** a device with the permission "Share internet exit" accepts requests from the BYTE network and fetches the page from the internet. Payment is per byte to every relay on the route and to the exit. Built in the node work (PC as exit, route PC → the laptop → phone C).
- **Internal network:** sites and services that a device offers are reachable under a readable name and the node key; the app shows only the name. Name registry (BNS) **[open]**: until then a list of sites nearby.
- **Bandwidth adaptation:** a small measurement probe before loading; format in four levels (text, reader mode, reduced, full); data volume and price beforehand.
- **Security:** content end-to-end (onion), with HTTPS additionally TLS; the exit sees only what any internet provider sees.

---

## 8. Security and residual risks (honest)

### 8.1 What the app guarantees

- No negative balance, no new supply: sum of outputs = sum of inputs, signed (core tests).
- With an attested one-time key: the chip refuses a second signature of the same coin, even after a backup is restored (core test `chip_refuses_second_signature_even_after_restore`, simulation).
- Without a chip: nothing counts before it is checked online; the first redeemer wins.
- Anonymous: no names, separate keys, end-to-end encryption, no keys in the interface.

### 8.2 Residual risks

| Risk | Handling |
|---|---|
| Chip cracked in the lab (one-time key bypassed) | Residual risk without an amount limit; becomes visible at the next reconciliation, but is not reversed |
| Leaked manufacturer attestation keys | Choose manufacturer roots in the genesis deliberately narrowly **[open]** |
| Cheque not covered | affects only cheques; the app never counts cheques toward the available balance until they are redeemed |
| Two islands without a connection redeem the same coin | can happen only with cheques that were each checked "online" against an incomplete list; island reconciliation on every contact with the outside (4.6) |
| Device lost | like cash |
| Relay abused for foreign traffic | "Share internet exit" is off by default |
| Traffic analysis | padding to fixed sizes later |

---

## 9. Legal (open points, not verified)

Unchanged from draft 1: classification by the financial regulator (payment token?), distribution of the initial supply, telecommunications law (relaying for a fee, telecom regulator), liability for foreign traffic at the internet exit, data protection, taxes, store policies (crypto wallet, VPN), foreign rules. Before any public release: a request to the financial regulator on whether the project is subject to supervision, and a specialist in telecommunications law.

---

## 10. Implementation

### 10.1 State of the built apps (2026-12-10)

See `byte-app\README.md` (build, verification, evidence per platform). In brief:
- **One interface** (`byte-app\ui`) for all platforms with S1–S11.
- **Windows, Linux, macOS:** one Rust program (`byte-app\platforms\desktop`, tao + wry, system web view), local service with a session cookie, forwarding to the BYTE node of the device, chip check (TPM), chat.
- **Android:** APK (`byte-app\platforms\android`), WebView, chip check with a one-time key like the measurement app, fingerprint (BiometricPrompt), chat in the same protocol.
- **iPhone:** Swift shell (`byte-app\platforms\iphone`, WKWebView, Face ID/Touch ID), built and started in the simulator through GitHub Actions.
- The apps talk to the node on the same device (today the field-test node, port 8470); without a node they show the labelled preview.

| Screen or function | Level | Evidence |
|---|---|---|
| S1 Setup and self-test | 🔧 in development | code and test scripts exist; no recorded run on all platforms |
| S2 Balance, S3 Send, S4 Receive | ✅ working | real screenshots on phone C, PC and the laptop; sending proofs |
| S5 History | ✅ working | in the installed apps (rows «Relay reward», «Staking reward», payments); byte-app `tools/history_test.js` passes 2027-01-01 |
| S6 Relaying (Earn) | ✅ working | relay with price on real devices; "direct only" demo phone C, the laptop, PC |
| S7 Pair device | ✅ working | PC and the laptop paired by a signed certificate (2026-12-10, byte-mesh `mesh/owndevices.py`); own-device payment between them 179 ms (2026-12-31) |
| S8 Network and browser | ✅ working | exit and reader mode measured on real devices |
| S9 Settings and backup | 🔧 in development | settings exist; backup depends on the account module wiring |
| S10 Chat | ✅ working | real test PC and Linux laptop, phone C proofs |
| S11 Purse and account (moving) | 🔧 in development | the module works (27 tests); the node serves backup words and restore (byte-mesh `mesh/words.py`), but not moving between purse and account |
| Network Explorer and coverage map | ✅ Explorer · 🔧 coverage map | Explorer in the installed apps since 0.130 (certified rounds listed on PC 2026-12-26, byte-app `docs/NETWORK-EXPLORER.md`); map not tested between two devices |
| Chip check on Android (one-use key) | ✅ working | ran on the phone C: no qualifying key |
| Receipts signed by a hardware-backed key (phone TEE, PC TPM) | ✅ working | field-test node on three real devices |
| One-use key per coin on a real phone | 💡 planned | stage A2; no tested device qualifies |
| Windows, Linux, Android apps | ✅ working | service, chat and screenshots on real devices |
| macOS and iPhone apps | 🔧 in development | CI builds only, no real device |
| Windows Hello, background service | 💡 planned | stage A4 |
| Names (BNS) | 💡 planned | stage A5 |
| Own sites with a price per visit | 🔧 in development | the price field exists in the node, untested |

### 10.2 What is missing for iPhone and Mac

- **iPhone on a real device:** needs an Apple account (free: installation through Xcode on a Mac, valid for 7 days) or the Apple Developer Program (99 USD/year) for TestFlight. Both are a purchase or an account, so not done.
- **Mac:** an unsigned build works through GitHub Actions; signed and notarized (Gatekeeper) only with the Apple Developer Program.

### 10.3 Next stages

| Stage | Content |
|---|---|
| A1 | Rust core with the coin vault as a library in the shells (JNI / C interface), node process dropped |
| A2 | Android: really use the one-time key for coin signatures (`setMaxUsageCount(1)` + `CryptoObject`) |
| A3 | Bluetooth and hotspot routes in the shells (take over from the node work) |
| A4 | Windows Hello, taskbar icon, background service |
| A5 | Names (BNS), offer own sites |
| A6 | Audit, legal clarification, distribution (only with a decision) |

---

## 11. Metrics

| Metric | Target | How |
|---|---|---|
| Payments without conflict | 100 % for chip payments; 0 uncovered cheques counted as balance | Field test, reconciliation counter |
| Time finger → valid | under 2 s locally | App measurement |
| Time cheque → redeemed after online contact | under 5 s | Field test |
| Touches per payment | at most 3 | Flow test |
| Share of routes through new relays | 5–10 % | Route statistics in the node |
| Load time reader mode over Bluetooth | under 5 s per page | Browser measurement |

---

## 12. Open decisions

1. **Name of the balance:** OLEA (proposal), RHEO or UNDA (`NAMES-BALANCE-UNIT.md`).
2. **CI variant:** A "Current" is implemented in the apps (proposal); B or C would be a colour swap in `ui/style.css`.
3. Does an Android TEE with a one-time key (without StrongBox) count as a chip? Proposal: yes, if `USAGE_COUNT_LIMIT` is in `hardwareEnforced`.
4. Manufacturer roots in the genesis: which manufacturers?
5. Distribution: direct download or stores (an organization as publisher is needed).

---

## 13. Verification

- This file: no BYTE card, no warning mode, no block list as a feature (named only in the change table above and as "no").
- Apps: `byte-app\README.md` describes build and verification per platform, screenshots under `byte-app\docs\images\`.
