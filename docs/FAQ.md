# BYTE frequently asked questions

Short, exact answers about the BYTE main network that starts on 3 January 2027. Each answer points to the page that holds
the detail: [`JOIN.md`](JOIN.md), [`NETWORK-RULES.md`](NETWORK-RULES.md), [`GENESIS-PROCEDURE.md`](GENESIS-PROCEDURE.md),
[`NODE-OPERATION.md`](NODE-OPERATION.md), [`BUILD-FROM-SOURCE.md`](BUILD-FROM-SOURCE.md).

Contents: [Basics](#basics) · [Money and issuance](#money-and-issuance) · [Chips and relays](#chips-and-relays) ·
[Fees](#fees) · [Privacy](#privacy) · [Genesis fairness](#genesis-fairness) · [Running a node](#running-a-node) ·
[Troubleshooting](#troubleshooting)

## Basics

**1. What is BYTE?**
A decentral internet and payment network. Phones, PCs and small boards connect directly to each other (Wi-Fi, hotspot,
Bluetooth, cable, internet), pass on each other's encrypted data for a price, and pay with BYTE, the network's money.
There is no company server in the middle.

**2. When does the real network start?**
Round 0 begins on **3 January 2027 at 18:15:05 UTC**. Everybody starts from the same published genesis block
([`JOIN.md`](JOIN.md)).

**3. What is a round?**
1000 seconds. In a round the devices with a chip agree on a random number and certify what happened; the issuance of the
round is derived from that. BYTE has no blocks; a settled round is what a chain would call a block.

**4. Do I need an account or sign-up?**
No. The device makes a key; the app shows 12 words for backup. There is no name, number or e-mail.

**5. Is BYTE a copy of Bitcoin?**
It takes Bitcoin's fair-start idea (no premine, rule-based issuance, a headline in the genesis block) but is a different
system: no miners, no blocks, chip-based places, relay payments.

**6. Is anything for sale?**
No. There is no sale, airdrop or faucet, and nothing in this repository is an offer. BYTE has no market price.

## Money and issuance

**7. How many BYTE will exist?**
The rule mints 32 EB, 16 EB and 8 EB per round in eras of 20,000 rounds until exactly **1 YB** (10^24 BYTE) is issued,
after about 17.1 months. After that **1 EB every round for ever**. There is no upper cap of the total
([`NETWORK-RULES.md`](NETWORK-RULES.md) section 2).

**8. Why no cap?**
A cap needs a last round after which relays and stakers are paid only by fees, with a cliff. A constant tail gives about 3 %
a year of 1 YB at first, falling in percent as the total grows, and never ends. The control values are 0.825 YB after
a year, 1.113 after five, 1.586 after twenty.

**9. What is an EB, a ZB, a YB?**
10^18, 10^21 and 10^24 BYTE. One BYTE is 100,000,000 smallest units (eight decimals).

**10. Who receives the newly issued BYTE?**
80 % to relays, 20 % to stakers, split exactly. The relay part goes by the traffic each relay forwarded for others and had
receipted in the round; a round without traffic is split equally among the chip places ([`NETWORK-RULES.md`](NETWORK-RULES.md)
sections 3 and 4).

**11. Do the authors get a share?**
No premine, no founder share, no special account. Their devices earn exactly like yours
([`GENESIS-PROCEDURE.md`](GENESIS-PROCEDURE.md) section 1).

**12. Can the rule be changed later?**
Not inside the running network. The rule is in the genesis name, which is hashed into the network id. A changed rule is a new
network; devices decide themselves whether to move.

**13. What is the smallest payment?**
1.00 BYTE (an invoice below that waits until it adds up).

## Chips and relays

**14. What is a "place"?**
One verified hardware chip: a TPM 2.0 in a PC, the hardware key attestation of an unmodified Android phone with locked boot
loader, or an ATECC608 secure element with a factory certificate chain. One chip is one place, however many accounts use it.

**15. Why chips?**
So that one person cannot pretend to be a thousand relays by copying software. A chip key cannot be copied out of the chip.

**16. Can I earn without a chip?**
You can relay and earn your own wages from senders, and you can stake. You do not take part in the pot (the 80 % relay
share). A device without a chip also pays and uses the network normally.

**17. How many places can I have?**
One per chip you own. Two PCs with TPMs are two places. Accounts on the same chip share one place.

**18. Does my phone qualify?**
If it runs the unmodified system with a locked boot loader and the app has the id `org.bytenet.app`. Rooted phones and custom
ROMs report "unverified" and get no place.

**19. What decides who forwards my data?**
You choose a price window; among routes inside it a draw from the round seed picks the route (the setting
`route_lot`, on by default in a `pay:traffic` network since 0.133) so that nobody can pick their own relays for a payment circle. A speed wish (text, browse,
video) is only a wish: without a fast route the draw falls back to all routes ([`NETWORK-RULES.md`](NETWORK-RULES.md) section 5).

**20. Does the lot still pay me?**
No. Under `pay:traffic` the relay share is paid by receipted traffic, not by lot.

**21. Why must I switch "Relay for others" on?**
A device sends its round commitment only while relaying. A node that does not relay is never on a closing list, with or
without chip. A fresh install starts with the switch off.

## Fees

**22. Is there a transaction fee?**
No. The sender pays each relay its own wage (a relay sets its price from free to 1100 % of 1:1 per byte). There is no fee
to the network for a payment.

**23. What are "Fees" in the app, apart from "Issuance"?**
Amounts paid into the rule account that are not wages, such as the price of a wished name or a network fee. They are paid out
again in later rounds, **80 % to relays by receipted work and 20 % to stakers by stake**; with no work the stakers get all
(`fees:work`). They are never burned.

**24. What does a name cost?**
Days by length (six or more characters: 1 day; four or five: 30 days; one to three: 365 days) times the average daily wage of
one relay place on the day before. It lasts one year. The three-word address is free.

**25. Do I pay for the control channel?**
No. Payments, receipts, ledger sync, commitments, reveals and certificates are passed on for free; only the data channel is
priced.

## Privacy

**26. Who sees my data?**
Data travels in onion layers: each relay sees only its neighbours and cannot read the content. Chat is end to end. A
**gateway** that gives you internet shows its own address to websites, like an open Wi-Fi; websites never see yours.

**27. Does BYTE know who I am?**
No names or numbers are needed. Payments are public receipts between keys; a key is not tied to a person unless you
publish a name.

**28. Is my balance private?**
No: the ledger is shared by all nodes and the Explorer lists accounts by key. Use separate accounts or profiles for
separate lives.

## Genesis fairness

**29. Do the authors have a head start?**
No. Same block file, same publication time, same start moment, no pre-start rounds on the real network, and the one-time
issuer key is discarded inside `create_genesis` ([`GENESIS-PROCEDURE.md`](GENESIS-PROCEDURE.md) section 1).

**30. What proves the block was cut on 3 January?**
The headline of the day in its name. The name is hashed into the network id, which is part of every link key, so the id could
not be known before the headline existed.

**31. How do I verify the genesis block?**
Recompute the id with the script in [`JOIN.md`](JOIN.md) section 3.2, run `python -m mesh.fairnet check`, read the name
for all rule tags and an empty `allocation`.

**32. What if few devices are online at round 0?**
Those devices share the early rounds by the rule (the solo phase). It is stated plainly in
[`GENESIS-DISTRIBUTION.md`](GENESIS-DISTRIBUTION.md) section 4, and the authors' own share will be published.

**33. I start late. Do I lose?**
You get nothing for rounds you were not there, and you earn from your first relayed round. Nobody can give you the past, and
nobody can take your future.

**34. Are the authors' chips already known to the network?**
Their TPM keys are in a data file that ships with the builds because they enrolled them while testing; a stranger's TPM model
must be enrolled and added with a later build. Phones and secure elements need no list entry. This asymmetry is stated in
[`GENESIS-PROCEDURE.md`](GENESIS-PROCEDURE.md) section 7.

## Running a node

**35. What do I need?**
A PC, phone or small Linux machine, a correct clock, and some neighbours. See [`JOIN.md`](JOIN.md) and
[`NODE-OPERATION.md`](NODE-OPERATION.md).

**36. Can I run it on a VPS?**
Yes, headless; a systemd example is in [`NODE-OPERATION.md`](NODE-OPERATION.md) section 5. A VPS has no chip, so it relays and
earns wages but takes no part in the pot.

**37. How do I reset my node?**
Stop it, back up the words, move the network files aside, start again ([`NODE-OPERATION.md`](NODE-OPERATION.md) section 10).
The node does this by itself when the network id changes.

**38. I lost my phone. Are my BYTE gone?**
With your 12 words you have the account on a new device. The chip place is gone with the chip; coins in a chip vault are
gone like cash ([`RECOVERY.md`](RECOVERY.md)).

**39. Can I build it myself?**
Yes. [`BUILD-FROM-SOURCE.md`](BUILD-FROM-SOURCE.md) lists the commands and the tools that compare your files with the
published ones.

## Troubleshooting

**40. My wallet shows 0. Is something wrong?**
Usually not. A device without a chip earns nothing from the pot by the rule. A device with a chip earns only when "Relay for
others" is on and it appears on a round's closing list, and a round settles a little after it closes. Give it a few
rounds. Check Settings for the relay switch and the device's place state (status field `place`).

**41. "No relays found" or "Looking for devices".**
You have no neighbour yet. Put two devices on one Wi-Fi or hotspot, switch relaying on, check the firewall self-test on
Home (Repair), and for a node without app add a fixed neighbour under `connect`. A dead address is retried with a back-off of
up to 10 minutes; restart the node to try at once.

**42. "Network id differs."**
You or the other device run a different block (rehearsal, own block, altered download). Compare the first 16 characters
with the announcement, reinstall the published build and let the node move old data aside
([`JOIN.md`](JOIN.md) sections 8 and 9). Nodes of two networks never complete a link.

**43. The round number is behind the others.**
Check the clock (automatic time), restart, and wait; a node that joins late first fetches every round certificate.

**44. Round settled but I got nothing.**
Your place was not on that round's closing list (device asleep, relay off, chip signature missing), or the round had traffic
and you forwarded none (weight 0). Look at the Explorer's round line for the number of relays on the list.

**45. The update says "Not checked".**
Nobody you follow rebuilt that version. It will not install by itself; follow a builder you trust or rebuild it yourself
([`BUILD-FROM-SOURCE.md`](BUILD-FROM-SOURCE.md) section 8).

**46. The app cannot start the node (desktop).**
It needs Python 3.10+ with `cryptography` on the `PATH` (or `BYTE_PYTHON`), and the node code with its network key beside the
program ([`BUILD-FROM-SOURCE.md`](BUILD-FROM-SOURCE.md) section 9).
