# BYTE collector for the ESP32

Firmware for a device without a chip: it accepts receipts, keeps them in flash and later hands them over to the
owner's vault. It cannot spend anything (`Wallet::Collector` in the core). All rules come from `byte_core` (path
dependency on `..`, no copy): `Node::accept_receipt`, `hand_over_collection`, `transfer` (must fail).

Target: `xtensa-esp32-espidf` (std, ESP-IDF 5.3), Rust toolchain `esp` (espup). Build:
`ESP_IDF_SDKCONFIG_DEFAULTS=<abs. path>/sdkconfig.defaults cargo build --release` (required when the target directory
lies outside the project; otherwise `sdkconfig.defaults` is not applied and the stack is too small for checking the genesis).
Flash (the app is larger than 1 MB since Wi-Fi + BLE, so the own partition table is required; NVS stays at 0x9000):
`espflash flash --port COMx --chip esp32 -s 4mb --partition-table partitions.csv <program>`.

*Status levels: ✅ working (really tested) · 🔧 in development (code started, untested) · 💡 planned (idea only); legend in the [README](../README.md#status-levels).*

| Part | Level |
|---|---|
| Collector firmware and USB serial interface | ✅ working (15 of 15 checks on a real ESP32-D0WD-V3) |
| Display (SSD1306) | 🔧 in development (the device reports it and the code drives it; the picture has not been seen) |
| Ways to connect: Wi-Fi hotspot `BYTE-Mesh-<id4>`, BLE advertising `BYTE-<id4>`, switches + status (`ways`, `way`) | ✅ working (11.12.: hotspot seen by PC `netsh` and the laptop `iw`, BLE seen by PC `bleak` and the laptop `bluetoothctl`, switches survive a restart) |
| Relay hotspot TCP 8481 <-> PC (`send`, `frames`) | ✅ working (11.12.: the laptop in the hotspot -> ESP32 -> USB -> PC 3 of 3 frames and back 3 of 3, sha256 equal; 15:20: 64 kB node-link stream through `byte-mesh/mesh/esp32_bridge.py`, 65,536 bytes to the PC in 14.5 s, 32,768 back, 0 resent; no firmware change needed) |
| Wi-Fi station (`wifi_sta`), ESP-NOW | ✅ station working (12.12.: joined a phone hotspot from the settings page, got 192.168.43.235, page reachable there); 🔧 ESP-NOW receive needs a second ESP32 |
| Settings page over the own hotspot (captive portal, `src/portal.rs`, `src/portal.html`): Wi-Fi scan and join, device name, relay on/off and wage, hotspot open/password, ways, status, restart, factory reset; stored in NVS | ✅ working (12.12. on a real phone A, Android 11: joins `BYTE-Mesh-C937`, Android reports `CAPTIVE_PORTAL` and offers the page, page and API load, settings saved from the page survive a restart and a reflash, scan keeps the phone connected, rescue hotspot came back after 105 s without Wi-Fi, factory reset from the page) |
| Sound way | 💡 planned (no speaker or microphone on the board, reported as "not available") |
| LoRa | 💡 planned |
| Secure boot, flash encryption | 💡 planned |
| F5 hardening: chip-only headline sum, two-step hand over, no `init` over stored receipts | ✅ working (11.12. on the device; the verifier still expects the old one-step hand over: 13 of 15, the 2 "empty after hand-over" checks pass after `hand_over_done`) |

## Interface (USB serial, 115200, one JSON line per command and reply)

| Command | Effect |
|---|---|
| `{"cmd":"init","setup":{"owner":AccountId,"genesis":Genesis}}` | set owner and network (the genesis is checked), stored in flash; refused while receipts are stored (hand over first) |
| `{"cmd":"accept","receipt":Receipt}` | check (signature, network, recipient, replay, double spend) and collect; reply `chip` = from a confirmed chip |
| `{"cmd":"status"}` | count, `sum` (only receipts from a confirmed chip or the genesis), `sum_unchecked` (without a chip: not money until the owner's online check), role, free heap, detected display |
| `{"cmd":"hand_over"}` | hand out all collected receipts (read only, nothing is deleted) |
| `{"cmd":"hand_over_done","count":N}` | delete them after the owner stored them; `N` must equal the count from `hand_over` |
| `{"cmd":"pay"}` | counter-test: a collector must not pay |

| `{"cmd":"ways"}` | every way with `allowed`, `status` (off / on / connected / not available), `peers`, `detail`; plus `id`, `ssid`, `ble_name`, `relay_port` |
| `{"cmd":"way","id":ID,"on":bool}` | allow or forbid a way (wifi_sta, wifi_ap, ble, espnow, serial, sound), stored in flash; serial stays on |
| `{"cmd":"wifi_sta","ssid":S,"pass":P}` | network for the station way (empty ssid clears it) |
| `{"cmd":"send","data":S}` / `{"cmd":"frames"}` | relay: send a frame to the hotspot's TCP clients and over ESP-NOW / fetch frames that came in over them |
| `{"cmd":"scan"}` | starts a background scan (one channel at a time, see below) and answers with what is known so far plus `scanning`; ask again until `scanning` is false; each network has `secure` and `byte` (name starts with `BYTE-`) |
| `{"cmd":"join","ssid":S}` | join another BYTE hotspot seen in the last scan: no password when it is open, else the computed one (HOTSPOT.md); switches the station way on |
| `{"cmd":"name","name":S}` | device name (at most 24 characters, empty = factory), shown on the page and in `status` |
| `{"cmd":"relay","on":bool,"free":bool,"markup":0..100}` | pass other people's frames on (client <-> client, client <-> ESP-NOW; the owner's cable always gets them), and the wage: free, or 1 BYTE per byte plus `markup` %; factory off, 1 % |
| `{"cmd":"hotspot","open":bool}` | own hotspot open (factory) or with the computed BYTE password |
| `{"cmd":"portal_state"}` | everything the settings page shows in one answer (version, id, name, unlock, uptime, heap, collector, relay, station, hotspot, ways) |
| `{"cmd":"unlock"}` | unlock the settings page for 15 minutes (cable only; the BOOT button and power-on do the same) |
| `{"cmd":"restart"}` | restart after the reply |
| `{"cmd":"factory_reset"}` | forget ways, Wi-Fi, name, relay and hotspot mode, then restart; receipts and the owner setup are kept |

Over the hotspot (TCP port 8481, one JSON line per command) only `status`, `ways` and `accept` are answered;
setup, hand over and switches need the cable. A line without `cmd` is a frame and is relayed.

## Settings page (captive portal, `src/portal.rs`, `src/portal.html`)

Join the hotspot `BYTE-Mesh-<ID4>` (open) with a phone: the hotspot's DHCP names the ESP32 itself as DNS server, the
small DNS responder answers every name with `192.168.71.1`, so the phone's connectivity check lands on the HTTP server,
which answers every unknown path with a redirect to `http://192.168.71.1/`; Android then shows "sign in to network" and
opens the page (12.12.: Android reports the capability `CAPTIVE_PORTAL`). The page is also at `http://192.168.71.1/`
when typed, and at the station address when the ESP32 has joined a Wi-Fi.

- One code path: every button on the page is one JSON command (table above) handed to the main loop through a channel
 (`POST /api/cmd`), `GET /api/state` is `portal_state`, `GET /api/scan` is `scan`. The page may send only the commands
 in `PORTAL` (main.rs): no setup, hand over or frames.
- Cards: Wi-Fi (scan, pick a network, password only where needed, BYTE hotspots join without one, forget), BYTE (pass
 data on and earn with the wage pills Free / 0 / 1 / 2 / 5 / 10 / 20 / 50 %, own hotspot on/off and open/password,
 join Wi-Fi, Bluetooth, chip to chip), device name (chips or own text), status (version, id, uptime, memory, display,
 receipts, every way), restart and factory reset (two taps). English, glass look, phone width, no outside resources.
- Never locked out: with the hotspot switched off and no Wi-Fi joined for 90 s the hotspot comes back by itself
 (`rescue`, not saved; the page says so); a BOOT press brings it back at once; the owner's cable always works.
- Who may change things: anyone near an open hotspot can open the page, so changing is allowed only while the device is
 *unlocked*: 15 minutes after power-on, after a press of the BOOT button, or after `unlock` over the cable. Locked, the
 page shows everything and says what to do.
- Scan: a full 13-channel scan in one go (about 2 s off the hotspot's channel) made the phone drop off the hotspot
 (12.12.); the scan now runs in the background one channel at a time (40-100 ms, 150 ms pause), the phone stays.
- With the hotspot on, Wi-Fi runs as station + access point (`Mixed`) even without a network, so scan and join work;
 it connects only when the station way is allowed and a network is set. Joining a router moves the hotspot to the
 router's channel (clients reconnect once).
- Flash: `settings` (JSON: name, relay_on, relay_free, relay_markup, ap_open) next to `ways`, `sta`, `cfg`,
 `collection`; `CONFIG_LWIP_MAX_SOCKETS=16` in `sdkconfig.defaults` (relay listener + 4 clients + HTTP + DNS).
- Free heap with Wi-Fi + BLE + HTTP server: about 42-50 kB (was about 240 kB before the radio ways).

Replies carry `"ok": true/false` and, on failure, `"error"`. At startup the device sends `{"ready":...}` with `"version": "0.5"` (the one BYTE version, `APP_VERSION_NAME` in byte-mesh
`mesh/update.py`, read by `build.rs`; byte-mesh must lie next to byte or `BYTE_MESH=<path>`); stored
receipts are presented to the core again for checking.

## Ways to connect (`src/ways.rs`)

- Chip id: factory MAC, device-specific half first (`c9374c943cc6` on the test board); `id4` = its first 4 characters.
- Hotspot after the shared contract (`byte-mesh/docs/HOTSPOT.md`): `BYTE-Mesh-<ID4>`, **open** by default (since
 12.12.); the settings page can switch it to
 WPA2 with the computed passphrase `"bytemesh-" + sha256("BYTE-Mesh-v1|" + ssid)[:16]`. Channel 6, up to 4 clients,
 the ESP32 is 192.168.71.1 and names itself as DNS server (settings page).
- BLE: scannable advertising `BYTE-<ID4>`, scan response with the BYTE service UUID `42595445-4d65-7368-0001-000000000001`
 (no GATT link yet).
- ESP-NOW: broadcast beacon `BYTE1|<id>` every 5 s, frames `BYTEF|<data>`; peers seen in the last 60 s count.
- Driver logs are switched off after start (they would mix into the JSON lines).

## Display

OLED SSD1306 128x64 (I2C), monochrome. Drawing code without hardware in `src/images.rs`, driver in `src/display.rs`;
fonts from `u8g2-fonts`, icons as 9x9 pixel patterns.

- Start: the BYTE mesh slides in, the wordmark is revealed, line, "Collector", "On BYTE."; the display fades in via the contrast.
- Page 1 status: large number (collected receipts), sum, slots x/8 as a bar. Page 2 device: role, sum, display, free memory. Page 3 brand.
- Header row: icons connection (inverted = USB active), radio (crossed out: no radio way on, inverted: a peer is connected), collector (inverted = holds receipts), way text (`A<n>` hotspot clients, `B` BLE, `N<n>` ESP-NOW peers, `W` station joined), page dots.
- BOOT button: next page (sliding transition); at startup it skips the intro, during a notice it closes it.
- Incoming from a confirmed chip: notice with check mark, ring, amount, short ID, sum. Without a chip: "?" and "Not paid yet", the amount is not added to the large sum. Rejection: wobbling cross and the reason (word wrap).

Pins and address are found by trial at startup (5/4, 21/22, 4/15 with reset 16; address 0x3C/0x3D); if the
display is missing, the firmware runs without one. The logo bitmap (`src/logo.bin`) is made with `tools/build_logo.py`.
Preview on the PC with the same drawing functions: `../esp32-preview` (`cargo run --release -- FOLDER`, raw images 128x64).

## Test

`../esp32-verifier` creates real receipts signed by the software chip and plays them against the device:
setup, accept, replay, wrong recipient, forged amount, paying forbidden, restart (flash keeps them),
hand-over, acceptance by the owner's vault. Usage: `byte-esp32-verifier COMx`.

## Limits (as of 2026-12-10)

- At most 8 receipts in the collector (NVS space); after that "collector full, please hand over".
- After a hand-over and a restart the collector no longer knows the handed-over receipts (replay protection ends there; the owner's vault catches them).
- The node key is generated anew on every start. The radio ways relay frames, but the core `Transport` of the collector is still the cable only.
- No secure boot, no flash encryption.
