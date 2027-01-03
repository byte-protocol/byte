# Injecting Audio into a Phone Call (No Root)

As of 2026-12-10. Question: can the BYTE modem (600-2150 Hz) get into the voice channel of an ordinary GSM/VoLTE call without root?
Short answer: **Yes. The earlier assumption in the whitepaper was too strict.** Not through an app API, but through Bluetooth hands-free (HFP).

*Status levels: ✅ working (really tested) · 🔧 in development (code started, untested) · 💡 planned (idea only); legend in the [README](../README.md#status-levels).*

**Level:** 🔧 in development: feeding the modem into a call through Bluetooth hands-free. The analysis is read-only; no call was made and no tone was sent through the link yet, so nothing here is ✅ working.

**Test bench (2026-12-10, read practically, no call made):**
- Correction: the first version said the Linux laptop offered no hands-free role. That was wrong (my output was truncated). `bluetoothctl show` on the laptop lists **Handsfree (0000111e)** and Handsfree Audio Gateway; BlueZ 5.85, PipeWire 1.6.2.
- The phone C is **already** connected to the laptop over Bluetooth (`bluetoothctl info`: Connected yes, Headset AG, Handsfree AG), and the phone C's HFP service reports the laptop (alias "keyboard", AA:BB:CC:00:01:01) as a connected hands-free device; it briefly set up an SCO audio link (`dumpsys bluetooth_manager`, state AudioOn, then back to Connected). So the hands-free path from phone to computer really exists.
- Limit: PipeWire on the laptop offers only the profile "audio-gateway" (and "off") for the phone C, no headset head-unit profile. For that, a WirePlumber file `bluez5.roles = [ a2dp_sink hfp_hf hsp_hs ]` would have to be created and wireplumber restarted. The safeguard on the laptop refused this (a change on the device needs the owner's approval). So **no** audio attempt.
- Windows PC: Windows has endpoints "Hands-Free HF Audio" for the phone C (8 kHz = CVSD, driver bthhfenum.sys, status OK; `tools/phone.py devices`). My first version, claiming Windows has no hands-free role toward phones, was therefore wrong. But Windows does not yet report a phone line (`lines: []`); according to a note of 2026-11-16, Windows connects HFP only after setup in Phone Link.
- Not done: a call. No phone E reachable (phone D unauthorized/offline over adb); audio only through HF endpoints allowed.
- Open measurement goal: feed a continuous tone of 600/1200/2150 Hz as a file into the SCO link and measure it at the other end of the line.

## 1. Bluetooth HFP (best route)
- The phone is the **Audio Gateway (AG)**, the computer is the **Hands-Free device (HF)**, like a car radio. The call runs normally over the mobile network, the audio goes over an SCO link to the computer and back. The computer's audio becomes the uplink. This is the standard hands-free route and needs **no app and no root** on the phone; every Android and iPhone with car hands-free can do it.
- Codec: CVSD = 8 kHz, bandwidth up to about 4 kHz; mSBC = 16 kHz (HFP 1.6, wideband). The 600-2150 Hz band lies in both. Latency (around 30-100 ms) is no problem for a modem with framing and error correction. The bottleneck remains the network codec (AMR-NB/-WB, EVS), which the simulation already covers (0 of 24 frames lost at 15 dB).
- Risks: on the BT route the phone may switch on echo/noise suppression and voice activity detection (DTX), which dampen continuous tones. That is the real measuring point for the actual test; continuous-tone attenuation must be measured.
- **Laptop (Linux):** BlueZ + PipeWire (WirePlumber) support the HF role (`bluez5.roles` with `hfp_hf`, backend `native`; alternative oFono). PipeWire docs: https://pipewire.pages.freedesktop.org/wireplumber/daemon/configuration/bluetooth.html ; BlueALSA HF role: https://github.com/arkq/bluez-alsa/wiki/Using-BlueALSA-with-HFP-and-HSP-Devices mSBC in the native backend used to be an open issue (https://gitlab.freedesktop.org/pipewire/pipewire/-/issues/546), but CVSD is enough. Not checked: whether PipeWire 1.6.2 with hfp_hf serves the phone cleanly as an HF (configuration open, see test bench). The chip serves in parallel as a keyboard for the iPhone and already keeps the phone C connected.
- **Windows PC:** has hands-free HF endpoints to the phone C (see test bench); the phone line is still missing.
- **Phones:** phone C (Android) and phone D (EMUI) are both AG-capable. Not checked on the device.

## 2. Cable / adapter
- Analog (the phone C has a 3.5 mm jack): the phone sees a headset (TRRS CTIA), PC sound card line-out/mic-in through a small cable with a level divider. Works without software on the phone, but needs a cable (nothing bought).
- The phone D has USB-C only: only phone-as-host with a digital headset device; a PC does not appear as a USB audio headset (except with gadget Linux). Awkward, Bluetooth is better.

## 3. Android APIs without root
- `AudioRecord` with VOICE_UPLINK/VOICE_CALL needs `CAPTURE_AUDIO_OUTPUT` (system apps only), and it can only capture, not inject.
- `AudioPlaybackCapture` records app audio, injects nothing.
- `InCallService`/`ConnectionService`/Telecom: for own VoIP calls or the default phone app; mobile calls have no audio input for third parties. The Telecom API only routes (speaker/BT), no injection: https://developer.android.com/develop/connectivity/bluetooth/ble-audio/telecom-api-managed-calls
- Accessibility: no audio access.
- Acoustic: phone on speaker, a second device/computer with speaker and microphone next to it. This works in principle (acoustic coupler), but the phone's echo cancellation and noise filter and room noise make it unreliable. A stopgap only.
- Conclusion: **no** pure app solution without root. The assumption held for apps, not for Bluetooth hands-free.

## 4. iPhone
Same: HFP-AG is built in, a Linux HF computer can conduct the call. Apps (CallKit) cannot send audio into a mobile call. Acoustic as on Android.

## 5. Legal (brief, not legal advice)
Own calls between own numbers with an own device are unproblematic; listening in on or recording third parties is a criminal offense in most jurisdictions. Bluetooth transmitters need CE/conformity marking; a software modem in your own computer does not. Providers' terms may treat sustained data over the voice channel as abuse: not checked.

## Recommendation / next step
Bluetooth HFP with the laptop (or a Linux computer with a second BT stick) as the hands-free device, calls only between the owner's own numbers; first feed a continuous tone of 600/1200/2150 Hz as a file and record it at the other end, then the modem.

## Re-check 2026-12-10
- Laptop: no WirePlumber configuration present (`~/.config/wireplumber` missing, `/etc/wireplumber` missing), WirePlumber 0.5.13, `pw-dump` shows 0 HFP entries; neither oFono nor hsphfpd nor bluealsa installed. Connected are the phone C (60:D8:9C:94:58:CD) and an iPhone. So the HF role is not active; a test needs exactly one new file `~/.config/wireplumber/wireplumber.conf.d/hfp-hf.conf` with `monitor.bluez.properties = { bluez5.roles = [ a2dp_sink hfp_hf hsp_hs ] }` plus a restart of wireplumber (removable without a trace).
- Windows route: according to the phone notes (2026-11-16), the phone C sets up HFP to the PC and Windows drops it at once; without setup in Phone Link it does not work. Today `phone.py devices` reports "No hands-free endpoints", `lines: []`. No call possible without the owner's setup on the PC.
- Still **not measured**: audio in a call. Status of the statement "possible without root": reasoned assumption, not tested.
