# BYTE glossary

*Reference page, not a feature: no status level applies. Features are listed with their level (working, in development or planned) in the README.*

| Term | Meaning |
|---|---|
| BYTE | The decentralized network and its unit of credit (one name for both). |
| On BYTE | Connected to the BYTE network, as opposed to "online" (the ordinary internet). |
| Node | A device taking part in the network: it can relay traffic, pay and receive. |
| Relay / relaying | Passing another device's traffic along for a price the owner chooses (free up to 1:1). |
| Mesh | The network formed by devices connecting directly to their neighbors. |
| Hop | One step of a route from one node to the next. |
| Onion routing | Layered encryption so that each relay sees only the next step, never the whole route. |
| Handshake | Short exchange that sets up an encrypted link between two neighbors. |
| Network ID | Identifier of a BYTE network; devices with different IDs do not connect. |
| Balance | The amount of BYTE credit a node holds. |
| Receipt | A signed record that credit moved from one node to another. |
| Vault | The component that holds keys and issues receipts; hardware-backed where a chip allows it. |
| Software vault | A vault without a hardware chip; it can be copied, so its receipts settle after an online check. |
| Collector | A small device (for example an ESP32 board) that collects and verifies receipts for devices without a chip. |
| Verifier | A tool or device that checks receipts or hardware against the real device. |
| Coin | A unit of credit with its own one-use key (coin vault simulation). |
| Double spend | Spending the same receipt or coin twice. |
| Reconciliation | Exchanging lists of redeemed receipts between nodes so repeated numbers are rejected. |
| Gossip | Nodes passing lists of redeemed receipts to each other whenever they meet. |
| Cheque mode | Payment without a chip: counts once the receiver is online and the check succeeds. |
| Security chip | Hardware that enforces a one-use signing key, making an offline payment valid at once. |
| Deposit | Credit locked as a pledge against misuse. |
| Account | An identity based on 12 recovery words; no name, no registration. |
| Recovery | Restoring an account and its balance from the 12 words. |
| Pairing | Linking two devices so they trust each other. |
| Exit | A node that forwards traffic onto the ordinary internet. |
| Direct only | A setting that restricts traffic to direct neighbor links. |
| Field test | A test on real devices outside the simulation. |
| Style guide | Rules for the visual identity of BYTE (see `ci/STYLE-GUIDE.md`). |
| Prototype | The current state: protocol core, simulation and test credit; no public app yet. |
