<p align="center">
 <img src="ci/variants/b-network/application/readme-banner.png" alt="BYTE: Not online. On BYTE." width="100%">
</p>

# BYTE: the Visual Whitepaper

**Not online. On BYTE.**

*Install the app. Be on BYTE. The new online – decentralized.*

[Back to the README](../README.md) · [Architecture](ARCHITECTURE.md) · [Marketing plan](MARKETING.md)

![Join with the phone you already have](whitepaper/img/01-join.svg)

> **What Bitcoin did for money, BYTE does for the internet.** Completely decentralized: a new era of the internet, built by the devices of the people who use it.

*How to read this paper.* Every chapter explains one idea in plain words and then shows it. You can read the text alone, or the pictures alone. Each chapter carries a status line with the levels explained in [Status levels](#status-levels): ✅ **working**, 🔧 **in development** or 💡 **planned**. Nothing marked 💡 **planned** is presented as finished. BYTE today is a **private prototype**: the protocol core, a simulation, a Python node on real devices and a test app exist; the public app does not.

## Status levels

Every function and feature in this documentation carries exactly one of three levels. Nothing is called "working" without evidence.

| Level | Meaning |
|---|---|
| ✅ **working** | Really tested: on real devices, or by real tests that pass. |
| 🔧 **in development** | Code exists or was started, but it is not tested end to end. |
| 💡 **planned** | An idea only. No code yet. |

---

## The short version

1. **A new internet that every device can be part of.** Phones, laptops, routers, TVs, small boards: each can relay traffic for the others, and the network can wrap around the whole world.
2. **Join without any investment, with the phone you already have.** Open the app, switch it on, wait a moment: you are on BYTE. You relay at once and receive BYTE for it. No purchase, no mining device, no stake. *(🔧 in development: the app exists as a test build.)*
3. **On BYTE gets you online.** The first thing BYTE does is bring people onto the internet. Later it spreads, device by device, village by village, until most of it runs directly between neighbours.
4. **It starts small and still works.** While the BYTE network is thin, the ordinary internet is the bridge. The denser BYTE becomes, the more runs directly and for free.
5. **Share internet and earn.** You set your price as a relay: free, or up to 1:1. Whoever closes a gap in the network gets the traffic.
6. **Even offline. Even off BYTE.** A phone with a security chip can pay another phone directly, with no internet and no BYTE connection. Phones without a chip pay like a cheque: it counts once the receiver is on BYTE.
7. **Private by design.** No account, no names, a key instead of an identity. Relays see only the next step, never the whole route. Everything beyond that (GPS, a profile, being findable) is your own choice and off by default.
8. **Not only a rescue network.** Strong Wi-Fi, directional radio and laser links between houses and cities can make BYTE ultra-fast, and the network always prefers the fastest, shortest line.

**Words we use.** *Online* means the ordinary internet. *On BYTE* means connected to the BYTE network. *Send* and *receive* are how credit moves. *Network cost* is the price relays ask for carrying your traffic; the standard is free. *Earn* means collecting a price you chose as a relay. BYTE is also the name of the credit: one name for the network and the unit.

**What BYTE is not.** It is not a new coin for sale. There is no mining, no token offering, and the app takes no money. New BYTE are minted only as a reward for relaying and staking, with a reward that halves (32 EB, 16 EB, 8 EB a round of 1000 s) until exactly 1 YB exists after 17 months and then stays at 1 EB a round for ever (no upper bound since 0.133; 1.585 ZB cap in 0.125–0.131; networks made before 0.122: 21 YB), and the unit exists only to pay for network service.

---

## Advantage: one network for all your devices

With BYTE you connect all the devices in your home without thinking about which device, which route or which operating system. BYTE chooses the way itself from all available links (LAN/Wi-Fi, sound, Bluetooth, radio, ESP32 small devices) and runs on Windows, Linux and Android. ✅ working on real hardware today: sound on five device pairs (the laptop to phone C, phone C to the laptop, PC speakers to the laptop, the laptop to PC, PC speakers to phone C), sending PC to the laptop over the LAN, the ESP32 collector. 🔧 in development, not tested on real devices: Bluetooth as a native BYTE link, radio, phone calls, iOS (simulator build only).

## 1. What BYTE is

![A new internet on every device](whitepaper/img/02-what-is-byte.svg)

*Status: ✅ working: protocol core and simulation (130 tests); 🔧 in development: real transports for the Rust core.*

The internet you use today is rented. A handful of companies own the cables, the masts and the data centres, and when their network ends, yours ends: in a dead zone, on a mountain, at a festival, after a storm, behind a blocked service. Mesh chat apps can talk without a network but cannot pay anyone for relaying. Payment networks need a connection. Sharing your hotspot with a neighbour is a favour you cannot settle.

BYTE removes these walls. It is a **decentralized internet in which every device can do three things**:

- **Relay** traffic for other devices, at a price the owner chooses: free, or up to 1:1 (credit for traffic), and anything cheaper in between.
- **Pay and give** credit directly from device to device, also with no internet. Every send can be a gift.
- **Stay private.** Relayed traffic is wrapped in onion layers, one per hop, so nobody on the way reads along.

Because the network is made of the devices themselves, it has no centre to switch off and no company in the middle. Because relaying can earn credit, people have a reason to build and extend it. And because the same protocol runs over any path (Wi-Fi, Bluetooth, a phone call, radio), it can reach places that no single technology reaches.

---

## 2. On BYTE gets you online

![How BYTE spreads](whitepaper/img/03-spread.svg)

*Status: ✅ working: the relaying and credit protocol (simulation and real devices); 💡 planned: automatic spreading over real radio paths.*

BYTE needs almost nothing to start. **One device with any connection is enough**: phone signal, satellite, Wi-Fi, it does not matter which. That device passes its connection on, directly and free of charge, to everybody nearby who has none. Those devices pass it on to the next, and so on. A village becomes a region, a region becomes a country.

That is why the first thing BYTE does is **bring people online**. Someone with a connection shares it, the people around them join, and later the network spreads on its own, outward from wherever people connect.

### It works from day one

A new network normally has a chicken-and-egg problem: nobody joins an empty network. BYTE avoids it with a bridge. **While BYTE is small or patchy, traffic that cannot yet travel directly runs over the ordinary internet.** The three small pictures at the bottom of the graphic show the path:

| Stage | What it looks like |
|---|---|
| **Day 1** | Almost everything travels over the internet. A few neighbours already talk directly. |
| **Growing** | A mix. Wherever BYTE devices are close together, traffic runs directly and free; the gaps are bridged over the internet. |
| **Dense network** | Almost everything runs directly between devices. The internet is only needed for the last distant gaps. |

*The proportions in the graphic are an illustration of the principle, not measurements.*

### Small groups from the start

You do not have to wait for a big network. **In the same village or quarter, people can pay each other, write messages and open local pages directly and for free from the first day.** Only what leaves the group goes, at first, over the internet.

---

## 3. The note in the stairwell

![The note in the stairwell](whitepaper/img/04-stairwell.svg)

*Status: ✅ working: relaying over Wi-Fi and Bluetooth-PAN (Python node, real devices); 🔧 in development: small low-cost nodes (ESP32 relay).*

How does a network like this start in real life? Like this:

1. **A note goes up.** Someone hangs a note in the stairwell of their block: *«Get the app, join my Wi-Fi.»*
2. **10, 20, 30 neighbours join.** They connect to the shared connection over BYTE. The owner may earn a little from it, or share for free: their choice.
3. **It spills over.** Wi-Fi reaches farther than most people think. The next block hears it, joins, and the next one after that.
4. **A bridge, or a handful of small nodes.** Somebody builds a bridge between two blocks, or spreads cheap ESP32 boards. These small boards are 🔧 in development: the relay firmware compiles but has never been flashed; the collector firmware already runs on a real ESP32.
5. **The whole quarter** forms one network. Most traffic stays local, direct and free.
6. **Then the village, then beyond.** The same step, again and again.

Nothing in this story needs a mast or a new company. It needs one person who shares and a few who join.

---

## 4. Why the network grows by itself

![Why the network grows by itself](whitepaper/img/05-growth.svg)

*Status: ✅ working: price per byte, billing and route choice (simulation and Python node); 💡 planned: an extra reward for gap closers.*

A good network is one nobody has to plan. BYTE is built so that **the people who improve it are the ones who benefit**:

1. There is a **gap or a slow route**: two quarters with no link between them, or a long detour.
2. **Someone closes it** with a link, a bridge or a better connection.
3. **Traffic flows through them**, because route choice prefers lines that are cheap and fast. Whoever carries the traffic can earn on it.
4. The network is **faster for everyone**, more people join, and new gaps appear at the edge. Back to step 1.

Three things follow from this:

- **Joining costs nothing.** The phone you have is enough.
- **Sharing internet is earning.** You set the price as a relay, from free up to 1:1.
- **Every new link makes everybody faster.** Good connections win traffic; poor ones lose it.

<details>
<summary><b>What the code does today</b> (technical)</summary>

- Each relay publishes a signed offer with a **price per byte**: its wage as a percentage of the relayed bytes, 0 % free, 100 % = 1:1 (one BYTE per relayed byte), up to several hundred percent (Python node since 12.12.2026, byte-mesh `docs/PRICING.md`; the Rust core still takes a whole price per byte). The price is signed and is never raised afterwards; the destination asks for nothing (`src/relay.rs`, `docs/ARCHITECTURE.md` §5).
- After carrying traffic, a relay sends its predecessor a **bill**. The debtor pays what its own count covers, with an ordinary receipt (`src/node.rs`, §5 and §8a).
- Credit is **limited**: at most 10,000 unpaid per neighbour and 50,000 in total. A new device without credit therefore relays free routes first (`src/node.rs`).
- **Route choice** (Python node, `byte-network/network/route_selection.py`): the sender learns the topology from signed offers and searches loop-free routes of up to five hops. It scores each route by price per byte, bottleneck speed and expected duration. The profiles are *Cheap* (default), *Fast* and *Offline*.
- **Fairness share:** 7 % of route choices go to little-used relays, so newcomers get their first traffic. A run of 20,000 choices sent 7.29 % to newcomers and 0 % to an expensive route.
- **Not yet there:** the Rust core has no automatic route search (the sender names the route), and there is **no special bonus for gap closers**. That part is 💡 planned. Today, gap closers win simply because route choice prefers their cheaper or faster line.

</details>

### Capacity with confirmers

![Capacity versus number of devices](capacity/capacity-scaling.png)

Before the confirmers (10.12.) no payment touched a shared step, and the ceiling grew with every device (15 million TPS at a million devices, if every pair sent at once). Since the confirmers with a stake (0.39) every online payment needs a certificate, and today every confirmer votes on every payment of the whole network, while receipts and certificates are gossiped to every node. So the whole network shares one ceiling, set by its weakest node. Measured on 15.12.2026 (0.46): a confirmer votes 456 times per second on a phone A, 1,940 on the laptop and up to 5,200 on the PC (Python node, one thread); a lab network on the PC certified 145 / 103 / 41 payments per second with 1 / 3 / 7 confirmers and delivered 5 to 11 secure payments per second over one relay. Calculated: about 1 to 3 secure payments per second sustained for the whole network today, about 100 to 1,300 once each node stops rewriting its whole ledger file after every receipt. Millions per second need payment channels (confirmers only when a channel is opened or settled), bundled relay invoices and sharding of the confirmers by account. For comparison: Bitcoin about 7 TPS, Visa about 1,700 TPS on average. Details and proposals: [capacity report](capacity/CAPACITY.md).

*Status: ✅ working: signing, checking, certificates and Wi-Fi/LAN measured; 🔧 in development: stability under sustained load, sound in the ultrasound band, Bluetooth as a native BYTE link; 💡 planned: append-only ledger store, bundled invoices, sharding, channels.*

---

## 5. Send and receive

![Send and receive](whitepaper/img/06-send-receive.svg)

*Status: ✅ working: sending and receiving with test credit, in the simulation and in the Python node on real devices; ✅ working: receipts signed by a hardware-backed key (phone TEE, PC TPM) in the field-test node; 💡 planned: the chip-signed instant payment with one-use keys in the Rust core.*

Sending credit is one tap, and receiving it needs nothing. What differs is **when the receiver can be sure the money is theirs**:

- **A phone with a security chip** signs the payment with a key the chip never gives away. The receiver can check that signature on the spot, so the payment is **valid at once, even with no connection at all**.
- **A phone without a chip** can still pay. The payment travels along and **counts as soon as the receiver is on BYTE**, when it has been checked against the lists of spent receipts. It is like a cheque: it is good, but the bank has not seen it yet.

Three small rules complete the picture:

- **Network cost.** If your payment or message crosses relays that charge, you **see the price before you send**.
- **The standard is free.** Neighbours relay for nothing unless they chose a price.
- **Every send can be a gift.** Credit can be given over any number of hops, with no limit.

---

## 6. Even offline. Even off BYTE.

![Even offline, even off BYTE](whitepaper/img/07-offline.svg)

*Status: ✅ working: coin vault and offline checks in the simulation; 💡 planned: switching the node to the coin vault; 💡 planned: the hardware chip as vault with one-use keys (no tested device has a qualifying chip, see below).*

This is BYTE's strongest idea. **Offline** means no internet. **Off BYTE** means not even connected to the BYTE network. Two phones standing next to each other, with nothing else around, can still pay each other, directly, over Bluetooth, Wi-Fi Direct, a QR code or a radio link.

### How it works

1. **A one-use key.** The credit is split into coins whose value is a power of two. Each coin gets its own key inside the phone's security chip, and the key can sign **only once**. That is what prevents spending a coin twice.
2. **Pay.** The signed coin is handed to the receiver.
3. **Check.** The receiver follows the coin's chain of owners back to the start, offline, and accepts it. A coin that has been split gives change, so no value is lost.
4. **Compare.** Whenever two devices meet, they swap lists of spent coins (gossip). A double spend shows up as soon as the lists meet, and it marks only the one affected strand of coins.

Without a chip, step 1 is missing. The payment still travels with the receiver and counts once they are on BYTE.

### Everyday examples

A **village market** with no coverage, a **dead zone** in the mountains, a **blackout** after a storm: wherever people stand within reach of each other, they can pay.

### An honest look at today's phones

Instant offline payment needs a **hardware one-use key**. That is a feature of the phone, and **most phones do not have it yet**:

| Device | Result |
|---|---|
| phone C (Android 14), measured | Hardware key storage yes, but **no one-use key and no StrongBox**. It pays in cheque mode. |
| phone D (Android 10) | **Too old**: the one-use key option only exists from Android 12. This is derived, not measured; the measuring app did not run there. |
| iPhone, Windows PC | **Cannot**, according to the research. The iPhone's chip has no use limit; a PC's TPM counter was not verified. |

**No device we measured passes the test yet.** A rough estimate says that fewer than a quarter of phones have a suitable hardware key; that is not a measurement. All other devices work in cheque mode. The research is in `docs/research/BUILT-IN-CHIPS-OFFLINE.md` and the phone C measurement in `docs/measurements/`.

<details>
<summary><b>Technical depth and limits</b></summary>

- Each coin has a **one-use key in the chip** (`setMaxUsageCount(1)`), a **chain of origin back to the genesis**, binary splitting with change, and at most 128 live coins (`docs/COINS.md`, `src/coins.rs`).
- At each contact the whole list of spent receipts is exchanged on connection; during later offers only what the neighbour lacks, at most 4,096 entries (`docs/ARCHITECTURE.md` §4a). The simulated village measured: a payment with full origin is about 8,000 bytes, shortened about 1,270 bytes, a spend in binary about 700 bytes.
- **A software vault can be copied.** With a copy, two receivers can both accept offline; the lists only stop a third. Strong protection without internet needs a security chip, and even then it is hard to break, not impossible. A leaked attestation root of a manufacturer would let a software key pose as a chip (residual risk R1, `docs/ARCHITECTURE.md` §8b).
- Without a chip, only what has already reached a device by gossip counts. Two disconnected islands can both pay the same person until their lists meet (R3).

</details>

---

## 7. Share internet. Earn by relaying.

![Share internet, earn by relaying](whitepaper/img/08-relay.svg)

*Status: ✅ working: relaying with prices, the "direct only" option and an internet exit between real devices (Python node).*

A device with a good connection can share it with others, and it decides on what terms.

- **You set the price.** Anywhere from **free** to **1:1**, meaning credit for traffic and nothing more. Anything cheaper in between is yours to choose. The sender always sees your price before sending.
- **A «direct only» option.** If you prefer, you serve only the devices right next to you and carry no strangers' traffic.
- **Encrypted, hop by hop.** Each relay opens one layer of the onion and sees only the next step. Nobody on the way reads along.
- **An internet exit.** One device in the chain can be the exit that fetches pages from the ordinary internet and returns the answer, end-to-end encrypted. Like any exit, it sees the request it sends out into the open internet.

In plain words: you hold a connection and have someone nearby who needs it? You can share it, charge what you like, or simply give it away.

---

## 8. Over the phone line

![Over an ordinary phone call](whitepaper/img/09-phone.svg)

*Status: 🔧 in development. The sound modem is tested in simulation; it has not yet been measured on a real phone call. SMS packets and the VoIP bridge (local test server only) are 🔧 in development as well.*

Almost everyone has a phone plan with calls and SMS, even where there is no mobile data. BYTE can use that. **Data travels as sound in the voice channel of a normal call**, or as SMS. The modem uses many tones between 600 and 2,150 Hz, with strong error correction, so that the sound survives the voice codecs of a phone network.

### Honest speeds

A voice call is a narrow pipe. These are the numbers, and how we know them:

| | Robust line | Fast line | Data call |
|---|---|---|---|
| Speed | ≈ 50 bit/s (6 bytes/s) | ≈ 72 bit/s (9 bytes/s) | 9.6 kbit/s |
| Source | Modem documentation, simulated | Modem documentation, simulated | Classic data-call standard, **estimate**: only where the carrier still offers it |
| **A payment** (1.3 kB) | 3.4 min | 2.4 min | 1 s |
| **A message** (100 B) | 16 s | 11 s | 0.1 s |
| **A simple page** (38 kB) | 1.7 h | 70 min | 32 s |

- The times are **calculated** from measured sizes (a shortened payment is about 1,270 bytes, a Wikipedia article in reading mode is 38 kB) and the modem rates. The modem was simulated with several voice codecs (AMR-NB, GSM-FR, Opus) at a signal-to-noise ratio of 15 dB with timing drift: **0 of 24 frames were lost** in every codec and both speed levels.
- **SMS** carries 140 bytes. A payment takes about ten of them: emergency only.
- **The verdict:** payments and messages work on any line. **Simple pages need a data call**, or a faster path later in the chain.
- **Not yet shown:** a real call. On Android, an app alone cannot feed audio into a call without root; over Bluetooth hands-free (the computer poses as a car kit) it works without root, but this is not yet tested on a real call (`docs/PHONE-AUDIO-INJECTION.md`). That is why this stays 🔧 in development.

---

## 9. A village gets online

![A village gets online](whitepaper/img/10-village.svg)

*Status: ✅ working: direct payments, messages and local pages between neighbours (Python node); 🔧 in development: the phone connection and the price per visit.*

Lena lives in a village. Her phone plan has flat calls and SMS, but **no mobile data and no internet at home**.

1. She opens BYTE and **connects by an ordinary phone call** to a BYTE device in town that does have internet.
2. Through that device she is **on BYTE**: messages and simple pages reach her, slowly, and payments just work.
3. Meanwhile, **in the village, neighbours talk directly.** Payments, messages and local pages travel on the direct route and cost **nothing**.
4. The baker, the club, the school each publish their site. Whoever runs a page can **optionally set a price per visit**. Free stays the default.

One village connection changes what a whole village can do.

---

## 10. Everyone can publish a website

![Everyone can publish a website](whitepaper/img/11-websites.svg)

*Status: ✅ working: BYTE pages between test devices; 🔧 in development: a price per visit (the field exists, no test yet).*

You do not need a hosting company. **Write a page, publish it from your own device, and visitors reach it directly**, for free on the direct route. A BYTE page is offered under a name; the app shows the available pages as a simple list and addresses them by key, never by an IP address.

Whoever wants to can set **a price per visit**. Nothing is charged unless the owner chooses it, and the visitor sees the price first, just as with relaying.

---

## 10a. Go live. Earn from the first viewer.

*Status: ✅ working: sensor channels (location, battery, motion) and camera pictures between test devices and on real devices (14.12.2026); video with sound: up to 12 pictures a second plus Opus sound, PC to Ultrabook over Wi-Fi 9-10 pictures a second with the sound whole (1.1.2027, byte-mesh `docs/LIVE.md`); 💡 planned: a recorder.*

Anything your device produces over time can go live as a **named channel**: `hanspeter.byte/gps`, `hanspeter.byte/camera`. Whoever may watch **fetches** it from your device over BYTE and **pays you per byte** at the price you set: 0 = free, 100 % = one BYTE per byte, up to 500 %. The relays on the way earn as always. **No platform takes a cut, no ad deal, no minimum of a thousand followers: the first viewer already pays.** Nobody in between keeps a copy; a channel that is off is gone.

You decide per channel who may watch: anyone, or only your contacts. Location, camera and screen are off and contacts-only from the factory, and the app says plainly, before they go on, that viewers see where you are or what the camera sees, that a viewer can keep what it fetched, and that it is your choice.

Today this is sensor readings and live video with sound that adapts to the viewer's line: up to 12 pictures a second and Opus sound, a slow Bluetooth link gets a small picture every few seconds and says so. The pictures are single JPEGs (no codec between pictures yet), so 10 pictures a second need about 1-1.5 Mbit/s; the viewer plays 1-4 s behind the camera. A recorder is the next step; the payment model is the same: per byte, per viewer, to you.

---

## 11. Private by design

![Private by design](whitepaper/img/12-privacy.svg)

*Status: ✅ working: layered relaying, per-link encryption and key identity; 🔧 in development: the opt-in coverage map and live location in the app; 💡 planned: profile and being findable.*

BYTE is built to collect nothing in the first place. The guiding rule: **everyone knows only what they need to know.** Each station knows its predecessor and its next step, and never sender, receiver and content together.

**No account, no names.** Your identity is a public key. There is no phone number, no email and no sign-up. Your network key and your account key are kept apart.

**Who sees what.** Look at the matrix in the picture. The content is hidden from every relay. The first relay knows only which neighbour handed it the package; the last relay knows only where it passes it on. A relay in the middle knows neither. Nobody sees both ends, and nobody sees the whole route. A listener on the wire sees only an encrypted link between two devices.

Two honest notes. **Your direct neighbour sees your network address**, and where a link runs over the internet as a bridge, the device at the other end sees your IP address; that cannot be avoided when two devices talk to each other. **Your internet provider** sees that you exchange encrypted data with another device, but **not the content**. BYTE does not yet disguise its traffic as something else, so a provider may be able to tell that it is BYTE.

**What stays on your device.** Your secret keys never leave it. A 12-word recovery phrase is optional; it is meant for paper, not for the app. An account backup is encrypted and goes only to devices you choose. **The network keeps no account for you.**

**Your own choice, always off until you switch it on** *(🔧 in development: the map; 💡 planned: profile and search)*:

- show your area on the **coverage map** (GPS), so the spread of the network becomes visible,
- create a **profile**,
- be **findable** and **search for people** to write to them.

The map exists as code in the app and is untested end to end; a profile and people search do not exist yet. All of it is designed as opt-in from the start.

<details>
<summary><b>Technical depth: how anonymity is built</b> (with sources)</summary>

**Cryptography.** Signature **Ed25519**, key exchange **X25519**, authenticated encryption **ChaCha20-Poly1305**, hash **SHA-256**, key derivation **HKDF-SHA256**. There is no home-made cryptography. Signatures are checked with `verify_strict` (`src/crypto.rs`). The Python node uses the `cryptography` library with the same scheme (`byte-network/network/crypto.py`).

**Link.** Two neighbours set up an encrypted link with a three-message handshake in the SIGMA style, comparable to Noise XX: each side's identity travels encrypted, never in the clear. Each direction has its own key, and every frame carries a counter against replay (`src/link.rs`).

**Onion.** Every hop has its own envelope: a one-time X25519 key, a key derived with HKDF, ChaCha20-Poly1305. A layer contains the next hop, the agreed price, the price onward and the billed bytes. **A relay sees** its predecessor, its next hop, the price and the size. **It does not see** the sender, the destination or the content (`src/relay.rs`; `docs/ARCHITECTURE.md` §6).

**Padded billing.** The billed byte count is randomly raised by 0 to 3 × 121 bytes above the real size. Otherwise the first hop would recognise the sender by the size (stress test finding S5).

**Identity.** An Ed25519 public key (`src/crypto.rs`). The 12-word account module (`module/account`) derives keys from a BIP39 phrase (128 bits plus checksum) by HKDF; the backup contains the wallet state, **not the keys**, and is encrypted with ChaCha20-Poly1305 under a key derived from the phrase. The phrase is not meant to live on the phone (`docs/RECOVERY.md`).

**Statistics.** Off by default. A report contains only power-of-two buckets, no key, no address, no neighbour; the location is optional and only a one-degree grid cell (about 100 km). Only the hook is built; sending is later (`src/stats.rs`).

**Honest open points.**

- **Packet sizes are not yet padded to fixed sizes**, so size can reveal the position in a route. Relays that cooperate could match traffic by timing and size (`docs/ARCHITECTURE.md` §6, §9).
- The lists of redeemed receipts carry account pseudonyms and amounts; they are shared between nodes.
- The same 12 words give the same keys in every network, which makes accounts linkable across networks. No secret is wiped from memory yet (`zeroize` is missing).
- In the Python node, the key file is stored unencrypted with owner-only permissions, and an unbounded local event log exists.
- The stress test found that route choice could pick the direct route in every profile, which weakens anonymity; the fix was proposed, and whether it has been applied is **not verified**.
- **No independent audit yet.**

</details>

---

## 12. Devices and paths

![Devices and paths](whitepaper/img/13-devices.svg)

*Status: see the level of every row.*

BYTE is a protocol. **Devices and paths are only plug-ins.** A new transport path docks onto the existing protocol without changing it: Wi-Fi, Bluetooth, a phone call, a radio. That is why more paths can be added quickly. This is a design rule of the architecture (`docs/ARCHITECTURE.md`, `src/transport.rs`).

| | Level | Evidence |
|---|---|---|
| PC, the laptop, Android phone (phone C), phone D | ✅ working | Real chains PC → the laptop → phone C (Wi-Fi, Bluetooth-PAN): 82.9 ms. Chat PC → phone C (USB) → the laptop: 85.2 ms. PC → the laptop → phone D through a tunnel: 279.2 ms. Same checksum at both ends. |
| Wi-Fi/LAN, Bluetooth-PAN, USB, tunnel | ✅ working | As above. Measured: Bluetooth-PAN 0.5 to 1.5 Mbit/s, Wi-Fi 7 to 50 Mbit/s; a Wikipedia article in reading mode (38 kB) in 237 ms; a gift over two hops in 31 ms. |
| Sound (audible modem) | ✅ working | Five device pairs, byte-exact (the laptop to phone C, phone C to the laptop, PC speakers to the laptop, the laptop to PC, PC speakers to phone C). Not working: phone C to PC, phone D phone D, ME6S speaker. |
| ESP32 collector over USB | ✅ working | 15 of 15 checks on a real ESP32. |
| QR | 🔧 in development | Works as file transfer in a test; no camera loop on a real device yet. |
| Phone call modem, SMS, VoIP bridge | 🔧 in development | See chapter 8. |
| ESP32 relay firmware | 🔧 in development | Compiled, never flashed. |
| BLE, NFC, Wi-Fi Direct, USSD, LoRa/radio, satellite, TV, ultrasound over the air | 🔧 in development | Drivers against mock back ends; the simulator values are not measurements. |
| iPhone and macOS | 🔧 in development | Built on CI (simulator); no real device. |

### Internet of Things

Small devices without a security chip (ESP32, router, sensor, vending machine) can act as **collectors**: they accept receipts, show and keep them, and hand them in later to the vault of their owner. They cannot spend. Spending, signing and protection against double spending need a device with a security chip. ✅ working: the collector rule and the ESP32 collector over USB. 🔧 in development or 💡 planned: a real chip, wireless links for small devices, inaudible sound, data hidden in voice. Details: [Internet of Things](IOT.md).

---

## 13. Ultra-fast, too

![Ultra-fast, too](whitepaper/img/14-backbone.svg)

*Status: ✅ working: route choice by price and speed (Python node); 💡 planned: laser and radio links.*

BYTE is not only a network for emergencies. **Where devices are joined by strong links, BYTE can be very fast.** Strong Wi-Fi, directional radio or laser links (free-space optics) between houses and between cities give those devices extremely fast internet among themselves. Villages hang on to such a backbone.

**The network always chooses the fastest, shortest line.** The picture shows the principle: several possible routes between cities, and the one that is best wins the traffic. That is also what rewards the people who build a good link.

What exists: route choice that scores routes by price and expected duration, with the profile *Fast* sorting by duration first (Python node, `route_selection.py`). What does not exist: the laser and radio hardware and an automatic search across the whole network in the Rust core. Those are 💡 **planned**.

---

## 14. Everything is possible on BYTE

![Everything is possible on BYTE](whitepaper/img/15-possibilities.svg)

*Status: ✅ working: payments, messages, web pages and internet sharing in the Python node on real devices; 🔧 in development: the phone line, radio paths and the coverage map; 💡 planned: profiles and finding people.*

BYTE is a base layer, not a single app. Payments, messages, web pages and internet sharing run in the Python node on real devices. The phone line, radio paths and a coverage map are in development. Profiles and finding people are planned. Because the protocol stays the same, new uses can be added without changing the network.

---

## 15. Where BYTE helps

![Where BYTE helps](whitepaper/img/16-uses.svg)

💡 **planned** *(situations BYTE is designed for; none is a shipped product)*

- **Dead zones.** Mountain huts, ferries, remote roads: the devices around you extend each other's reach.
- **Disasters.** When the towers fail, phones can still pass on messages and credit by hand and by radio, and sync later.
- **Poorer regions.** Where mobile data is costly or patchy, neighbours can pool a connection and resell it at a price they set.
- **Censorship and shutdowns.** The demand is real: the offline chat app Bitchat had 48,781 downloads in Nepal on 8 September 2025, up from about 3,344 a week earlier, during a social-media ban ([Forklog](https://forklog.com/en/bitchat-kept-communication-flowing-during-protests-in-indonesia-and-nepal/)). BYTE adds payment and internet sharing to that idea.
- **Festivals.** Thousands of phones in one overloaded cell: the crowd carries itself.

---

## 16. BYTE compared

![BYTE compared](whitepaper/img/17-compare.svg)

*The BYTE row describes a private prototype, not a shipped product; the level of each BYTE feature is listed in the [README](../README.md#status-of-every-feature).*

Facts are from public sources, checked on 10 December 2026 (search results, not a full-text review). Details are in [`MARKETING.md`](MARKETING.md).

| | BYTE (prototype) | Helium | Mysterium | Meshtastic | Bridgefy / Bitchat | Nano / IOTA |
|---|---|---|---|---|---|---|
| Share internet | yes (design) | yes, with own hotspots | VPN bandwidth | no | no | no |
| Pay with no network | yes, strongest with a chip (design) | no | no | no | no | not shown in sources |
| Extra hardware | none required | hotspot | none | LoRa radio | none | none |
| Mining / staking | no mining; staking by confirmers (20 % of the round reward), no sale | proof-based rewards, token | node operators stake | none | none | none |
| Known weakness | prototype only; chip limits | needs hardware | staking | needs radio, text only | Bridgefy: published security flaws | payment only |

Sources: [Helium reports](https://blockworks.com/api/investor-report/helium-token-holder-report-q3-2026/pdf), [Mysterium FAQ](https://docs.mysterium.network/faq), [Meshtastic](https://meshtastic.org/docs/introduction/), [Bridgefy research (USENIX 2022)](https://www.usenix.org/conference/usenixsecurity22/presentation/albrecht), [IOTA offline paper](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC8963029/), [Nano FAQ](https://github.com/qwahzi/nanofaq).

---

## 17. Security

![Security, tested hard](whitepaper/img/18-security.svg)

*Status: ✅ working: tests and fuzzing in the repository; 💡 planned: an independent audit.*

The core was **attacked on purpose** in a dedicated stress-test round on 10 December 2026. Every gap was first proved with a test that failed, then fixed, then the test turned green (`docs/ARCHITECTURE.md` §8b).

- **130 tests** in the repository (30 in the core source, 73 in the integration tests, 27 in the account module), all passing on 2026-12-10. In addition there is **fuzzing** with random bytes, mutated messages, raw frames and random runs that check that the total amount of credit never changes.
- **10 gaps found and closed** in the last round: for example a signature that was valid under a weak key for any message, a payment to yourself that credited a device without chip, floods of fake offers and fake spends that grew without limit, and a cancelled payment that was lost.
- **Double spending** is prevented by the chip's one-use key. Without a chip it is detected when lists meet, not before.
- **Residual risks, written down openly and pinned by tests:** (R1) with a leaked chip-attestation root, a software key can pose as a chip; (R3) without a chip, someone can pay two receivers before their lists meet; (R4) a relay can collect payment without relaying, because there is no delivery proof yet.
- The Python node app was stress-tested as well: 34 attacks, 13 findings. Fixes were proposed; that they are applied is **not verified**.

**Not yet independently audited.** We say this as often as we need to: BYTE has not been audited by a third party, and we never claim it is safer than any other system.

---

## 18. Where we stand, and where it goes

| Stage | Goal | Level |
|---|---|---|
| 0 | Protocol core, simulation, tests | ✅ working |
| 1 | Real transport over the internet; first Android test app pairing two real devices | 🔧 in development |
| 2 | Bluetooth / Wi-Fi local transport; relaying with prices between real devices | 🔧 in development |
| 3 | Apps for Windows, macOS/Linux, Android, iPhone; chip check on devices | 🔧 in development |
| 4 | Independent security audit; public release | 💡 planned |
| 5 | Dedicated relay hardware (router, ESP32 class), legal review before any distribution of credit | 💡 planned |

Dates are not promised. The repository is private while the prototype matures.

---

![Join with the phone you already have](whitepaper/img/01-join.svg)

**Not online. On BYTE.**

*Install the app. Be on BYTE. The new online – decentralized.*

*What Bitcoin did for money, BYTE does for the internet.*
