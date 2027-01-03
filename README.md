<p align="center">
  <img src="docs/images/hero.png" alt="BYTE: a decentralized internet built from the devices people already own. Network launch 3 January 2027." width="100%">
</p>

<h3 align="center">Bitcoin freed money. BYTE frees data.</h3>
<p align="center">The decentralized internet: devices connect directly, relay for each other and pay byte for byte in the network's own cryptocurrency.<br>Chat, browse, publish, own your data and earn by relaying. No provider in the middle, no centre to switch off, and Bitcoin gets its privacy back. <i>Not online. On BYTE.</i></p>

<p align="center">
  <img alt="Network launch: 3 January 2027" src="https://img.shields.io/badge/Network_launch-3_January_2027-4FE3B0?style=for-the-badge&labelColor=101633">
  <img alt="Fair launch, no premine" src="https://img.shields.io/badge/launch-fair%2C_no_premine-5B7CFA?style=for-the-badge&labelColor=101633">
  <img alt="Rust and Python" src="https://img.shields.io/badge/code-Rust_%2B_Python-A9B8FF?style=for-the-badge&labelColor=101633">
  <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-5B7CFA?style=for-the-badge&labelColor=101633">
  <a href="https://byte-protocol.github.io"><img alt="Website: byte-protocol.github.io" src="https://img.shields.io/badge/website-byte--protocol.github.io-4FE3B0?style=for-the-badge&labelColor=101633"></a>
</p>

> **Network launch: 3 January 2027.** Everyone starts at the same moment: the network key and the genesis are published at the start, nothing before, no head start for anyone. The code is open; read it, test it and build it today.
>
> **Beta versions:** every version that runs on the maintainers' devices is published here as a signed release marked beta (APK, desktop builds, `byte-update.json`). In the app, Settings › Updates › Advanced › Sources has one switch, **Receive beta versions**: off takes the finished releases from the launch on, on takes every beta as soon as it is out. Both run on the one main network. The code is pushed once a day from the publication machine; only tested states, never half-finished work.

<table align="center"><tr>
<td align="center" width="33%"><a href="https://github.com/byte-protocol/byte"><img src="docs/images/tiles/tile-receipt.png" width="64" alt=""><br><b>byte</b> · you are here</a><br><sub>What BYTE is: whitepaper, network rules, launch guides, Rust core</sub></td>
<td align="center" width="33%"><a href="https://github.com/byte-protocol/byte-mesh"><img src="docs/images/tiles/tile-relay.png" width="64" alt=""><br><b>byte-mesh</b></a><br><sub>The node: links, relays, receipts, rounds (Python)</sub></td>
<td align="center" width="33%"><a href="https://github.com/byte-protocol/byte-app"><img src="docs/images/tiles/tile-device.png" width="64" alt=""><br><b>byte-app</b></a><br><sub>The app: Android, Windows, Linux, macOS, iPhone</sub></td>
</tr></table>

<p align="center">
 <a href="#what-is-byte">What is BYTE?</a> ·
 <a href="#why-byte-bitcoin-for-data">Why BYTE</a> ·
 <a href="#what-you-can-do-today">What you can do today</a> ·
 <a href="#screenshots">Screenshots</a> ·
 <a href="#quick-start">Quick start</a> ·
 <a href="#how-it-works">How it works</a> ·
 <a href="#tokenomics">Tokenomics</a> ·
 <a href="#privacy-and-security">Privacy and security</a> ·
 <a href="#status">Status</a> ·
 <a href="#roadmap">Roadmap</a> ·
 <a href="#faq">FAQ</a> ·
 <a href="#contributing">Contributing</a> ·
 <a href="docs/WHITEPAPER.md">Whitepaper</a>
</p>

## What is BYTE?

**BYTE is the decentralized internet: a network built from the devices people already own, with its own cryptocurrency that pays for every byte carried.** Phones, laptops and routers connect directly over Wi-Fi, hotspot, Bluetooth, cable, sound or a tunnel, carry traffic for each other in onion layers and settle it between themselves, byte for byte. There is no provider in the middle and no centre that can be switched off.

Mesh apps can chat without a network but cannot pay anyone for relaying. Payment networks need a connection. Sharing a hotspot is a favour you cannot settle. BYTE closes all three gaps at once: every device can **relay** traffic for others at a price its owner chooses, **pay and get paid** directly from device to device with no internet at all, and **stay private**, because relayed traffic is onion-encrypted hop by hop.

*Words we use:* **online** means the ordinary internet; **on BYTE** means connected to the BYTE network. Hence the slogan: *Not online. On BYTE.*

## Why BYTE: Bitcoin for data

**Today the flow of data is centralized.** Every byte you send passes through masts, internet providers, cables and backbones that a handful of operators own, and what they own can be directed: filtered, recorded, priced, slowed, switched off. Your connection is a permission.

**Bitcoin showed the way out.** It took the bank out of a payment: money moves from person to person, with no institution in between to approve it, and nobody can switch it off. **BYTE applies the same idea to data.** It takes the provider out of the connection: data moves from device to device, carried and paid for by the devices themselves.

**Then the internet took Bitcoin's privacy back.** Bitcoin took banks and politics out of sending money, but it runs on a network that is centrally controlled, and so the places where people met to trade it peer to peer were pushed out one by one: LocalBitcoins, once the largest meeting place for buying bitcoin in person, had to introduce identity checks in 2019 and shut down in 2023. Today almost every purchase and sale passes through a platform that watches, records and decides. The money is free; the road to it is not.

**BYTE frees data and gives Bitcoin its privacy back.** BYTE builds the decentralized internet the money was missing. Whoever is on BYTE can host a site on their own device under their own name, meet peer to peer and publish without a platform in between. On a free internet Bitcoin is free and private again: *private bitcoin*, because the network around it is private too. Everyone follows the laws of the place they live in; BYTE changes who controls the road, not the rules of the destination.

**You own your data.** Full control, steplessly: from fully anonymous, sharing nothing, to fully public when you want to be found. Your address is a key, your name is a word you choose, the anonymity setting decides how many relays hide you (✅). Field by field you decide who sees your profile (only you, contacts, everyone free, or everyone for BYTE) and earn from every paid look (✅, [`docs/PROFILE-FIELDS.md`](docs/PROFILE-FIELDS.md)).

**The receiver gets it all; a relay gets only its fee.** Every flow of data on BYTE is a fair exchange: whoever serves you gets 100 % of the price, and every relay on the way gets only its fee on top, a small share of what it carries, 1 % by default. A site of 100 MB at the host's price of one BYTE per byte costs 101 MB of BYTE over one relay: 100 MB to the host, 1 MB to the relay. A payment of 1000 BYTE over one relay costs 1010: 1000 to the receiver, 10 to the relay. Relays set their fee, from free upwards, and the price is shown before anything is sent. The unit is the service: one BYTE pays for one byte served. No plan, no subscription, no data cap, no middleman's margin.

**Already today** you can chat, call, browse the web through another device's connection, publish a web site under your own name, go live, host sandboxed programs and pay, all from one app with one balance ([What you can do today](#what-you-can-do-today)). Everything that is data belongs on BYTE.

**On top of it, the owner of the data decides who pays:** free (the default, ✅ working), visitors pay (✅ live channels per byte, 🔧 a price per visit for sites), or visitors get paid, the owner paying every reader who opens it, advertising without an ad network (💡 planned, not built). The relays in the middle earn on the data stream in every case.

**Censorship-resistant by design.** No owner, no operator, no central switch: the network is the devices of the people who use it, and it keeps running on whatever way is there, with or without the internet. BYTE stands for the freedom to connect and to publish; every participant follows the laws of the place they live in, and the network simply has no single point from which it could be shut down.

**Issued like Bitcoin, spent like data.** The unit is called **BYTE** too: one BYTE pays for one byte of relayed data at the standard wage. New BYTE enter circulation only as a **round reward** to the devices that relay and to the accounts that stake, with an issuance that halves (32 EB, 16 EB, 8 EB a round) until exactly 1 YB exists after 17 months and then stays at 1 EB a round for ever (no upper bound since 0.133). No founder share, no sale, no premine ([Tokenomics](#tokenomics)).

## Fees flow back to the network

**When somebody buys something, everybody else earns with it.** A name on BYTE (`@word`, which is also the web address `word.byte`) costs a fee. Nobody keeps that fee: not a company, not a founder, not a foundation. It is paid to an account that has no key, and the first round after the purchase is confirmed shares it out to everyone who runs BYTE in that round.

<p align="center"><img src="docs/images/fees-flow-back.svg" alt="Fees flow back to the network: somebody buys a name, the fee goes to nobody, the next round shares it out to the relays and stakers who run BYTE" width="100%"></p>

| What you pay | Where it goes | Level |
|---|---|---|
| **Name fee** (choosing or renewing an own name) | **to everyone who works in the next round**: 80 % to the relays by the data they carried for others in that round, 20 % to the stakers by their stake; a round in which nobody relayed gives it all to the stakers, a round without stake all to the relays | ✅ working (byte-mesh `mesh/names.py`, `mesh/reward.py`: back to the network since 0.71, by work since 0.133) |
| Relay wage | straight to the relay that carried your data | ✅ |
| Price of a contact request | straight to the person you write to | ✅ |
| Visitor price | straight to the owner of the site or live channel | ✅ live channels · 🔧 sites |
| Payment | no network fee at all | ✅ |

Today the name fee is the only fee that goes back to the whole network; every other price goes to whoever did the work. The app shows it: in History and Earnings every round reward is split into *New BYTE* and *From network fees*, the Explorer lists each round's fee pot and the names it came from, and the name page says «Your fee is shared with everyone who runs BYTE in the next round». Rule and evidence: byte-mesh [`docs/REWARD.md`](https://github.com/byte-protocol/byte-mesh/blob/main/docs/REWARD.md#fees-flow-back-to-the-network), [`docs/NAMES.md`](docs/NAMES.md#fees-flow-back-to-the-network).

## What you can do today

One app, no account, no phone number, no server of your own.

| You want to … | With BYTE | Level |
|---|---|---|
| **Chat anonymously** | Your address is a key. Messages are end-to-end encrypted and wait on the way when the other device is off. Relays carry them without reading them. Only your contacts can write to you; a stranger can only send a contact request, and that costs the price you set. | ✅ |
| **Call** | Voice calls between contacts over Wi-Fi, hotspot or Bluetooth, also without internet, end-to-end encrypted. | ✅ test audio |
| **Use the internet privately, like a VPN** | *Internet over BYTE*: your pages go encrypted through another BYTE device that shares its internet (a *gateway*). Websites see the gateway's address, never yours. You pay the gateway in BYTE. Search with DuckDuckGo or Bing the same way; pages arrive as the whole page (pictures and style sealed inside, no scripts), «Reader» is one tap away. Relays are drawn at random from the whole network, each device at most once. | ✅ real devices |
| **Earn by relaying** | *Relay for others*: one switch, one wage slider. Your device passes on encrypted data of others and gets paid per byte; the page shows your own margin, net of what you pass on to the next hop (0.97). Devices with a verified security chip also take part in the round reward: a PC with a TPM, or a phone whose key attestation shows a locked boot loader. | ✅ fees · ✅ round reward on PCs and phones |
| **Put a web site online** | Build the site anywhere, pick the finished folder or ZIP in *Browse › Publish*, give it a name: it is online in the BYTE network as `yourname.byte`, served from your device. No web host, no server, no domain registrar. | ✅ |
| **Go live and earn per viewer** | Location, battery, motion, camera or screen (with sound if you want) as a live channel of your device. Whoever may watch fetches it from you and pays per byte at your price. | ✅ video with sound |
| **Run a small program** | A sandboxed WebAssembly program under your name answers forms and JSON requests from the network, paid per byte like a site. | ✅ on the owner's PC |
| **Pay offline** | Hand BYTE over in a market, a train or a field with no coverage. Instantly valid with a hardware chip; otherwise valid after the recipient's next online check. | ✅ chip on PC · ✅ without a chip: valid after the next online check · 💡 chip on phones |
| **Connect your whole home** | PCs, phones, laptops and small boards form one network without a router: Wi-Fi, hotspot, Bluetooth, cable. BYTE picks the way itself. An ESP32 board can link two devices with no router in between; sound and long-range radio are still being built. | ✅ Wi-Fi, hotspot chain, Bluetooth, cable, ESP32 bridge · 🔧 sound, LoRa radio |

<p align="center">
 <a href="docs/WHITEPAPER.md"><img src="docs/whitepaper/img/01-join.svg" alt="Join without any investment, with the phone you already have: open the app, switch it on, be on BYTE" width="100%"></a>
</p>

## Screenshots

The app (repository [`byte-app`](https://github.com/byte-protocol/byte-app)) on a phone and on the desktop:

<p align="center">
<img src="https://raw.githubusercontent.com/byte-protocol/byte-app/main/docs/images/phone-setup.png" width="19%" alt="Welcome"> <img src="https://raw.githubusercontent.com/byte-protocol/byte-app/main/docs/images/phone-start.png" width="19%" alt="Wallet"> <img src="https://raw.githubusercontent.com/byte-protocol/byte-app/main/docs/images/phone-send.png" width="19%" alt="Send"> <img src="https://raw.githubusercontent.com/byte-protocol/byte-app/main/docs/images/phone-receive.png" width="19%" alt="Receive"> <img src="https://raw.githubusercontent.com/byte-protocol/byte-app/main/docs/images/phone-chat.png" width="19%" alt="Chat">
</p>
<p align="center"><img src="https://raw.githubusercontent.com/byte-protocol/byte-app/main/docs/images/desktop-start.png" width="82%" alt="Desktop: wallet"></p>
<p align="center"><sub>Demo data. Dark and light follow the system setting. Round icons instead of text: Send, Receive, Relay.</sub></p>

## Quick start

Starting on 3 January 2027 (18:15:05 UTC)? Read [`docs/JOIN.md`](docs/JOIN.md) first. All guides: [`docs/NETWORK-RULES.md`](docs/NETWORK-RULES.md) (every rule in one place), [`docs/GENESIS-PROCEDURE.md`](docs/GENESIS-PROCEDURE.md) (how everybody starts at once, fairly), [`docs/BUILD-FROM-SOURCE.md`](docs/BUILD-FROM-SOURCE.md), [`docs/NODE-OPERATION.md`](docs/NODE-OPERATION.md) (desktop, Android, Linux/VPS, ESP32 secure element) and [`docs/FAQ.md`](docs/FAQ.md).

BYTE is three repositories that belong together:

| Repository | What it is | Language |
|---|---|---|
| **`byte`** (this one) | Protocol core (receipts, vault, reconciliation, simulation), whitepaper, architecture, security and tokenomics documents | Rust, docs |
| **`byte-mesh`** | The node: links, relaying, pricing, ledger, confirmers, round reward, names, chat, calls, hosting, gateway. **The reference implementation today.** | Python |
| **`byte-app`** | One shared user interface with thin shells for Android, Windows, Linux, macOS and iPhone | JS, Rust, Java |

### Run the tests of the Rust core

Requires Rust (stable).

```
cargo test
cargo run --bin byte-sim
```

`byte-sim` shows five nodes and a router without a chip: Alice pays Bob while Bob is offline; the receipt waits; Bob comes online and the payment is accepted. Set `BYTE_LOG=1` to print each node's protocol.

### Run a node

```
cd byte-mesh
python -m pip install -r requirements.txt
python -m unittest discover -s tests # the whole suite
python -m mesh.node --help # start a node
```

Setup notes and what each dependency is for: byte-mesh `docs/SETUP.md`. The app interface of the node listens on `127.0.0.1:8480` with a token ([`byte-mesh/docs/INTERFACE.md`](../byte-mesh/docs/INTERFACE.md)).

### Build the app

See [`byte-app/README.md`](../byte-app/README.md): one command builds Windows, Linux (x86_64 and armv7) and Android from one frozen commit; the version name is one number for every platform (`APP_VERSION_NAME` in byte-mesh `mesh/update.py`), the history is in [`byte-app/CHANGELOG.md`](../byte-app/CHANGELOG.md).

## How it works

```mermaid
flowchart LR
 A["Phone<br/>needs internet"] -- "encrypted, price known first" --> B["Laptop<br/>relays for free"]
 B -- "encrypted" --> C["Router<br/>relays, wage 105 %"]
 C -- "exit" --> N(("Internet"))
 A -. "no network at all:<br/>Bluetooth / Wi-Fi / QR" .-> D["Friend's phone<br/>receives BYTE"]
```

| Step | What happens |
|---|---|
| **Discover** | Devices nearby (Wi-Fi, hotspot, Bluetooth, sound, cable, QR) announce what they offer and at what price. |
| **Connect** | A short handshake sets up an encrypted link between neighbours (SIGMA-style, ChaCha20-Poly1305, replay protection). |
| **Relay** | Traffic travels in onion layers. Each hop asks its wage per byte (0 = free, 100 % = one BYTE per byte, up to 500 %); the sender sees the price before sending; the cheapest route over relays nearby wins. Three relays by default make a connection anonymous. |
| **Settle** | BYTE moves as signed, numbered receipts. A payment is **Secure** when confirmers with a stake certified it, or when it came from a verified hardware chip; everything else is an **Offline payment**, shown apart, confirmed at the next online check. |
| **Sync** | Devices swap lists of redeemed receipts whenever they meet (gossip); two receipts with one number are a fraud proof that blocks the key everywhere. |

### The whole of BYTE in one picture

Five steps, the same on every device: link, relay, receipt, round, reward. Every number in it is the rule of the node.

<p align="center">
  <a href="docs/OVERVIEW.md"><img src="docs/how-it-works.png" alt="How BYTE works in five steps: devices link over Wi-Fi, hotspot, Bluetooth, cable or sound; traffic travels in onion layers and each relay asks its wage per byte; a payment is a signed numbered receipt; every 1000 seconds a round is certified by two thirds of the chip places; the round reward goes 80 % to relaying chip places and 20 % to stakers, halving to exactly 1 YB, then 1 EB a round" width="100%"></a>
</p>

The detailed picture with every rule (round reward, fees, stakers, control channel) and its text version: [`docs/OVERVIEW.md`](docs/OVERVIEW.md), [`docs/byte-overview.svg`](docs/byte-overview.svg).

### Four core layers, services above

The core is four layers: **keys** (identity = account key from 12 words; device keys), **link** (encrypted neighbour connection, the ways are drivers), **relay + price** (onion relaying, one price rule, invoices), **ledger** (the BYTE: receipts, coverage, fraud proofs, confirmers with a stake, round reward). Chat, calls, names, hosting, live channels, programs, search and the internet gateway are services above the core and never needed to pay. One picture and the structure test: [`docs/LAYERS.md`](docs/LAYERS.md).

<p align="center">
 <a href="docs/LAYERS.md"><img src="docs/layers.png" alt="The four core layers of BYTE: keys, link, relay with price, ledger; services such as chat, names, hosting and the gateway sit above the core" width="80%"></a>
</p>

## Tokenomics

BYTE is issued like Bitcoin and spent like data. The rule is the same on every node; nobody holds a key to it. How BYTE flows, as one picture: [`docs/byte-overview-flow.svg`](docs/byte-overview-flow.svg) ([`docs/OVERVIEW.md`](docs/OVERVIEW.md)). Details and the attack tables: [`docs/START-RULE.md`](docs/START-RULE.md), byte-mesh [`docs/REWARD.md`](../byte-mesh/docs/REWARD.md), [`docs/GENESIS-DISTRIBUTION.md`](docs/GENESIS-DISTRIBUTION.md).

| | Rule |
|---|---|
| **Supply** | **No upper bound** since 0.133 (tag «supply:halving:32EB/20000/1YB/1EB/1000s», every block since 0.133): exactly **1 YB** is minted in the first 17.1 months, then 1 EB a round for ever (31.5 ZB a year); `max_supply` is `null`. Blocks of 0.125–0.131: cap 1.585 ZB; 0.122–0.124: 6.338 ZB; networks made before 0.122: 21 YB. Circulation starts at **0**: the genesis block allocates nothing to anyone. |
| **Issuance** | Every **1000-second round** mints a reward by the **fine halving to 1 YB, then a constant tail**: a round of 1000 s pays **32 EB**, then **16 EB**, then **8 EB** (an era is 2×10⁷ s = 20,000 rounds, 231 days, every halving exact) until exactly **1 YB** is minted (after 45,000 rounds = 17.1 months), then **1 EB a round for ever** (31.5 ZB a year, about 3 % of the circulation a year, falling slowly), never 0, **no upper bound**. Halving eras: 32 EB for rounds 0–19,999, 16 EB for 20,000–39,999, 8 EB for 40,000–44,999, then 1 EB from round 45,000. Circulation: 0.64 YB after 7.6 months, 0.82 YB after 1 year, exactly 1 YB after 17.1 months, 1.02 YB after 2 years, 1.11 YB after 5, 1.27 YB after 10, 1.59 YB after 20, 1.90 YB after 30; growth a year 3.1 % in year 2, 2.5 % in year 10, 1.7 % in year 30 (the share falls slowly, never to 0); peak 32 EB per 1000 s = 32 PB/s. Blocks of 0.125–0.131: 2^80 units ≈ 12.09 PB per round of 600 s, halved every 65,536 rounds, 1.585 ZB. Blocks of 0.122–0.124: 2^82 units ≈ 48 PB per round, 6.338 ZB. Networks made before 0.122: 50 EB per round, halved every 210,000 rounds, exactly 21 YB. Graphic: [`docs/issuance-halving-rule.png`](docs/issuance-halving-rule.png). |
| **Who receives it** | **20 %** to stakers in proportion to their stake, **80 %** to relays (exact integer split). Since 0.133 the relay share follows the **receipted traffic** (tag `pay:traffic`): a chip place is paid in proportion to the forwarding other places paid it for in that round, and a round without traffic splits equally among the chip places. A device without a verified chip relays and pays like everybody but takes no share of the pot. The place lot no longer pays anything; it only decides who may forward (route choice). See [`docs/NETWORK-RULES.md`](docs/NETWORK-RULES.md). |
| **Fees** | A fee with a natural receiver goes to that receiver (a contact request pays the person asked). Fees without one (today: choosing or renewing a name) flow back to the whole network ([Fees flow back to the network](#fees-flow-back-to-the-network)), paid **apart from the issuance, by work** (tag `fees:work`, since 0.133): 80 % to the relays by receipted work, 20 % to the stakers by stake, all to the stakers when a round had no work. The apps show issuance and fees separately. Fees are redistribution, not new coins. |
| **Price of relaying** | Each relay sets its own wage: 0 % = free, 100 % = one BYTE per byte, up to 500 %. Direct connections are free. Sharing internet (gateway) is never free. |
| **Units** | Ledger and receipts count whole units, **1 BYTE = 10⁸ units** (eight decimals like Bitcoin, rule tag `units:8` in every block since 0.122; older networks: 1 BYTE = 100 units). The apps show amounts in byte units: B, kB, MB, GB, TB, PB, EB, ZB, YB. Smallest receipt: 1 BYTE. |
| **Staking** | Lock BYTE in the wallet to become a confirmer; several stakes side by side, each unlocks alone after 21 days. A double vote loses the stake. |
| **Names** | Everybody gets a random name for free, and it never expires. Choosing an own name costs the daily wage of one verified relay place times a number of days by length (6+ characters = 1 day, 4-5 = 1 month, 1-3 = 1 year), valid one year from payment, claimed with commit-reveal so nobody can front-run it. The fee is shared with everyone who runs BYTE in the next round. |
| **No special cases** | No founder share, no premine, no sale, no airdrop, no faucet, no caps per account, no special accounts, no privileged keys. |

**Honest limits (as of 24 December 2026):** every round is certified by two thirds of its chip places (byte-mesh `docs/REWARD.md` §19); a round nobody certifies before the next stake checkpoint is lost for good (§22), so a network with only two or three chip places loses rounds at every outage. The relay share follows the bytes a chip place really carried for others (`pay:traffic`, since 0.133); a round without traffic splits equally. The stake committee of the rehearsal network has no liveness rule: a lost device with more than a third of the stake stops every certificate (§24); networks cut since 0.112 carry «stake:live», where a stake counts only while its device renews it (6 h). A PC's chip place needs its key enrolled by hand; phones get theirs from the key attestation by themselves. Since 0.112 every device shows the words of its account (24 words = the key itself; 12 words of a desktop profile restore too); a phone whose words were never written down is still a lost wallet. The release check of 24 December 2026 lists everything open ([`docs/START-RULE.md`](docs/START-RULE.md) «Open before the start», byte-mesh `docs/REWARD.md` §24); none is hidden.

## Privacy and security

- **Your address never reaches a website.** The app's browser never uses your own connection for web pages; they come through a gateway. Being a gateway shows *your* address, like an open Wi-Fi; it is on from the factory since 0.84 (maintainer's decision of 21 December 2026) and one switch turns it off. The gateway you use sees the page and your search words in plain text (it fetches them for you); the relays in between see nothing.
- **Relays see sizes and timing, not content.** With three independent relays (the default) no relay knows both ends and the app shows «Anonymous». Your own devices talk directly.
- **Device names are anonymous.** Other devices see a generated name like `BYTE-Fern2A`, never your computer name, phone model or MAC address.
- **No list of people nearby.** Friends come by QR code, invitation link or `@name`. Add contact finds only the exact name.
- **The credit is protected by proven building blocks**, not by a blockchain: signed numbered receipts, fraud proofs, witnesses, confirmers with a stake, keys encrypted at rest, and two visible payment classes. Details: [`docs/CURRENCY-SECURITY.md`](docs/CURRENCY-SECURITY.md), byte-mesh [`docs/NOTARY.md`](../byte-mesh/docs/NOTARY.md), [`docs/PRIVACY.md`](../byte-mesh/docs/PRIVACY.md).
- **Honest limit:** a double spend made offline without a chip is detected afterwards, not prevented in the moment. There is **no independent audit yet** ([`docs/SECURITY_REVIEW.md`](docs/SECURITY_REVIEW.md), [`docs/AUDIT-SCOPE.md`](docs/AUDIT-SCOPE.md)).

## Status

Every function carries exactly one level, and nothing is called working without evidence:

| Level | Meaning |
|---|---|
| ✅ **working** | Really tested: on real devices, or by real tests that pass. |
| 🔧 **in development** | Code exists or was started, but it is not tested end to end. |
| 💡 **planned** | An idea only. No code yet. |

The full table, feature by feature with its evidence, is in [`docs/STATUS.md`](docs/STATUS.md). Capacity measurements and what limits them today: [`docs/capacity/CAPACITY.md`](docs/capacity/CAPACITY.md). How BYTE compares with Helium, Mysterium, Meshtastic, Bridgefy and others: [`docs/COMPARISON.md`](docs/COMPARISON.md).

## Roadmap

| Stage | Goal | Level |
|---|---|---|
| 0 | Protocol core, simulation, tests | ✅ |
| 1 | Node on real devices: relaying with prices, chat, calls, hosting, gateway | ✅ |
| 2 | Ledger with confirmers, round reward, fair genesis, one identity for everything | ✅ built · round certificates and the relay share by bytes carried run in the live network |
| 3 | Apps for Windows, Linux, Android from one code base; updates over BYTE without a release key, no key in the code, reproducible builds anybody can confirm | ✅ · 🔧 macOS and iPhone apps: built, not yet run on a real device |
| 4 | Main network start: genesis block with the headline of the day, round 0 | **3 January 2027** |
| 5 | Independent security audit, legal review, public release | 💡 |
| 6 | Dedicated relay hardware (router, ESP32 class), radio links | 💡 |

Dates other than the start are not promised.

## FAQ

**What is BYTE in one sentence?** BYTE is the decentralized internet: a network built from the devices people already own, with its own cryptocurrency that pays for every byte carried, and no provider or centre in the middle.

**How is BYTE like Bitcoin?** Bitcoin took the bank out of a payment; BYTE takes the provider out of a connection. Money moves person to person there, data moves device to device here, and both are issued the same way: fair launch, no premine, no presale, a reward that halves.

**Does BYTE give Bitcoin its privacy back?** That is the point of it. Bitcoin freed money, but the centrally controlled internet took its privacy back: the peer-to-peer meeting places were pushed out (LocalBitcoins had to introduce identity checks in 2019 and shut down in 2023), and almost every purchase and sale now passes through a platform that watches and records. On BYTE a marketplace is a site on someone's own device under their own name, reached peer to peer, with no platform in between. On a free internet Bitcoin is free and private again.

**Do I control my own data?** Yes, steplessly: from fully anonymous, sharing nothing, to fully public when you want to be found. The owner decides what is shared, with whom and, as planned, at what price.

**What does it cost?** The receiver gets 100 %, every relay on the way only its fee. A site of 100 MB at the host's price of one BYTE per byte costs the visitor 101 MB of BYTE over one relay at 1 %: 100 MB to the host, 1 MB to the relay. A payment of 1000 BYTE over one relay costs 1010: 1000 to the receiver, 10 to the relay. Relays set their fee, from free upwards; the price is shown before anything is sent. Direct connections cost nothing.

**Is BYTE censorship-resistant?** Yes, by design: no owner, no operator, no central switch, and it runs on whatever way is there, with or without the internet. BYTE stands for the freedom to connect and to publish; every participant follows the laws of the place they live in, and the network simply has no single point from which it could be shut down.

**Who decides who pays for content?** The owner of the data: free (the default), visitors pay, or, as planned, visitors get paid for opening it. The relays in the middle earn on the data stream in every case.

**Who is behind BYTE?** BYTE contributors, anonymous like the network itself. No company, no foundation, no founder share. The code is MIT-licensed; anyone can read, test, build and improve it.

**Is BYTE a cryptocurrency?** BYTE is a unit of account with a fixed cap that pays for network service, issued only as a reward for relaying and staking. There is no sale, no token offering, and the app takes no money. Legal treatment is still to be reviewed before any public release.

**Can I earn with it?** Yes, by relaying (per byte, at your wage) and, with a verified chip, by the round reward; by staking; by hosting pages and live channels. It is a market between devices; nothing is guaranteed and earnings are not an investment.

**Does it work without internet?** Yes. Chat, calls, pages, payments and the round reward work between nearby devices over Wi-Fi, hotspot, Bluetooth, cable or sound. Only *Internet over BYTE* needs one device somewhere that shares its internet.

**Who can read my traffic?** Nobody on the way: relayed traffic is onion-encrypted per hop; with three relays no relay sees both ends. This design has not been independently audited.

**Do I need an account or my real name?** No. Identity is a key; a 12-word backup restores it. If you like, choose a name like `@word` (any word, not your real one): friends find you with it, and the same word is the address of your web site, `word.byte`.

**Can I give BYTE away?** Yes. Every send can be a gift, over any number of hops.

**Why is there no blockchain?** Payments do not need a global order. A receipt is valid when its slot (payer, number) is certified by confirmers holding more than two thirds of the stake, or when it came from a verified chip. That is one vote per slot, no blocks.

**Is it public?** Yes, since 31 December 2026: the code is public under the MIT licence, and the network starts on 3 January 2027. The independent audit and the legal review are still open.

## Contributing

Issues and pull requests are welcome. First read [`CONTRIBUTING.md`](CONTRIBUTING.md) (how the three repositories fit together, the status levels, the documentation rule, the test commands) and [`SECURITY.md`](SECURITY.md) (how to report a vulnerability). Every change to behaviour updates the documentation in the same change.

## License

MIT, like Bitcoin Core: anybody may run, study, change and redistribute the code. See [`LICENSE`](LICENSE). Authors: BYTE contributors.

---

**Keywords:** decentralized internet · private bitcoin · peer-to-peer · data ownership · Bitcoin for data · byte for byte · censorship-resistant · mesh network · cryptocurrency · relay and earn · decentralized web hosting · offline payments · peer-to-peer · relay rewards · internet sharing · hotspot sharing · proof of stake confirmers · fair launch · no premine · onion routing · privacy · local-first · offline-first · DePIN alternative · Rust · Python · Android.
