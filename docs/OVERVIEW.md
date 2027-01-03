# BYTE on one page: how BYTE flows and the core

One picture for the whole of BYTE, as of 26 December 2026: the top half shows how BYTE come into existence and
where they flow, the bottom half shows what runs on every device. Every number and rule in it is the one in the
node (byte-mesh `mesh/reward.py`, `units.py`, `lottery.py`, `pricing.py`, `contacts.py`, `notary.py`, `privacy.py`,
`nameprice.py`, `fairnet.py`) and in the rule pages linked below; nothing here is a plan. The picture is drawn by
[`byte-overview.py`](byte-overview.py) (SVG and PNG, no external assets), so a rule change is a one-line change
here and a re-render.

<p align="center">
 <img src="byte-overview.svg" alt="BYTE on one page: the round reward halving from 32 EB to exactly 1 YB, then 1 EB a round for ever, split 80 % to relays with a verified chip and 20 % to stakers; fees join the next round; users pay relays per byte; the control channel is free; below: the four core layers keys, link, relay with price, ledger; the services above; the 1000-second round with commit-reveal, lots, certificate and checkpoint; a node on every device with its ways and the gateway" width="100%">
</p>

Phone readers: the two halves are also separate files, [`byte-overview-flow.svg`](byte-overview-flow.svg) and
[`byte-overview-core.svg`](byte-overview-core.svg) (PNG next to each).

## Top half: how BYTE flows

| In the picture | Rule | Where it is written down |
|---|---|---|
| **Round reward** | Every 1000-second round mints a reward by the **fine halving to 1 YB, then a constant tail**: a round of 1000 s pays **32 EB**, then **16 EB**, then **8 EB** (an era is 2×10⁷ s = 20,000 rounds, 231 days, every halving exact) until exactly **1 YB** is minted (after 45,000 rounds = 17.1 months), then **1 EB a round for ever** (31.5 ZB a year, about 3 % of the circulation a year, falling slowly), never 0, **no upper bound**. Circulation: 0.64 YB after 7.6 months, 0.82 YB after 1 year, exactly 1 YB after 17.1 months, 1.02 YB after 2 years, 1.11 YB after 5, 1.27 YB after 10, 1.59 YB after 20, 1.90 YB after 30; growth a year 3.1 % in year 2, 2.5 % in year 10, 1.7 % in year 30 (the share falls slowly, never to 0); peak 32 EB per 1000 s = 32 PB/s. Circulation starts at **0**; the genesis block allocates nothing. 1 BYTE = 10⁸ units (rule tags `supply:halving:32EB/20000/1YB/1EB/1000s`, `units:8`; blocks of 0.125–0.131 keep 2^80 / 2^16 / 1.585 ZB; networks cut before 0.122 keep 50 EB / 210,000 / 21 YB and 1 BYTE = 100 units). | byte-mesh [`docs/REWARD.md`](../../byte-mesh/docs/REWARD.md) §37, [`docs/UNITS.md`](../../byte-mesh/docs/UNITS.md), [`START-RULE.md`](START-RULE.md), [`GENESIS-DISTRIBUTION.md`](GENESIS-DISTRIBUTION.md) |
| **80 % → relays** | Every device with a **verified security chip** (TPM binding, Android key attestation with a locked boot loader) that takes part in the round holds **one free lot**; paid traffic drawn onto it counts on top. No chip: the device relays and earns relay fees, but no round reward. One chip = one place, however many accounts sit on it. | REWARD.md §11, §18; byte-mesh [`docs/PLACE-LOT.md`](../../byte-mesh/docs/PLACE-LOT.md) |
| **20 % → stakers** | Share by stake; stake 0 is allowed (then equal shares). Stakers are the confirmers: they certify online payments, names and every round; a stake unlocks 21 days after the unlock statement; a double vote loses it. | REWARD.md §9, byte-mesh [`docs/NOTARY.md`](../../byte-mesh/docs/NOTARY.md) |
| **Fees → next round** | A chosen name (a random name is free and never expires) and network fees go to the rule account without a key and are paid out with the **next round's reward**, split 20/80 like it. The cap is untouched: fees are redistribution, not new coins. Price of a name: the daily wage of one verified relay place × days by length (6+ characters 1 day, 4–5 one month, 1–3 one year), valid one year, claimed with commit-reveal. | REWARD.md §8, [`NAMES.md`](NAMES.md), [`IDENTITY-AND-NAMES.md`](IDENTITY-AND-NAMES.md) |
| **You pay relays per byte** | Browsing, files, chat and calls ride the paid data channel: each hop asks its wage, **0 % = free, 100 % = one BYTE per byte, up to 500 %** in the app's slider; the sender sees the price first. A direct link is free; a gateway (exit to the internet) is never free. | byte-mesh [`docs/PRICING.md`](../../byte-mesh/docs/PRICING.md), [`docs/WEB-GATEWAY.md`](../../byte-mesh/docs/WEB-GATEWAY.md) |
| **Free control channel** | Payments, receipts, ledger sync (gossip of redeemed receipts), offers, commits and reveals, round certificates, names and checkpoints are **always free and never counted per byte**. The relays that carry them are paid **indirectly through the round reward** (maintainers' decision of 26 December 2026). | byte-mesh `docs/NETWORK.md` §3, [`LAYERS.md`](LAYERS.md) |
| **Contact request** | Only contacts can write, call, share files or send BYTE. A stranger's request pays the price the asked person set (presets 1 MB … 1 GB, default **10 MB**, no cap); the fee stays with the receiver even if they decline. Invitations by QR code or link are free. | byte-mesh [`docs/CONTACTS.md`](../../byte-mesh/docs/CONTACTS.md) |
| **No special cases** | No premine, no founder share, no sale, no airdrop, no faucet, no caps per account, no special accounts, no privileged keys. A block with an allocation to anyone is refused by every node. | GENESIS-DISTRIBUTION.md §1, byte-mesh `mesh/fairnet.py` |

## Bottom half: how the network works

| In the picture | What it is | Where |
|---|---|---|
| **A node on every device** | Phones, laptops and PCs run the same node. Neighbours are found over whatever way is there: Wi-Fi, a hotspot (the hotspot device is a relay too), Bluetooth, the internet or a dial-in point for devices behind carrier NAT; also sound, cable, USB stick, phone call, SMS, ESP32. Every node keeps its own copy of the ledger. | [`ARCHITECTURE.md`](ARCHITECTURE.md), byte-mesh [`docs/RELAY-WAYS.md`](../../byte-mesh/docs/RELAY-WAYS.md), [`docs/INTERNET-P2P.md`](../../byte-mesh/docs/INTERNET-P2P.md) |
| **Gateway** | A relay whose next hop is the internet; same price rule, shows its own address like an open Wi-Fi, one switch turns it off. | byte-mesh [`docs/WEB-GATEWAY.md`](../../byte-mesh/docs/WEB-GATEWAY.md) |
| **1 Keys** | 24 words are the account key = the identity = the ledger account; a device key is the account's certificate; device names are anonymous; own devices are paired by signature. | [`LAYERS.md`](LAYERS.md), [`IDENTITY-AND-NAMES.md`](IDENTITY-AND-NAMES.md), [`RECOVERY.md`](RECOVERY.md) |
| **2 Link** | The encrypted neighbour connection (SIGMA-style handshake, ChaCha20-Poly1305, replay protection) and the free control channel; the ways are drivers under it. | LAYERS.md |
| **3 Relay + price** | Onion relaying over three relays by default, drawn at random from the whole network, each device at most once per chain; one price rule, bytes × wage per hop, an invoice per link paid with a receipt. | LAYERS.md, byte-mesh [`docs/PRIVACY.md`](../../byte-mesh/docs/PRIVACY.md) |
| **4 Ledger** | The signed, numbered receipt is the money; coverage; two visible classes (secure / offline payment); fraud proofs that block a key everywhere; confirmers with a stake; the round reward. | LAYERS.md, [`CURRENCY-SECURITY.md`](CURRENCY-SECURITY.md) |
| **Every 10 minutes** | The chip places of the round commit to and then reveal a random value (chip-signed); the seed drawn from the reveals draws the lots; a round certificate needs two thirds of the chip places; nothing is minted without it, and every device derives the same receipts from the certified inputs. Checkpoints fix the certified state so a new device starts from the last checkpoint instead of replaying everything. | REWARD.md §13, §14, §19, §30; byte-mesh [`docs/COMMITTEES.md`](../../byte-mesh/docs/COMMITTEES.md) |
| **Services above the core** | Chat and calls, names (`name.byte`, `@name`), hosting and files, ByteSearch, live channels, programs: replaceable, built on the core, never needed to pay. | LAYERS.md |

Levels of each piece (working, in development, planned) are in [`STATUS.md`](STATUS.md); the honest limits before
a public start are in [`START-RULE.md`](START-RULE.md) «Open before the start» and REWARD.md §24.
