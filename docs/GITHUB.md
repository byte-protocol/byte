# GitHub presentation: topics, social preview, badges

Checklist for the day the repositories go public. Nothing here is live; it is a proposal for the maintainers.

## Repository descriptions (one line each, under 120 characters)

| Repository | Description |
|---|---|
| `byte` | Decentralized internet from the devices you own: relay, pay and get paid offline, fair launch, no premine. Rust core + docs. |
| `byte-mesh` | The BYTE node: mesh links, onion relaying with prices, offline-capable ledger, confirmers, round reward, names, hosting. Python. |
| `byte-app` | The BYTE app: one UI for Android, Windows, Linux, macOS and web. Chat, calls, wallet, internet over BYTE, relay for others. |

## Topics (GitHub allows 20)

`mesh-network` `decentralized-internet` `peer-to-peer` `p2p` `offline-payments` `offline-first` `local-first`
`relay-rewards` `internet-sharing` `hotspot` `onion-routing` `privacy` `proof-of-stake` `fair-launch` `depin`
`censorship-resistance` `rust` `python` `android` `esp32`

## Social preview image (1280 × 640)

Use `docs/ci/variants/b-network/application/readme-banner.svg` as the base: the BYTE word mark on the left, the
slogan **Not online. On BYTE.** as the headline, the one-liner *A decentralized internet built from the devices people
already own* below it, and the four-layer stack from `docs/layers.png` as a small graphic on the right. No device
photos, no screenshots of personal devices, no names. Export as PNG, under 1 MB, and strip metadata.

## Badges in the README

Static badges until the repository is public (status, start date, fair launch, languages). Once public, add the
workflow badge of the test action and the license badge (MIT, already in `README.md`); the other placeholders are in `README.md` as HTML comments.

## README checklist (per repository)

- [ ] Title and one-liner with the keywords in natural sentences (mesh network, decentralized internet, offline payments, relay rewards, p2p, privacy, fair launch, proof of stake)
- [ ] Table of contents at the top
- [ ] Status box with the three levels and the honest limits
- [ ] Quick start that works on a clean machine
- [ ] «How it works» with one picture (alt text!)
- [ ] Tokenomics in one table
- [ ] FAQ, Roadmap, Contributing, Security, License
- [ ] Every picture has an alt text that says what it shows
- [ ] No personal names, device names, host names, private paths, IPs or screenshots of personal devices
- [ ] Links between the three repositories are relative (`../byte-mesh/docs/…`) so they work in a monorepo checkout and can be rewritten to absolute URLs on release

## Release notes

The changelog (`byte-app/CHANGELOG.md`) is the source of the GitHub release text: one release per version, the
version name as the tag (`v0.71`), the changelog section as the body. No build artefacts from private machines are
attached; releases are built reproducibly and signed as described in byte-mesh `docs/UPDATE-OPEN.md`.
