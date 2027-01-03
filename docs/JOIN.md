# Join the network on 3 January 2027

This page is for a stranger who wants to be part of the BYTE main network from its first round. It tells you what to
install, how to check that you hold the same files and the same network as everybody else, what to do before the start
moment, what happens at the start, and what to do if something differs. Nobody has a head start: see
[`GENESIS-PROCEDURE.md`](GENESIS-PROCEDURE.md). The complete rulebook is [`NETWORK-RULES.md`](NETWORK-RULES.md).

Contents: [1. The two facts you need](#1-the-two-facts-you-need) · [2. Before you start](#2-before-you-start) ·
[3. Get the build and verify it](#3-get-the-build-and-verify-it) · [4. Install](#4-install) ·
[5. Optional: a hardware chip](#5-optional-a-hardware-chip) · [6. The days before](#6-the-days-before-the-start) ·
[7. At the start moment](#7-at-the-start-moment) · [8. Check that you are on the same network](#8-check-that-you-are-on-the-same-network) ·
[9. If you are not](#9-if-you-are-not-on-the-same-network) · [10. Starting late](#10-starting-late)

## 1. The two facts you need

| Fact | Value |
|---|---|
| Start moment (round 0 begins) | **3 January 2027, 18:15:05 UTC** (`reward.START`, also written into the genesis block) |
| Round length | 1000 seconds; round 1 begins at 18:31:45 UTC |
| Network id | the first 16 hexadecimal characters of the id of the genesis block; **published together with the block** (see [`GENESIS-PROCEDURE.md`](GENESIS-PROCEDURE.md) section 3). Until it is published, any id you are shown is a rehearsal and is not the real network |

Rounds before anybody is online mint to nobody. Starting a few minutes late costs you nothing you could have had alone;
see [section 10](#10-starting-late).

## 2. Before you start

| You need | Notes |
|---|---|
| A device | PC (Windows 10/11, x86-64 Linux), laptop, an Android phone, or a small Linux board. Any device may relay; only a device with a **verified hardware chip** also earns from the pot ([`NETWORK-RULES.md`](NETWORK-RULES.md) section 6) |
| Python (desktop) | The desktop app starts the node with a Python 3.10+ found on the `PATH` that has the `cryptography` package (`python -m pip install cryptography`); `BYTE_PYTHON` names another one. Android needs nothing: the APK carries its own runtime |
| A correct clock | The round beacon needs your clock to be within a few minutes of true time. Switch on automatic time (NTP). The node measures its clock against its neighbours and the app warns if it is off |
| A way to reach others | Wi-Fi/LAN, a hotspot, or the internet. Bluetooth and nearby links work too; the more devices you can reach the better |
| Some free ports | The node listens for neighbours on **8481/tcp** (default). The app interface is on `127.0.0.1:8480` only and is never open to the network. The desktop chat uses 47471/udp and 47472/tcp inside your local networks. The Windows app asks once for a firewall rule for `byte-app.exe`; the Linux package opens only those ports for private address ranges ([`../../byte-app/docs/SETUP.md`](../../byte-app/docs/SETUP.md)) |

## 3. Get the build and verify it

The authors publish, **together and at one announced time before the start**: the genesis block file, the source
archive, and the builds (Windows, Linux x86-64, Linux ARM, Android APK) with a `SHA256SUMS` file. The place of the
announcement is named in the announcement itself; nothing in this repository fixes a web address. Take the files from
two independent places if you can.

### 3.1 Check the hashes

Windows (PowerShell): `Get-FileHash -Algorithm SHA256 .\byte-app.exe`
Linux/macOS: `sha256sum byte-linux-*.zip byte-app.apk`
Compare with the published `SHA256SUMS`. Differences mean a damaged or altered download: delete it.

### 3.2 Check the genesis block (the network id)

The block is a small JSON file. You can recompute its id with the standard library alone; the id is a SHA-256 over three
length-prefixed parts (the text `BYTE-network`, the block's `name`, and the one-time `issuer` key):

```python
import hashlib, json, sys
g = json.load(open(sys.argv[1], encoding="utf-8"))
h = hashlib.sha256()
for part in (b"BYTE-network", g["name"].encode(), bytes.fromhex(g["issuer"])):
    h.update(len(part).to_bytes(4, "big") + part)
print("id matches:", h.hexdigest() == g["network"])
print("network id (first 16):", g["network"][:16])
print("name:", g["name"])
print("allocation:", g["allocation"])
```

Run it with `python check_id.py mainnet_genesis.json`. Then check with the node's own checker (from the source folder):

```
python -m mesh.fairnet check mainnet_genesis.json
```

It prints `ok <network id> <name> ...` and refuses a block that allocates anything to anyone or whose constants do not
match the rule named in its name. Make sure that:

1. `allocation` is `[]` (empty);
2. the name starts with `BYTE | 2027-01-03T18:15:05Z | ` followed by a headline of the day, and ends with the rule tags
   listed in [`NETWORK-RULES.md`](NETWORK-RULES.md) section 11;
3. the first 16 characters of the id equal the id in the announcement;
4. the `mesh/mainnet_genesis.json` inside the source archive and inside your build (installed `mesh-code` folder) is the
   same file (compare its SHA-256).

The headline of the day is a sentence from that day's news. It proves the block was cut on that day and not earlier
([`GENESIS-PROCEDURE.md`](GENESIS-PROCEDURE.md) section 4).

### 3.3 Optional: build it yourself

If you do not want to trust the published binaries, build from the source archive and compare hashes:
[`BUILD-FROM-SOURCE.md`](BUILD-FROM-SOURCE.md).

## 4. Install

Install early; the node needs time to find neighbours. Installing does not start earning anything before round 0.

| Platform | Steps |
|---|---|
| **Windows** | Unzip `byte-windows-<version>.zip`, start `byte-app.exe`. Allow the one-time firewall prompt (UAC); it creates a rule only for this program. Name your device, and read the first-start choice about updates (see below) |
| **Linux x86-64** | Unzip `byte-linux-<version>.zip` (or install the `.deb` if one is published). The GUI needs `libwebkit2gtk-4.1`. Start `byte-app`. Headless: `byte-app --service` runs without a window |
| **Linux ARM** | The ARM build is for 32-bit ARMv7 boards (Alpine based). On a 64-bit ARM board (for example a Raspberry Pi with a 64-bit system) run the Python node from source: [`NODE-OPERATION.md`](NODE-OPERATION.md) |
| **Android** | Copy `byte-app.apk` to the phone and open it. Android asks once to allow installing apps from this source; allow it for the file manager or browser you used. Grant the permission dialog of the first start (nearby devices, notifications). Keep the app's battery setting on "unrestricted" or the system will stop the node in the background |
| **Server / VPS** | Python node, systemd example in [`NODE-OPERATION.md`](NODE-OPERATION.md) section 5 |

Update list: at the first start the app asks whether to **Keep** the build's start list of update publishers or
**Follow nobody**. Updates never install without your tap unless you switch on "Install recommended versions by itself"
([`../../byte-app/docs/UPDATE.md`](../../byte-app/docs/UPDATE.md)).

Write down your **12 words** (Settings, wallet backup) on paper right away. They are the only way back to your account
if the device is lost ([`NODE-OPERATION.md`](NODE-OPERATION.md) section 8).

### Switch relaying on

A fresh node starts with **Relay for others switched off**. A device that does not relay does not send its round
commitment and never appears on a closing list, so it earns nothing from the pot even with a chip. Turn the switch on
on the Home page. On a node without the app set `"pause_relay": false` in its `config.json`.

## 5. Optional: a hardware chip

One verified chip is one relay place. A device without a chip relays, pays and uses the network but earns nothing from
the pot ([`NETWORK-RULES.md`](NETWORK-RULES.md) section 6).

| Chip | What you need to do | Status |
|---|---|---|
| **Android phone** | A phone with a locked boot loader and an unmodified system, running the app with the id `org.bytenet.app`. The app hands the hardware attestation to the node by itself; nothing else to do. Rooted phones and custom ROMs are not accepted | works as described in the repositories |
| **PC with a TPM 2.0** | The TPM key must be enrolled and your account bound to the TPM counter: `tools/tpm_helper` in the node source (Windows helper, run elevated once), see byte-mesh `docs/TPM-PURSE.md`. The list of enrolled TPM keys is a data file that travels inside the build | Windows only; enrolment of an unknown TPM model is done with the next build, so a TPM that is not in the published list cannot hold a place at the start |
| **ATECC608 secure element** | Carried by a Raspberry Pi or an ESP32 next to the machine that runs the node, see [`NODE-OPERATION.md`](NODE-OPERATION.md) section 6 | built, not tested on real hardware |

## 6. The days before the start

1. Install and start the app. Name your device. Let it run.
2. **Link your own devices**: Settings, My devices. They share one wallet owner; each chip still counts as its own place.
3. **Find neighbours.** On Home press the round button. Over time the pill shows how many devices are connected. Until
   the real block is published, you will be on the rehearsal network of the build (a different network id); that is
   expected and harmless: the node moves rehearsal data aside by itself when the real block arrives.
4. **Check time and block.** Settings shows the version and build id. After the real build is installed, the network
   start must show 3 January 2027, 18:15:05 UTC and the network id must be the announced one ([section 8](#8-check-that-you-are-on-the-same-network)).
5. Keep the device on power and online until the start if you want to be on the closing list of round 0.

## 7. At the start moment

At 18:15:05 UTC round 0 begins. Nothing visible happens at that second. What happens next, in order:

| Time after start | What the node does |
|---|---|
| during the round | Devices with a chip and "Relay for others" on send a commitment (a hash of a secret number, signed by the chip), later the reveal. Both are small control messages and are free |
| after 1000 s | Round 0 closes. The closing list is the set of places whose reveal arrived in time. The places of the round committee sign the round body together |
| shortly after | Once at least two thirds of the committee's places have signed, the round is certified and every node derives the same reward receipts. The Explorer shows a line "Round 0 settled (certified): n relay(s) on the closing list" |
| every 1000 s | The next round |

If you are alone or among very few devices at round 0, the few devices on the closing list share that round; this is
the rule, not a fault ([`GENESIS-PROCEDURE.md`](GENESIS-PROCEDURE.md) section 7). Rounds are settled a little after they
close; a round can wait one more slot if a vote is late. A round that nobody certified in time mints nothing and blocks
nothing.

## 8. Check that you are on the same network

Compare these values with the announcement and with two other participants:

| Value | Where to read it |
|---|---|
| Network id (first 16 hex characters is enough) | node status: `GET /api/status` field `network_id`; Explorer data: `GET /api/explorer`, `network.id`. Both need the node token in the header `X-Byte-Token` (the token is in the node's `config.json`). The app uses the first 16 characters internally to keep history apart per network; where your app version shows it, compare it as well |
| Network name and start | the same status call, `network.name` and `network.start` (a Unix time; it must be 1799000105, which is 2027-01-03T18:15:05Z) |
| Genesis file | the file `genesis.json` in your node's data folder is a copy of the block; hash it and compare with the published block |
| Round number | the app's Explorer shows the newest settled round; it must match the others within one or two rounds |
| Version and build id | Settings, Updates. The build id has the form `<app commit>/<mesh commit>` |

Example with `curl` on the device that runs the node (replace `TOKEN` with the value of `token` from `config.json`):

```
curl -s -H "X-Byte-Token: TOKEN" http://127.0.0.1:8480/api/status
```

Two nodes of different networks never complete a link handshake, so if you see neighbours you are very probably on the
same network; the id check is for certainty.

## 9. If you are not on the same network

| Symptom | Cause | What to do |
|---|---|---|
| Your id differs in the first 16 characters | you run a rehearsal build or a block you cut yourself | install the published build; the node moves old data to `networks/` and starts at 0 on the new id |
| id matches but "0 devices" for a long time | firewall, no common medium, relay switch off | check the self-test on Home (Repair button); put the devices on one Wi-Fi or hotspot; switch relaying on |
| id matches, round numbers differ by more than a few | wrong clock | fix the clock (automatic time), restart the node |
| The block you hold differs from the published one | download altered or damaged | download again from a second place; compare hashes ([section 3](#3-get-the-build-and-verify-it)) |
| You cut your own block and nobody sees you | a different headline is a different network | you forked on purpose; join the published one instead |

A wrong id can never be repaired inside a running network: the id is part of every link key and every receipt. Install
the right build and let the node move the old files aside (nothing is deleted).

## 10. Starting late

If you install after 18:15:05 UTC you join the network that already runs. Your node asks neighbours for every round
certificate from round 0 and re-derives the whole history itself before it can trust a checkpoint; this takes longer the
older the network is. You get nothing for rounds you were not part of. You earn from the first round in which you relay
(with a chip: from the first round in which your chip signs the commitment and reveal). More in
[`GENESIS-PROCEDURE.md`](GENESIS-PROCEDURE.md) section 8 and in [`FAQ.md`](FAQ.md).
