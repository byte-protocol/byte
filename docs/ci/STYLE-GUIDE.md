# BYTE · Style guide (draft, 3 variants)

*Reference page, not a feature: no status level applies. Features are listed with their level (working, in development or planned) in the README.*

As of 2026-12-10. All variants side by side: `overview.html` (light/dark follows the system setting).
Once a variant is chosen, it is carried into the app design (`docs/app/`) and the private GitHub docs; the other two are archived.

## Common direction

BYTE is a balance that moves offline from device to device, like cash, signed by the secure chip. The identity should feel the same way: **modern, simple, calm, slightly glassy**, not futuristic, no crypto kitsch.

| Rule | Implementation |
|---|---|
| Motif | Flowing data streams between points (devices). Lines are soft, never zigzag. |
| Glass | Round disc with a gradient, a soft highlight at the top left, a light edge and a gentle shadow. No hard reflections. |
| Round | Logo, app icon, buttons and icon tiles are circles; cards use a large radius (24–36 px). |
| 3D feel | Only through light and shadow, never through perspective or extrusion. |
| Icons instead of text | Main actions as round icon buttons (Pay ↗, Receive ↙, Relay ∿). Text only for amounts and short hints. |
| Forbidden | Coins, a "B" in a circle, rockets, moon, neon green on black, chain links, real names. |
| Backgrounds | Calm flow lines at 15–30 % opacity, never more than 7 lines. |

Clear space around the logo: at least ½ the diameter of the logomark. Minimum logomark size: 24 px (screen) or 8 mm (print). Below 24 px, use the logomark without the side streams.

## Variant A · Current

Three data streams flow through a glass disc; the middle one connects two points (sender and recipient). Closest to the original brief of 2026-12-10.

| Role | Hex |
|---|---|
| Deep (dark background) | `#0B1E2D` |
| Panel | `#14324A` |
| Main color | `#1FA8C0` |
| Stream light | `#5BE0D0` |
| Accent | `#8FD3FF` |
| Glass | `#E8F4F6` |
| Paper (light background) | `#F5F9FA` |
| Ink (text) | `#0F2230` |

Logomark gradient: `#1FA8C0` → `#5BE0D0`. **Why:** cyan/aqua, like light in a glass fiber and flowing water: data in motion, calm. Deep blue carries trust; light aqua means "valid/arrived".

Typeface: **Manrope** 700 (titles, wordmark, amounts) + **Inter** 400/500 (text).
Icons: white line, 1.8 px, on a glass tile in the brand gradient.

## Variant B · Network

**Default since 2026-12-10.** The apps show Network by default; Current and Handover can be chosen in the settings.

Three devices as points, joined by arcs; one arc carries a pulse (dashed mint). It emphasizes relaying (ESP32, router, TV).

| Role | Hex |
|---|---|
| Deep (dark background) | `#101633` |
| Panel | `#26357F` |
| Main color | `#5B7CFA` |
| Stream light | `#4FE3B0` |
| Accent | `#A9B8FF` |
| Glass | `#EEF1FF` |
| Paper (light background) | `#F7F8FC` |
| Ink (text) | `#141A33` |

Gradient: `#4A63E8` → `#4FE3B0`. **Why:** indigo for technology and reliability, mint for the pulse in the network; the gradient shows the handover from device to device.

Typeface: **Space Grotesk** 600 + **IBM Plex Sans** 400. The most technical-looking of the three.
Icons (since 2026-12-10): in the style of "Current", a white 1.8 px line on a round glass tile in the network gradient `#4A63E8` → `#4FE3B0`, with a highlight at the top left and a light edge. The earlier duo icons (line in surface blue on white glass, mint dot) are kept in `variants/b-network/archive-icons-duo/`.

## Variant C · Handover

A stream comes from a hand, runs through the chip (rounded square with a warm dot) and moves on: the signed receipt.

| Role | Hex |
|---|---|
| Deep (dark background) | `#18302E` |
| Panel | `#1F6F66` |
| Main color | `#2FA596` |
| Stream light | `#7FDCCB` |
| Accent | `#F2A65A` |
| Glass | `#F1EADC` |
| Paper (light background) | `#FBF7F0` |
| Ink (text) | `#1E2626` |

Gradient: `#1F8A7E` → `#7FDCCB`. **Why:** petrol green like an oasis, sand like paper and desert (offline), apricot as the warm dot for the signing chip. Closest to the feel of cash.

Typeface: **Sora** 600 + **DM Sans** 400.
Icons: 2.1 px line in petrol on a sand-colored glass tile.

## Typefaces and licenses

All six typefaces are under the **SIL Open Font License 1.1** (free for commercial use; embedding and redistribution allowed; just not to be sold on their own). Source: github.com/google/fonts; license texts are in `fonts/*-OFL.txt`. In logos and mockups the text is converted to paths, so the files need no installed typeface.

## Trademark check (brief, not legal advice)

- "Byte" is a very common term (ByteDance, Bytes Technology, Obyte, Byte dental aligners, an earlier Byte app, BYTE magazine).
- **Closest match:** Byte Federal, Inc. (USA, bitcoin ATMs) with the marks BYTEFEDERAL, BYTEWALLET (filed 2025) and BYTECONNECT (registered 2025-10-14, class 36, payment terminal). That is the same industry: the word "BYTE" alone for payments is prone to collisions and weakly protectable.
- The logomarks avoid familiar shapes: no "B" in a circle (Bitcoin), no note bars (ByteDance/TikTok), no coin, no Byte Federal orange.
- **Before any public launch:** search the EUIPO, WIPO Global Brand Database and USPTO registers (classes 9, 36, 38, 42); preferably file a word-and-figure mark or add a qualifier (e.g. "BYTE Network").
- Not checked: the official registers directly, only a web search (Justia trademark extracts, company sites).

## Files

```
docs/ci/
 overview.html overview of the 3 variants (light/dark)
 STYLE-GUIDE.md this guide
 source/ci_build.py generates all SVG + PNG (python ci_build.py)
 source/overview_build.py generates overview.html
 fonts/ 6 typefaces + OFL license texts
 variants/<a-current|b-network|c-handover>/
 logo/ logomark, logo-light, logo-dark, app-icon-round, icons (each .svg + .png)
 application/ app-start, readme-banner, business-card (front + back), social-avatar (each .svg + .png)
 variants/b-network-alternatives/ three alternative network logomarks + build_alternatives.py
```

Rebuild: `cd docs\ci\source` and `python ci_build.py`, then `python overview_build.py` (needs fontTools and Playwright).
