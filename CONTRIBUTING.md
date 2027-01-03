# Contributing to BYTE

Thank you for looking at BYTE. The project is a prototype and not public yet; this page describes how the code is
organised and how changes are made, so that contributions fit from the first day the repositories open.

## The three repositories

| Repository | What lives there | Tests |
|---|---|---|
| `byte` | Rust protocol core (receipts, vault, reconciliation, simulation), ESP32 firmware, all concept and security documents, the whitepaper | `cargo test` |
| `byte-mesh` | The Python node: the reference implementation of links, relaying, pricing, ledger, confirmers, round reward, names, chat, calls, hosting, gateway | `python -I -X utf8 -m unittest discover -s tests` |
| `byte-app` | One shared user interface (`ui/`) with thin shells for Android (`platforms/android`), Windows/Linux/macOS (`platforms/desktop`, Rust) and the web app | `node tools/connect_test.js`, the `tools/*_test.py` scripts against a real node |

A change in behaviour usually touches the node and the app together, with the same version number in both.

## Rules that every change follows

1. **Documentation in the same change.** Whoever changes behaviour, a rule or the interface updates the documents in
 the same commit: the README of the repository, the matching `docs/*.md`, the status table (`byte/docs/STATUS.md`) and
 the changelog (`byte-app/CHANGELOG.md`). A pull request without its documentation is not complete.
2. **Status levels only with evidence.** ✅ working needs a passing test or a run on real devices named in the row;
 🔧 in development means code exists but is not tested end to end; 💡 planned means an idea. Nothing is called working
 without evidence.
3. **One version number.** `APP_VERSION_NAME` in byte-mesh `mesh/update.py` is the only version of every BYTE app and
 firmware. A release raises it once and adds a changelog entry. Versions stay below 1 until the public release.
 Every version that runs on the maintainers' devices is also a GitHub **pre-release** (tag `v<version>`, assets
 `byte-update.json`, `byte-android-<v>.apk`, `byte-windows/linux/linux-armv7-<v>.zip`); the app's **Test channel**
 takes pre-releases, **Stable** only finished releases. Code lands here once a day in one neutral commit (tested
 states only). No final release before the network launch.
4. **No caps, no special cases.** Rules of the money core (round reward, fees, staking, Sybil protection) are the same
 for everybody from round 0: no caps per account or line, no special accounts, no privileged keys, no phases with
 different rules. A proposal that needs one is sent back for a rule that does not.
5. **Core small.** The core is four layers (keys, link, relay + price, ledger). Everything else is a service above it
 (`byte/docs/LAYERS.md`); `byte-mesh/tests/test_layers.py` fails when a core module imports a service.
6. **Words.** *Relay* = pass on traffic for others (every device, also a hotspot). *Gateway* = the exit into the
 internet, always also a relay. *Share* = send something to a person. *Publish* = put a site, program or channel into
 the network. *Republish* = hold a copy of something somebody else published. *Online* = the internet; *on BYTE* =
 connected to the BYTE network.
7. **Plain English.** Documents and user-facing text are English, in short sentences, for readers who are not engineers.
 Amounts are shown in byte units (B, kB, MB … YB); counts are whole numbers without a unit.
8. **Nothing personal in the repositories.** No real names, device names, host names, addresses, private paths or
 screenshots of personal devices. Test devices are called PC, the laptop, phone A … E (`byte/docs/STATUS.md`).

## Running the tests

```
# Rust core
cd byte && cargo test

# Python node (fixed ports 1847x are used by a few tests; run one suite at a time)
cd byte-mesh && python -m pip install -r requirements.txt && python -I -X utf8 -m unittest discover -s tests

# App logic (no device needed)
cd byte-app && node tools/connect_test.js && node tools/units_test.js
```

Tests that need a real node start one themselves on 127.0.0.1. Tests never open a hotspot, play sound or send
anything to the internet.

## How a change is proposed

1. Open an issue that names the behaviour, the rule it follows or changes, and the evidence you will add.
2. Work on a branch; keep the change to the files it needs; do not move files around in the same change.
3. Add or update tests; update the documents (rule 1); raise the version only if the change ships.
4. Describe in the pull request what was tested where (tests, lab, real devices) and what was not.

## Security

Vulnerabilities are reported privately, see [`SECURITY.md`](SECURITY.md). Do not open a public issue for a security
problem before it is fixed.

## License

MIT (see `LICENSE`). By contributing you agree that your contribution is licensed under the MIT license. Authors are credited as «BYTE contributors».
