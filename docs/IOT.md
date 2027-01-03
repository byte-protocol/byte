# Internet of Things on BYTE

Small devices (a sensor, a router, a vending machine, a charging post) can take part in BYTE even though they have no security chip. This chapter explains what they can do today, what needs a phone with a chip, how tiny amounts of data can travel, and where the limits are.

## Status levels

Every function and feature in this documentation carries exactly one of three levels. Nothing is called "working" without evidence.

| Level | Meaning |
|---|---|
| ✅ **working** | Really tested: on real devices, or by real tests that pass. |
| 🔧 **in development** | Code exists or was started, but it is not tested end to end. |
| 💡 **planned** | An idea only. No code yet. |

Status as of 2026-12-10. Today BYTE is a private prototype with test credit only.

---

## 1. What a small device can do: the collector

A device without a security chip (an ESP32, a router, a sensor, a vending machine) takes the **collector** role. In the code this is `Wallet::Collector` in `src/node.rs`. A collector can:

1. **Accept receipts.** A receipt is a signed payment note. The collector checks the signature, the network, that the receipt is addressed to its owner, and that it has not seen it before.
2. **Show them.** It displays what it has collected (count, sum, free space).
3. **Pass them on.** It keeps them safe, also across a restart.
4. **Hand them in later.** `hand_over_collection` gives all collected receipts to the **vault** of its owner. The vault is the one place that holds balance and signs.

A collector **cannot spend anything**. It has no account of its own. Asking it to pay is refused.

| Feature | Level | Evidence |
|---|---|---|
| Collector rule in the core: accepts only receipts for its owner, cannot spend, hands in to the owner's vault | ✅ working | `cargo test` on 2026-12-10: `collector_without_chip_cannot_spend_and_collects_only_for_its_owner` and `f4_collector_does_not_forget_handed_over_receipts` both pass |
| ESP32 collector firmware (USB serial): accepts, rejects a repeat, a receipt for another owner and a forged amount, refuses to pay, keeps receipts in flash over a restart, hands in, and the owner's vault accepts what was handed in | ✅ working | Checker program against the real board: all 15 of 15 checks passed (checker output, 2026-12-10) |
| OLED display on the ESP32 (start animation, status page with a big count, accept and reject messages) | 🔧 in development | Flashed and the 15 checks pass with it, but how it looks on the real display was only checked in a PC preview, not with a photo of the board |
| Collector forwards other people's data and earns relay credit | 🔧 in development | The core rules for relaying with prices run in the simulation; the ESP32 has no network path yet (see section 3) |

Honest limits of the ESP32 collector today: it holds at most **8 receipts** (flash space), the key of the node is created anew at each start, and after a hand-in and a restart it no longer remembers the handed-in receipts. The owner's vault catches such a repeat, because a vault accepts each receipt only once. There is no Secure Boot and no flash encryption yet.

## 2. Where a device with a chip is needed

Three things need a **security chip**: spending, signing, and protection against double spending. The reason is simple. A signing key and a counter in ordinary memory can be copied, and a copy can spend the same balance twice, offline, in two places. A chip keeps the key inside, never lets it out, and counts only forwards. So its receipts count immediately, even with no connection.

![A device with a chip spends, a small device only reports](whitepaper/img/iot-1-chip-flow.png)

*Sensor or ESP32 to a phone with a chip to the network. The small device reports and asks, the phone signs.*

| Feature | Level | Evidence |
|---|---|---|
| Receipt rules: a receipt with a chip proof counts at once, one without waits for an online check | ✅ working | In the core and its tests; the chip is **simulated** by a software vault |
| A real chip as the vault (Android hardware keystore or secure element) | 💡 planned | No code. Research report `docs/research/BUILT-IN-CHIPS-OFFLINE.md` |
| Phone with a chip next to a sensor, paying it for data | 💡 planned | No code |

What the research report found, in short:

- The only offline way to enforce a one-time spend with parts that already ship in phones is the Android single-use key (a key the chip itself destroys after one signature). BYTE would then count in coins that each have their own key.
- The **phone C** was measured with `adb shell pm list features`. It reports no single-use key (`keystore.single_use_key` and `keystore.limited_use_key` are missing, and so is StrongBox). It cannot do this.
- iPhone, Windows PC and feature phones: per documentation, not on the device and not verified.
- **A SIM card as the chip is ruled out.** Only the mobile carrier may load programs onto a SIM and grant an app access. (An earlier idea of using the SIM as the chip did not hold up.)
- Even on a suitable phone a gap remains: leaked manufacturer keys or broken chips allow counterfeit coins, and offline the receiver notices late.

So the chip route is a plan, not a feature. Today the vault is software and can be copied.

### Offline: collect now, hand in later

A collector does not need the chip itself. A customer's phone (with a chip) signs a receipt, the collector accepts it, and the owner's vault takes it over later.

![Collect offline now, hand in later](whitepaper/img/iot-2-collect-later.png)

*The collector keeps receipts safe. Only the owner's vault turns them into balance, and only once per receipt.*

Today this is shown with the ESP32 on a USB cable and a software vault. The wireless step between a customer's phone and a small device is the open part (section 3).

## 3. Ways for tiny amounts of data

A sensor reading or a receipt is small. A receipt is a few hundred bytes (three 32-byte keys and hashes, a counter, an amount and a 64-byte Ed25519 signature). It does not need a fast path, only a path.

| Path | Level | Evidence and notes |
|---|---|---|
| **USB serial** (ESP32 to a computer) | ✅ working | The 15 checks above run over it |
| **LAN / Wi-Fi** | ✅ working | Sending PC to the laptop over the LAN; measured 7 to 50 Mbit/s (whitepaper section 12). The ESP32 opens its own hotspot `BYTE-Mesh-<id4>` (relay to the PC over USB, `byte-mesh/mesh/esp32_bridge.py`, ✅ 11.12.) and since 12.12. serves a settings page on it (captive portal: Wi-Fi scan and join, name, relay and wage, hotspot, status, restart, factory reset; ✅ on a real phone A, `esp32/README.md` "Settings page") |
| **Bluetooth PAN** (IP over Bluetooth) | ✅ working | Between phone C, the laptop and PC, measured at 0.5 to 1.5 Mbit/s |
| **Bluetooth as its own BYTE link, BLE for small devices** | ✅ classic Bluetooth between computers · 🔧 BLE for small devices and phone to phone | Measured 2026-12-31: classic Bluetooth (RFCOMM) in the node between computers, measured 2026-12-31: link 65 s after the switch, 238-327 kbit/s, 1 BYTE payment in 286 ms. BLE only over a simulated link (byte-app `tools/ble_test.py` 27/27, 2027-01-01) |
| **Audible sound** (600 to 2150 Hz modem) | ✅ working | Five device pairs, byte-exact (the laptop to phone C, phone C to the laptop, PC speakers to the laptop, the laptop to PC, PC speakers to phone C; whitepaper section 12); not working: phone C to PC and the phone D phone D. It is audible |
| **Inaudible sound, 18 to 20 kHz** | 🔧 in development | **Measured today:** all tested devices can send up to 22 kHz, and the phone D receives only up to 18 kHz. So the band 18 to 20 kHz is usable by some pairs and not by others. The data link and the automatic band choice (try the high band first, step lower only if it fails) are still in development; a complete test of all device pairs is not documented yet. Audible tones are only the emergency fallback |
| **Data hidden in voice or music** (audio watermark) | 💡 planned, **experimental** | No code. Only a few bits per second are realistic, which would carry a signature (64 bytes = 512 bits, about 100 seconds at 5 bit/s) or a short receipt, but a whole receipt takes minutes. The rate is an estimate, not a measurement. Over a phone line it is unreliable, because the voice codec reshapes the sound |
| **Display or QR code** | 🔧 in development | QR works as a file transfer in the prototype; there is no camera loop yet. The ESP32 display shows status only, no QR code yet |
| **Phone call** (data over the voice line) | 🔧 in development | Simulated, no real call tested; see `docs/PHONE-AUDIO-INJECTION.md` |

Sound is attractive for small devices because nearly every device has a speaker and a microphone, and no pairing is needed. The inaudible band avoids disturbing people. It is short range and noisy, so it suits a handshake or a receipt, not streaming.

## 4. Examples

Each example says what works today and what is missing. None of these is a finished product.

**Vending machine.** A customer's phone pays and the machine only needs to see a valid receipt. The machine is a collector: it accepts the signed receipt, releases the drink and later hands the receipts in to its owner's vault. It never needs its own key to spend. ✅ the collector part works with the ESP32 over USB; 💡 the wireless link from the customer's phone (sound, BLE or QR) and the drink mechanics are not built.

**Charging station.** The same pattern, with meter data. The station collects receipts per charging session and the owner collects them later. It also works while the station is offline. 💡 planned. Only the collector part exists.

**A sensor that is paid for its data.** Somebody pays for readings, for example weather or air quality. A sensor alone cannot sign a payment, but it does not have to: it only collects the receipt of the buyer. The sensor needs a link to the buyer (LAN, Wi-Fi, sound). 💡 planned. Collecting works, the data-for-payment exchange does not exist yet.

**Connecting devices at home.** BYTE chooses the route among the home devices (LAN/Wi-Fi, sound, Bluetooth). ✅ working for PC, the laptop and phone C over the LAN and (on the five pairs above) sound; Bluetooth between computers is ✅ working (classic Bluetooth (RFCOMM) in the node between computers, measured 2026-12-31: link 65 s after the switch, 238-327 kbit/s, 1 BYTE payment in 286 ms); Bluetooth between phones and iOS are 🔧 in development. Small devices such as an ESP32 join as collectors, not yet over a wireless link.

## 5. Honest limits

- **Without a chip, a device cannot spend, sign or protect against double spending.** A collector can only collect. Receipts without a chip proof count fully only after an online check, so a purely offline sale is safe only when the buyer's phone has a chip.
- **No real chip is built in yet.** The vault is software and can be copied. Part of the phones in the world cannot do it at all (the research estimates fewer than a quarter in poorer countries, an estimate and not a measurement).
- **Energy.** Not measured. A collector on a battery has to listen, so it needs a duty cycle (sleeping most of the time). Sound and Wi-Fi cost more power than a wired link. 💡 planned, no measurement.
- **Range.** Sound and QR need metres at most. Inaudible sound is lost behind walls and clothes. LAN and Wi-Fi reach as far as the network does. Bluetooth reach was not measured for BYTE.
- **Memory.** The ESP32 holds 8 receipts. For busy places the hand-in has to be frequent.
- **Hidden data in voice or music** is experimental and slow.
- **Security of the device itself.** No Secure Boot and no flash encryption on the ESP32 yet, so someone with physical access can read or replace the firmware.
