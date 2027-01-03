# Operating a BYTE node

How to run a BYTE node day to day on a desktop, a phone, a headless Linux machine or a server, with a secure element if
you have one: configuration keys, ports, what is stored where, how to reset safely, how to update, how to back up your
keys, and how to see that all is well. Joining the network: [`JOIN.md`](JOIN.md); the rules: [`NETWORK-RULES.md`](NETWORK-RULES.md);
building: [`BUILD-FROM-SOURCE.md`](BUILD-FROM-SOURCE.md).

Contents: [1. Which setup](#1-which-setup-fits-you) · [2. Desktop](#2-desktop-windows-linux-mac) · [3. Android](#3-android) ·
[4. Headless Linux and VPS](#4-headless-linux-and-vps) · [5. systemd example](#5-example-systemd-unit) ·
[6. Secure element](#6-secure-element-raspberry-pi-or-esp32-carrier) · [7. Config keys](#7-config-file-keys-that-matter) ·
[8. Backup and recovery](#8-backup-and-recovery-of-keys) · [9. Ports](#9-ports) · [10. Data directory and reset](#10-data-directory-layout-and-safe-reset) ·
[11. Updating](#11-updating) · [12. Monitoring](#12-monitoring)

## 1. Which setup fits you

| Setup | Relays | Earns from the pot | Notes |
|---|---|---|---|
| Windows PC with TPM, app | yes | yes, once its TPM key is enrolled and your account bound ([`JOIN.md`](JOIN.md) section 5) | the easiest relay with a place |
| Linux or Mac desktop, app | yes | only with a chip place (a Linux TPM helper does not exist yet) | |
| Android phone, app | yes | yes, with a locked boot loader and the app id `org.bytenet.app` | the system may stop it in the background: set the battery to unrestricted |
| Headless Linux machine or VPS | yes, can be a gateway to the internet | no chip, so no pot share; it earns wages | always on, good for hosting and gateway |
| Raspberry Pi plus ATECC608 | yes | yes, one place per chip | built, **not tested on real hardware** |
| ESP32 alone | no | no | cannot run the node (it is Python and needs the ledger) |

Always turn **Relay for others** on; a fresh node starts with it off.

## 2. Desktop (Windows, Linux, Mac)

The app (`byte-app`) starts the node as a child process using a Python found on the `PATH` (or the one named in the
environment variable `BYTE_PYTHON`), with the node code in the folder `mesh-code` next to the program. Python 3.10+ with
`cryptography` is required on the machine.

| | Windows | Linux |
|---|---|---|
| Program folder (installer) | `%LOCALAPPDATA%\BYTE\` | `~/.local/opt/byte/` |
| Data folder (profile) | the platform user-data folder, subfolder `BYTE` | the platform user-data folder, subfolder `byte` |
| Override | environment variable `BYTE_DATA` | `BYTE_DATA` |
| Firewall | one UAC prompt creates an inbound rule only for `byte-app.exe`; remove: `byte-app.exe --remove` (elevated) | the package or app opens only `47471/udp` and `47472/tcp` for private ranges (`ufw` or `firewalld`) |
| No window | `byte-app.exe --service` | `byte-app --service` |

The node's config is written once to `<data>/node/config.json` with a random interface token. The token is also kept in
a wrapped file (`mesh-token.bin`: Windows DPAPI, a device-secret box elsewhere). Each **profile** has its own folder, node,
keys and wallet (Settings, switch profile).

## 3. Android

Install the APK ([`JOIN.md`](JOIN.md) section 4). The app starts its own node, makes its token itself and signs every call
to it. Tips: battery set to unrestricted; keep the app allowed to run in the background; a rooted phone or custom ROM
relays but cannot hold a place. The data lives in the app's private storage (clearing the app data deletes the keys: back up the words first,
[section 8](#8-backup-and-recovery-of-keys)).

## 4. Headless Linux and VPS

You run the node only; there is no app. Requirements: Python 3.10+, `python3 -m pip install -r requirements.txt`, the
`byte-mesh` folder, a user without privileges.

1. Create a data folder, for example `/var/lib/byte`, and a config at `/etc/byte/config.json` ([section 7](#7-config-file-keys-that-matter)).
   Leave `join_key` out: the node then uses the public link key of your build ([`BUILD-FROM-SOURCE.md`](BUILD-FROM-SOURCE.md) section 9).
2. Start: `python3 -m mesh.node --config /etc/byte/config.json` from the `byte-mesh` folder.
3. Open the node's neighbour port (default `8481/tcp`) in the firewall; leave `8480` closed (it listens on `127.0.0.1` only).
4. If the machine is not reachable by discovery (a VPS), give your other devices its address under `connect`, and give
   the VPS the addresses of at least one other device or of a rendezvous you trust.

A node without the app needs its relay switch turned on by config: `"pause_relay": false`.

## 5. Example systemd unit

An **example** that you set up yourself; adjust users and paths. Not shipped or installed by BYTE.

```
# /etc/systemd/system/byte-node.service
[Unit]
Description=BYTE node
After=network-online.target
Wants=network-online.target

[Service]
User=byte
Group=byte
WorkingDirectory=/opt/byte/byte-mesh
ExecStart=/usr/bin/python3 -m mesh.node --config /etc/byte/config.json
Restart=on-failure
RestartSec=5
NoNewPrivileges=true
ProtectSystem=full
ProtectHome=true
ReadWritePaths=/var/lib/byte
# a clean stop saves the ledger: give it a few seconds
TimeoutStopSec=30

[Install]
WantedBy=multi-user.target
```

```
sudo useradd --system --home /var/lib/byte byte
sudo install -d -o byte -g byte -m 700 /var/lib/byte
sudo install -d -m 755 /etc/byte
sudo systemctl daemon-reload && sudo systemctl enable --now byte-node
journalctl -u byte-node -f
```

`/etc/byte/config.json` holds the token and the join key: make it readable only by the `byte` user
(`chown byte:byte`, `chmod 600`).

## 6. Secure element (Raspberry Pi or ESP32 carrier)

An ESP32 cannot run the node. What it can be is the **carrier** of a Microchip ATECC608 with a factory (Trust&GO) chain: the
chip is on its I2C bus, the ESP32 sits on USB next to the machine that runs the node and answers "give me the chain" and
"sign this digest". The place belongs to the chip. Details, honest limits and the Sybil discussion: byte-mesh
[`docs/SE-PLACE.md`](../../byte-mesh/docs/SE-PLACE.md).

| Part | Status |
|---|---|
| Node side: record kind `se`, chain check against the maker's root (`mesh/attest_se.py`, `mesh/roots/se_roots.pem`) | built, tested with synthetic chains |
| Host helper: `python tools/se_place.py enroll` (reads the two certificates, signs the account's challenge, `POST /api/place`) and `python tools/se_place.py serve` (signs the beacon texts of every round) | built, **untested on hardware** |
| Raspberry Pi variant: the chip on I2C, `pip install cryptoauthlib` (needs the C library) | the recommended route; the Pi Zero 2 W runs the unchanged Python node |
| ESP32 variant: `python tools/se_place.py ... --esp32 PORT` with `tools/esp32_se.py` | host side built; the **ESP32 firmware command set (`se_info`, `se_chain`, `se_sign`) is not written** |
| WROOM-32SE module | its chip may be "TrustCustom" (no maker chain) and then holds no place; the node refuses it and says why |

Use a Trust&GO part (`ATECC608B-TNGTLS`); a plain `ATECC608B` is TrustCustom and useless here. Each device needs its **own
account** (an account has one place; one account on many chips is one place). Keep the account's balance small: its key
sits on the host's disk, only the place key is in the chip. Keep the node API on `127.0.0.1`, use SSH keys only, and
leave the BYTE neighbour port reachable.

## 7. Config file keys that matter

The file is JSON, read by `python -m mesh.node --config FILE`; the node writes some keys back.

| Key | Meaning |
|---|---|
| `name` | device name shown to contacts |
| `data_dir` | folder for all node data ([section 10](#10-data-directory-layout-and-safe-reset)) |
| `join_key` | optional hex string; without it the public link key (`PUBLIC_JOIN_KEY`, byte-mesh `mesh/network.py`) is used; nodes with different keys never link |
| `token` | secret the local interface requires in the header `X-Byte-Token`; make it long and random |
| `app_port` | local interface port, default `8480`, always bound to `127.0.0.1` |
| `listen` | list of neighbour listeners, each `{"host","port","kind"}`; default (added when the key is absent) `[{"host":"0.0.0.0","port":8481,"kind":"wifi"}]`; `[]` means none |
| `connect` | list of `{"host","port"}` neighbours to dial at start (fixed addresses) |
| `pause_relay` | `true` = relaying off (default for a fresh node); `false` = relay (and, with a chip, take part in rounds) |
| `wage` / `markup` | your price in percent of the 1:1 base (0 = free); set it in the app (Home, Relay card) where possible |
| `exit` | gateway to the internet: `{"active": true, "price": ...}`; works only while relaying is on |
| `relay_free`, `max_unpaid` | free relaying and how much unpaid work you tolerate |
| `route_lot`, `route_class` | use the route draw (default on in a `pay:traffic` network, otherwise off) and the wished speed class (`text`, `browse`, `video`) |
| `update_url`, `update_over_mesh`, `update_from`, `update_pub`, `update_dir` | update sources and publisher choice ([section 11](#11-updating)) |
| `network` | leave unset. `"testnet"` selects the old developer network |
| `core_only` | answer only the core API for foreign apps |

Never put the config or its token where others can read it. A node reads the genesis block that is bundled with its code
(`mesh/mainnet_genesis.json`) unless the data folder contains its own `genesis.json` (a lab or developer block): then that
one wins. Do not copy a `genesis.json` between machines of different networks.

## 8. Backup and recovery of keys

| Secret | What it is | Backup |
|---|---|---|
| **12 words** (or 24) | the account key: 12 words in the standard BIP39 English list derive the key (SLIP-0010); the node can show them to its own interface only (`GET /api/account/words`) | write them on paper at the start, keep them offline; they restore the account with `POST /api/account/restore` or the app's restore screen |
| `keys.json` in the data folder | the node's seeds, encrypted at rest (DPAPI on Windows, a device secret elsewhere) | a copy is only readable on the same device; the words are the real backup |
| The chip | a TPM, phone chip or secure element key never leaves the chip | not backed up, not recoverable: a lost chip is a lost place |
| `config.json` token (and a private `join_key`, if you set one) | the secret of the local interface (and of a private test network) | keep a copy; losing the token only means you set a new one |

Rules from the repository ([`RECOVERY.md`](RECOVERY.md)): the network stores nothing for you, the backup lives on your own
devices, a lost chip's coins are gone like cash, and the 12 words restore only the account, never the chip's own coin
vault. After a restore the node restarts and re-syncs its balance from its neighbours. Balances live on the ledger, not
on the device: with the words you have your account on any new device.

## 9. Ports

| Port | Use | Exposure |
|---|---|---|
| `8480/tcp` | local interface of the node (`app_port`) | `127.0.0.1` only; never forward it |
| `8481/tcp` | neighbour listener (`listen` default) | open it for neighbours; a relay nobody can reach relays nothing |
| `47471/udp`, `47472/tcp` | desktop chat discovery and link | private ranges (`10/8`, `172.16/12`, `192.168/16`, `169.254/16`) only |
| Bluetooth, hotspot, Wi-Fi Direct, sound | other ways between neighbours | per device settings |

## 10. Data directory layout and safe reset

The data folder holds two kinds of files:

| Kind | Files | When the network changes |
|---|---|---|
| **Network data** (belongs to one network id) | `ledger.json` and its journals (`ledger-*.journal`, `ledger.json.*`), `names.json`, `payments.json`, `counters.json`, `rounds.json`, `rounds_certs.jsonl`, `explorer_seen.json`, `genesis.json`, `tpm_bindings.json`, `events.jsonl`, `earn_days.json` | moved aside |
| **Device data** | `keys.json`, contacts, chats, shared pages, settings, `network.json` (the marker) | stays |

`network.json` names the network the files belong to. When a node starts with another network (a new build with a new block,
or a changed config) it moves every network file to `networks/<network name>-<time>/` **before it opens the ledger**.
Nothing is deleted, and moving the files back restores the old network. A TPM binding names its network and is not carried
over.

**Safe manual reset to zero:**

1. Stop the node (app: quit it; service: `systemctl stop byte-node`). A clean stop saves the ledger.
2. Back up your 12 words (already on paper) and copy `keys.json` and `config.json` somewhere safe.
3. Move, do not delete, the network-data files listed above into a folder of your own.
4. Start the node. It creates a fresh ledger for the block it carries and syncs from its neighbours. Balances come back
   from the network; your key is unchanged.
5. A phone's place is made again by the app. A PC's TPM binding names its network, so after a reset to another network bind the account again with `tools/tpm_helper/bind_purse.py` (stop every node and the app on that PC first); the binding then travels to the others by gossip.

Never delete `keys.json` without the words: it is your account.

## 11. Updating

Nobody holds a release key. Anybody may publish a version and anybody may rebuild it and sign that the same files come out;
every device decides itself whom to follow ([`../../byte-app/docs/UPDATE.md`](../../byte-app/docs/UPDATE.md)).

- Settings, Updates shows your version and any newer version with the publisher and who rebuilt it.
- **Install** is your tap; nothing installs by itself unless you switch on "Install recommended versions by itself" (only
  versions rebuilt with the same files by somebody you follow).
- A version that nobody you follow checked is marked "Not checked" and asks for a second confirmation.
- Updates travel over BYTE: free from a neighbour, at the byte price over relays.
- Headless nodes: replace the `byte-mesh` folder with the published version (compare its hash) and restart the service;
  keep your `config.json` and data folder.

A rule change needs a new network (a new genesis block): the old network keeps running by its old rules.

## 12. Monitoring

| What | How |
|---|---|
| Is the node up, which network, which round | `curl -s -H "X-Byte-Token: TOKEN" http://127.0.0.1:8480/api/status` : `network_id`, `network`, `rounds`, `place`, `clock`, `online`, `unit` |
| Explorer: devices, relays, supply, settled rounds, accounts, transactions | the app's Explorer, or `GET /api/explorer`; settled rounds appear as events like `Round 66 settled (certified): ...` |
| Do I hold a place | status `place` (kind and place id); no place means no pot share |
| Am I on the closing list | Explorer events and History: "Relay reward" lines for the round |
| Clock | status `clock` (`drift_s`, `warn`); the app says "Check this device's clock" |
| Stake | `GET /api/stake` |
| Logs | app: the data folder's log; service: `journalctl -u byte-node` |

Alarm on: `online` false for long, `clock.warn`, no new settled round for more than a few rounds, the node process exiting.
