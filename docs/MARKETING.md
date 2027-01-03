# BYTE: Marketing Plan (Draft 1, 2026-12-10)

Status: plan only. Nothing published, no accounts created, nothing posted. Every public action needs the owner's explicit approval. All channels are anonymous (never the owner's name, never a personal domain; rule "anonymous channels").

Source markers: **[Evidence]** = source below checked (web search 2026-12-10, not against full text), **[Assumption]** = proposal, **[not checked]** = not reached.

Feature levels (used for every claim about what BYTE can do; legend in the [README](../README.md#status-levels)): ✅ **working** = really tested on real devices or by passing tests; 🔧 **in development** = code started, untested; 💡 **planned** = idea only. Public text must use exactly these words and must never present a 🔧 or 💡 feature as working.

## 0. Research (mandatory steps)

| Step | Result |
|---|---|
| 1 Own numbers | `growth_circle.py show byte` and `channel_learning.py show byte` (2026-12-10): BYTE is not registered, no row. Baseline: 0 users, 0 signups, 0 channels. Nothing estimated. |
| 2 Competition | `competition.py analyze byte` created the list (`reports/competition/20261210-byte.md`); actually looked up by web search: Helium, Mysterium, Bridgefy, Meshtastic, Bitchat, Nano, IOTA (sources in section 2). |
| 3 Competitor advertising | Meta Ad Library, Google Ads Transparency, TikTok Creative Center, Similarweb: **not checked** (not opened). Follow-up task before phase 2. |
| 4 Measures | Sections 3 to 5, each with a metric and a 14-day deadline. |

Core idea from the owner's money handbook (G1 to G10): nothing is proven without strangers, one offer / one market / one channel, warm and one-to-one before mass, measure what counts (signups, never visits), 14-day window, missed twice = change the offer.

## 1. Target groups and the ONE promise

**Slogan (set by the owner, 2026-12-10): "Not online. On BYTE."** The terms: "online" = the ordinary internet, "on BYTE" = connected to the BYTE mesh. Use them this way consistently in the README, the plan, the banner and the app. The slogan appears in the README hero and banner (`docs/ci/variants/b-network/application/readme-banner.png`), on the app start screen (mockup `app-start.png`, real app: welcome page in `byte-app/ui/app.js`) and is the hook of all channel texts. The longer promise below stays as the explanatory line underneath. **Trademark note:** "On BYTE" as a slogan can only be used safely after the trademark check (section 5).

**Core message (owner, 2026-12-10):** BYTE is "a new era of the internet: decentralized internet". **No new crypto, no mining, no staking.** There are thousands of those already; anyone who enters that way gets filed under "yet another coin". BYTE is sold as an internet innovation; the unit is only the lubricant.

**The one main promise:**

> **"The internet, shared by everyone. Works even where there is no network."**

Why this one and not "earn": "earn" promises are the territory of Helium and Mysterium and attract people who calculate rather than use; it is also the legally most delicate sentence (section 5). "Earning" stays as a subordinate clause: the price is free or 1:1, with intermediate prices only when an owner wants to pass traffic on more cheaply (owner, 2026-12-10: intermediate tiers are hardly needed, the choice stays with the device owner), and every send is a gift (the owner's rule: balance stays freely giftable, data is free too, prices are free in both directions).

**Second advantage to state plainly (owner, 2026-12-14): «Go live and earn from the first viewer.»** Whoever streams (sensors, camera or screen as live video with sound) is paid in BYTE per byte by every viewer, at the price they set: no ad deal, no minimum follower count, no platform that takes its share. Say honestly what works today (sensor channels and live video with sound between real devices, up to 12 pictures a second, byte-mesh `docs/LIVE.md`) and what is not built yet (a recorder; pictures are JPEGs, not a video codec, so they need about 1 Mbit/s). Picture for it: a phone camera live on a laptop with «paid 12 BYTE · 3 relays» under it.

**Advantage to state plainly (owner, 2026-12-10):** with BYTE you connect all the devices at home without deciding each time which device, which route or which operating system. BYTE chooses over every available link (LAN/Wi-Fi, sound, Bluetooth, radio, ESP32 small devices) and runs on Windows, Linux and Android. **[Evidence: device tests 2026-12-10]** ✅ working on real devices: sound on five device pairs (the laptop to phone C, phone C to the laptop, PC speakers to the laptop, the laptop to PC, PC speakers to phone C; not phone C to PC and not the phone D), sending PC to the laptop over the LAN, ESP32 collector on real hardware. Phone calls, radio (LoRa, amateur radio, satellite), Bluetooth as a native BYTE link and iOS are 🔧 *in development*: say "in development", never "works".

Provable single pictures for this **[Evidence: docs/prototype]**: use the internet through someone else's hotspot and pay 0 up to 1:1 for it; send from device to device in a dead zone; relayed encrypted (nobody along the way reads along). **Honesty:** "valid offline immediately" applies only with a built-in security chip; the phone C reports no one-time key, the Android 10 phone D at home is red, iPhone and PC cannot do it (`docs/research/BUILT-IN-CHIPS-OFFLINE.md`, `docs/measurements/`). The promise must therefore never read "every phone pays offline everywhere". It is also a prototype: test balance only; the Rust core is tested by simulation, real devices ran the Python node, and phone calls and radio do not work yet (README, status of every feature).

**Target groups, in this order (one market first, G3):**

| Rank | Group | Why first | Test |
|---|---|---|---|
| 1 | **Tech-savvy people with several devices** (Meshtastic, self-hosting, privacy and open-source scenes) | understand "decentralized" without coin hype, give feedback, build relays (routers, ESP32, Raspberry Pi) | 20 contacted personally |
| 2 | **Dead-zone everyday life:** campers, hikers, festivals, border regions, mountain huts, clubs | same picture "my hotspot, your dead zone", no technical knowledge needed | phase 3 |
| 3 | **Later, do not recruit now:** regions with expensive or weak networks, disaster relief, censorship situations | real need: Bitchat saw 48,781 downloads in Nepal on 2025-09-08 (3,344 a week earlier) during the social media ban [Evidence: Forklog/Cointelegraph]; but high risk of abuse and liability, and only with independently audited security | only after an audit |

## 1a. Capacity claim (use exactly this wording)

**Withdrawn 15.12.2026:** "Capacity grows with every device. No global bottleneck." is no longer true since the confirmers with a stake (0.39): every confirmer votes on every payment of the whole network. Evidence: [`docs/capacity/CAPACITY.md`](capacity/CAPACITY.md) (measured 15.12.2026: 5 to 11 secure payments per second in the lab, calculated 1 to 3 per second sustained for the whole network today).

- Allowed: "every online payment is certified before it counts", the measured lab figures with date, the comparison with Bitcoin (about 7 TPS) and Visa (about 1,700 TPS average) with sources.
- Not allowed: "grows with the network", "no global bottleneck", "millions of transactions per second", "unlimited", "faster than Visa", the old 15,000 / 1.5 million / 15 million table.
- Always say the limits: every confirmer handles every payment today; channels, bundled invoices and sharding are planned, not built.
- Feature labels in public text: *working* (tested), *in development* (code started, untested), *planned* (idea only). Telephony, radio and Bluetooth as a BYTE link are *in development*, never *working*. Sound is *working* only on the five device pairs named above.

## 2. Positioning against the competition

| | What it is | What is missing there (the BYTE gap) | Source |
|---|---|---|---|
| **Helium** | Radio network with its own hardware (hotspots), HNT token; since 2026 rewards based on data traffic actually delivered (sources contradict each other), mobile unit (Helium Mobile) sold to Noble Mobile in May/June 2026 | own hardware needed, token economy, no paying without a network, prices set by the network | Helium Q2/Q3 2026 token holder reports (Blockworks), helium.com/blog |
| **Mysterium** | dVPN: sell bandwidth and IP, MYST (Ethereum/Polygon), nodes must stake MYST; earnings according to a third-party source 0 to 10 USD/month/device | staking, coin, one node per IP, VPN purpose only, nothing offline | docs.mysterium.network/faq, Coinranking, CashPilot guide (unofficial) |
| **Meshtastic** | open-source LoRa mesh for text without a network, about 53,000 Discord members; range typically 2 to 5 km | extra radio hardware, no internet sharing, no payment | meshtastic.org, Wikipedia, Discord page |
| **Bridgefy** | Bluetooth mesh chat, advertised during protests | serious security flaws (tracking, no authenticity, a "zip bomb" knocks out the network; 2022 fixes insufficient; 2023 pentest with critical findings); chat only | Royal Holloway, ia.cr/2021/214, USENIX Security 2022 |
| **Bitchat** | Bluetooth mesh chat (Dorsey), no account | chat only, range 30 to 300 m; but shows real demand during network shutdowns | Forklog, Cointelegraph (Sept. 2025) |
| **Nano** | feeless, fast, voted online | offline capability not documented in the sources (not checked, assumption: needs a connection); payment only, no internet sharing | github.com/qwahzi/nanofaq, ilounge |
| **IOTA** | feeless, DAG; an offline paper shows that offline transactions can go stale | blockchain/DAG consensus, coin, hype label | PMC8963029 |

**Positioning statement [Assumption, to be checked against the fact gate]:** A network in which **every device** can pass on internet **and** pay, with no extra hardware, no mining, no staking, no account: the combination of hotspot sharing (Helium/Mysterium), dead-zone capability (Meshtastic/Bitchat) and payment (Nano/IOTA) in one app. We never say "more secure than X" as long as no independent audit exists (lesson from Bridgefy: advertised loudly, later disproved).

What we **do not** say: "crypto", "coin", "token", "investment", "return", "mining", "staking", "earn passively".

## 3. Channels and launch

**Principle:** warm before mass (G4), one channel pair, one-to-one outreach. None of this without the owner's explicit approval. Sender everywhere: the brand "BYTE" (wording, see trademark caveat), account not under the owner's name, identity via `account_profile.py` as the owner chooses (do not mix BYTE with the another project community: another project is a coin, BYTE is meant precisely not to be one).

**First channels (proposal: one main channel, two side channels):**
1. **Main channel: direct outreach in tech communities** (Meshtastic forum/Discord, Mastodon tech, Hacker News "Show HN" only once an Android test runs). No mass posting; at most 10 personal messages per day (rule of 100, small).
2. **GitHub:** public page only after the owner's approval (the repo stays private for now, decision); it is the most important search hit for "decentralized internet".
3. **Answer pages for AI search** (llms.txt, comparison page): for GBR, AI search was the most effective channel (9 of 27 signups, `channel-learning`); same method once there is a public page.

**Launch in steps (with a gate per step):**

| Step | Content | Gate / metric | Deadline |
|---|---|---|---|
| 0 Preparation (nothing public) | name check (section 5), fix the anonymous sender identity, plan a landing page with a waiting list (no real names, privacy gate), Android test APK for pairing two real devices | trademark checked; two foreign devices pair in the test | day 0 to 7 |
| 1 Alpha with 5 to 10 trusted people | personal, test APK, feedback; does **not** count as users (G1: internal tests never count) | 5 pieces of feedback with an improvement point | day 7 to 21 |
| 2 Warm: 20 one-to-one messages | tech scene, one personal message each, demo video "share internet / dead zone" (picture only, no voice of the owner) | at least 5 replies, at least 3 install | day 21 to 35 |
| 3 First 100 | open the waiting list, Show HN, contact clubs/festivals; weekly `channel_learning` round | **100 signups, of which at least 25 paired devices** | day 35 to 63 |
| 4 Evaluate | learning circle: strengthen the channel with the best metric, throttle the worst; missed twice = change the offer | decision with evidence | day 63 |

Why not 100 earlier: the app is a test build, the Rust core has no real transport yet, and phone calls and radio are still in development (README); a mass audience too early would need a product that does not exist yet.

## 4. How the owner earns in the long run (without an ICO)

**Fixed:** no ICO, no sale of BYTE, no exchange into fiat currency in the app, regulatory clearance later (owner). Fixed supply, no minus. The lever exists anyway (principles "ownership, leverage, specific knowledge"):

| Lever | Description | Basis |
|---|---|---|
| **A Ownership at the start of the network** | The genesis assigns the fixed supply to a start account (`ARCHITECTURE.md`, section 4). How much of it stays with the owner and how much is given away (users, relays) is open and a legal decision; value arises only when strangers pay each other BYTE for network service. | [open], clarify legally first |
| **B Own relays** | The owner's devices (server, laptop, phones) as relays/internet exit with a price above 0; earnings in BYTE. | [Assumption] value only via A |
| **C Hardware and services in USD** (no BYTE sale) | ready-made relay (router/ESP32 kit with chip check) and setup for communities, clubs, businesses in dead-zone areas; support and integration | [Assumption], the first **paying stranger** would be the proof (G1) |
| **D Grants/research** | open-source and internet funding programs for decentralized infrastructure | [not checked], own research needed, no commitment assumed |

**Measurable number (14-day window):** *number of foreign devices that made at least one settled relay for someone else within 14 days* (evidence: voluntary, anonymous statistics, `stats.rs`). Baseline today 0. Target for window 1 (day 35 to 49): at least 10; window 2 (day 49 to 63): at least 25. Missed twice in a row, change the offer (G8: for example switch the target group or sell only the chat/dead-zone part). For money in USD in addition: **at least 3 paying strangers** for hardware/setup (lever C) by day 90, otherwise drop lever C. "Users" always means strangers, never the owner's devices or trusted contacts.

## 5. Risks

| Risk | Finding | Countermeasure |
|---|---|---|
| **Legal / financial regulator** | Activity with tokens can require a license (bank, payment system, collective investment scheme) [Evidence: regulator/legal commentary]; planned from 2027: new categories of payment-instrument institution and crypto institution in the financial institutions act [Evidence: banking association statement Feb. 2026, Deloitte]. I did **not** check the regulator's 2018 guidance on payment tokens against the text. | No sale, no promise of appreciation, signup/distribution only after legal advice from a qualified law firm (owner's decision); texts without "investment/return/earn passively"; the unit as network service, not as money. Not legal advice. |
| **Trademark "BYTE"** | Byte Federal (1,350+ bitcoin ATMs, USA): BYTECONNECT registered in class 36 on 2025-10-14 (no. 7984803); BYTEFEDERAL listed in class 36; BYTEWALLET (US 99039123, class 9) is listed as **ended** in TMview (queried 2026-12-10). Result of the check in registry data (TMview): pure "BYTE" marks of third parties exist in the EU and the USA in classes 9/38/42, none in class 36, see 10-trademark-check.md (in the byte-protocol repo) or below. The word "byte" is also generic (computing), hence a weak own mark. | Before any public use: check the national, EU, WIPO and USPTO registers. **Owner's decision 2026-12-10: the network and the balance are both called "BYTE"** (one name, no second brand to promote; OLEA from `research/NAMES-BALANCE-UNIT.md` is therefore not chosen). This raises the trademark risk because the unit too may collide with Byte Federal; so check first, a replacement name remains only an emergency plan. Never use "Wallet", "Connect", "ATM" in names or categories. |
| **Abuse** | An internet exit passes foreign traffic through the operator's own connection (liability question for operators); anonymity attracts money laundering/illegal content; circumventing censorship can endanger users in some countries | Exit off by default with a plain-text notice (S6 in the app specification); legal review of operator liability before the exit; no recruiting in censorship countries as long as security is not externally audited |
| **Security overpromised** | Bridgefy was advertised as secure and refuted several times (USENIX 2022). Own limits: a software vault can be copied; without a chip only after an online check (README, limits). | No security claim without evidence; first an independent audit, then "audited". Name the limits openly on the page. |
| **Hype drawer** | "Coin/token" attracts speculators and regulators. | Wording from section 1; never a price/rate topic, never an exchange listing. |
| **Owner stays anonymous** | Repo, domain, accounts could reveal a name. | Privacy gate (`public_gate`/`privacy_check`), domain WHOIS protection, block list, no real names in commits (check the git author) |

## 6. Next step

Check the trademark and secure the name (step 0), still without publishing. Then the alpha with trusted people (step 1).

## Sources (web search 2026-12-10; contents not checked against full text)

- Helium: https://www.helium.com/blog/helium-2025-year-in-review; Blockworks Q3 2026: https://blockworks.com/api/investor-report/helium-token-holder-report-q3-2026/pdf; Solana Compass: https://solanacompass.com/news/helium-q3-2026-tokenholder-report-data-credits-fall-to-718k-as-venue-wi-fi-lifts-access-points-33-and-hnt-issuance-hits-1358m
- Mysterium: https://docs.mysterium.network/faq; https://coinranking.com/coin/C5Hx25DA3vp8h+mysterium-myst/about; https://raw.githubusercontent.com/GeiserX/CashPilot/HEAD/docs/guides/mysterium.md
- Meshtastic: https://meshtastic.org/docs/introduction/; https://en.wikipedia.org/wiki/Meshtastic; https://discord.com/servers/meshtastic-867578229534359593
- Bridgefy: https://ia.cr/2021/214; https://www.usenix.org/conference/usenixsecurity22/presentation/albrecht; https://royalholloway.ac.uk/about-us/news/royal-holloway-cryptographers-urge-caution-over-use-of-secure-messaging-app; https://www.techdirt.com/company/bridgefy/
- Bitchat: https://cointelegraph.com/news/48000-nepalis-install-jack-dorseys-bitcoin-amid-protests; https://forklog.com/en/bitchat-kept-communication-flowing-during-protests-in-indonesia-and-nepal/
- Nano / IOTA: https://github.com/qwahzi/nanofaq; https://www.ncbi.nlm.nih.gov/pmc/articles/PMC8963029/
- Trademark: https://trademarks.justia.com/990/39/bytewallet-99039123.html; https://markinton.com/trademark/byteconnect-99040903; https://trademarks.justia.com/970/24/bytefederal-97024080.html; https://www.bytefederal.com/about-us/
- Legal: https://www.deloitte.com/ch/en/Industries/financial-services/blogs/regulatory-update-new-rules-payment-tokens.html
- Internal: `docs/ARCHITECTURE.md`, `docs/app/BYTE-APP-CONCEPT.md`, `docs/research/BUILT-IN-CHIPS-OFFLINE.md`.
