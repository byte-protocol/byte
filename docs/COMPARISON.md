# How BYTE compares

Facts about the other projects are from their public documentation and published research, checked in December 2026
(search results and project pages, not a full-text review). BYTE is a prototype; the comparison describes the design,
and every BYTE cell carries its level as in [`STATUS.md`](STATUS.md).

| | BYTE (prototype) | Helium | Mysterium | Meshtastic | Bridgefy / Bitchat | Nano / IOTA |
|---|---|---|---|---|---|---|
| Share internet with strangers | yes: gateway role, paid per byte (✅ real devices) | yes, with own hotspots | VPN bandwidth | no | no | no |
| Relay for others and get paid | yes, every device, wage set by the owner from free to 500 % (✅) | hotspots only | node operators | free relaying only | free relaying only | no relaying |
| Pay with no network | yes; instantly valid with a hardware chip, otherwise after an online check (✅ chip on PC, 🔧 phones) | no | no | no | no | not shown in sources (IOTA: offline transactions can go stale) |
| Extra hardware | none required; ESP32 boards optional | hotspot | none | LoRa radio | none | none |
| Issuance | no upper bound since 0.133: a halving round reward (32 EB, 16 EB, 8 EB, an era of 20,000 rounds of 1000 s) until exactly 1 YB after 17 months, then 1 EB a round for ever (about 3 % a year, falling slowly; 1.585 ZB cap in 0.125–0.131, 21 YB in old networks), minted only as a round reward for relaying and staking, no premine, no sale (✅ rule in the node, 🔧 round-close certificate) | proof-based rewards, token HNT, allocations | token MYST, staking | none | none | fixed supply, distributed at launch |
| Mining / staking | no mining; staking by confirmers (20 % of the round reward) | proof of coverage | staking | none | none | none |
| Consensus for payments | confirmers with a stake, one vote per receipt slot, no blocks (✅) | blockchain | blockchain | none | none | DAG / block lattice |
| Privacy of traffic | onion routing, three relays by default, anonymous device names (✅) | not a goal | VPN exit | plain text radio | encrypted chat | pseudonymous ledger |
| Chat, calls, hosting | yes, in the same app (✅ chat, hosting, calls with test audio between real devices; 🔧 calls with a real microphone, video) | no | no | text chat | chat | no |
| Known weakness | prototype only, no audit, chip support uneven on phones | needs hardware, token economics | staking, one node per IP | needs radio hardware, text only | Bridgefy: published security flaws, chat only | payment only |

Sources: [Helium investor report](https://blockworks.com/api/investor-report/helium-token-holder-report-q3-2026/pdf),
[Mysterium FAQ](https://docs.mysterium.network/faq), [Meshtastic introduction](https://meshtastic.org/docs/introduction/),
[Bridgefy research (USENIX Security 2022)](https://www.usenix.org/conference/usenixsecurity22/presentation/albrecht),
[IOTA offline paper](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC8963029/), [Nano FAQ](https://github.com/qwahzi/nanofaq).

**Demand for offline communication is real:** the offline chat app Bitchat saw 48,781 downloads in Nepal on 8 September
2025, up from about 3,344 a week earlier, during a social-media ban ([Forklog](https://forklog.com/en/bitchat-kept-communication-flowing-during-protests-in-indonesia-and-nepal/)).
BYTE adds payment, relay rewards and internet sharing to that idea; its own security has not been independently audited.
