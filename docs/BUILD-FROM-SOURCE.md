# Build BYTE from source and verify it

This page shows how to build every part of BYTE yourself, run the tests, and compare your files byte for byte with the
published ones, so that you do not have to trust a binary. It lists only commands that exist in the repositories as of
this writing; paths are relative to the repository named in each section. Joining the network: [`JOIN.md`](JOIN.md);
verifying the genesis block: [`GENESIS-PROCEDURE.md`](GENESIS-PROCEDURE.md).

Contents: [1. The pieces](#1-the-pieces) · [2. Requirements](#2-requirements) · [3. The node (Python)](#3-the-node-python) ·
[4. The desktop app (Rust)](#4-the-desktop-app-rust) · [5. Linux x86-64 and ARM](#5-linux-x86-64-and-arm) ·
[6. The Android APK](#6-the-android-apk) · [7. Tests](#7-tests) · [8. Reproduce and verify the hashes](#8-reproduce-and-verify-the-hashes) ·
[9. Network key](#9-the-network-key-and-the-genesis-block)

## 1. The pieces

| Repository | What | Language |
|---|---|---|
| `byte-mesh` | the **node**: links, onion relaying, ledger, rounds, rewards, staking, names, update, the local interface | Python 3.10+, standard library plus `cryptography` |
| `byte-app` | the **app**: one shared interface (HTML/CSS/JS) and thin shells per platform: desktop shell (Rust, `tao` + `wry`), Android shell (Java, no Gradle), iPhone shell (Swift, CI only) | Rust, Java, JavaScript |
| `byte` | the project documents, the Rust reference core (`src/`, `tests/`), module examples | Rust |
| `byte-protocol` | protocol description | text |

The app runs the node on the device: the desktop shell starts `python` with the node code folder `mesh-code` next to the
program; on Android the node's Python runtime is packed into the APK. One version name for all: `APP_VERSION_NAME` in
`byte-mesh/mesh/update.py`.

## 2. Requirements

| For | You need |
|---|---|
| Node and tests | Python 3.10 or newer; `python -m pip install -r requirements.txt` (`cryptography` is required; `numpy` and `reedsolo` for the phone-call path and its tests; `Pillow` and `wasmtime` optional) |
| Desktop app | Rust toolchain (`cargo`); on Linux `libwebkit2gtk-4.1-dev`; Python for running the node |
| Linux files without a Linux machine | Docker |
| Android APK | JDK 17 (`jdk-17.0.20.1+1`), Android SDK build-tools 35.0.0 and platform android-34, in one folder named by `ANDROID_TOOLS`; the Python-for-Android files that `platforms/android/node_runtime.py` pins by SHA-256 |
| App tests | Python `playwright` with Chromium, Node.js |

## 3. The node (Python)

```
git clone <byte-mesh repository>
cd byte-mesh
python -m pip install -r requirements.txt
```

There is nothing to compile. Run a node with a config file (keys that matter are in [`NODE-OPERATION.md`](NODE-OPERATION.md)):

```
python -m mesh.node --config CONFIG.json
```

It serves the local interface on `127.0.0.1:8480` (`app_port`) and listens for neighbours on `8481` (the default when the
config has no `listen`). A node-only start is enough to be a relay, a gateway or a server.

Cut or check a genesis block (rules in [`GENESIS-PROCEDURE.md`](GENESIS-PROCEDURE.md)):

```
python -m mesh.fairnet check mesh/mainnet_genesis.json
python tools/supply_check.py
```

## 4. The desktop app (Rust)

```
git clone <byte-app repository>        # next to byte-mesh: the build reads the version from ../byte-mesh/mesh/update.py
cd byte-app/platforms/desktop
cargo build --release
```

Result: `target/release/byte-app` (`byte-app.exe` on Windows). Install it with the node code in one place without
administrator rights:

```
python tools/install_desktop.py --exe PATH/byte-app[.exe] --mesh PATH/byte-mesh
```

This puts the program and a copy of the node code (`mesh-code`) under `%LOCALAPPDATA%\BYTE` (Windows) or
`~/.local/opt/byte` (Linux). The app finds Python on the `PATH` (override: environment variable `BYTE_PYTHON`) and
starts the node with it. Other environment variables: `BYTE_DATA` (data folder), `BYTE_NAME`, `BYTE_NODE`, `BYTE_LITE=1`;
`byte-app --service` runs without a window.

macOS is built by CI only (unsigned `BYTE.app`); iPhone is a CI simulator build. Neither has run on a real device.

## 5. Linux x86-64 and ARM

| Target | Command (in `byte-app`) | Result |
|---|---|---|
| Linux x86-64 in Docker (Ubuntu 22.04) | `python tools/build_linux_docker.py OUT` | `OUT/byte-app` |
| Linux x86-64 locally | install `libwebkit2gtk-4.1-dev`, then `cargo build --release` in `platforms/desktop` | `target/release/byte-app` |
| Linux ARMv7 (Alpine, musl, 32-bit boards and small Linux phones) in Docker under QEMU | `python tools/build_linux_arm_docker.py OUT` | `OUT/byte-app` |
| `.deb` | `sh platforms/desktop/linux/deb-build.sh PROGRAM [FOLDER]` | a Debian package; its install step opens only the BYTE ports for private networks |

64-bit ARM boards: no prebuilt GUI target is documented. Run the Python node from source (section 3); it is pure Python
and runs unchanged (the `wasmtime` package, needed only to host programs, may have no wheel for your platform and is
optional).

## 6. The Android APK

No Gradle: the build uses `aapt2`, `javac`, `d8` and `apksigner` directly.

```
export ANDROID_TOOLS=<folder that contains jdk-17.0.20.1+1 and sdk>
export BYTE_KEYSTORE=<your keystore> BYTE_KS_PASS=<password> BYTE_KS_ALIAS=<alias>
sh platforms/android/build.sh
```

Outputs in `platforms/android/build/`: `byte-app-unsigned.apk` (aligned, before signing: **the file every rebuilder
compares**) and `byte-app.apk` (signed with **your** key). Android allows one signing key per app id, so your signed APK
differs from the publisher's by design; the unsigned APK must match. Optional variables: `BYTE_APP_ID` (another id makes
another app that installs next to the first; the default is `org.bytenet.app`), `BYTE_FLAVOR=full|core|app` (default
`full`, the BYTE app with the node), `BYTE_MESH` (path to `byte-mesh`).

**Round reward on a phone:** a hardware place needs the key attestation to name the app id `org.bytenet.app`. A build with
another app id relays and pays, but holds no place.

## 7. Tests

| What | Command | Where |
|---|---|---|
| Node unit suite | `python -I -X utf8 -m unittest discover -s tests -t .` | in `byte-mesh` |
| One module | `python -I -X utf8 -m unittest tests.test_reward -v` | in `byte-mesh` |
| Issuance control values | `python docs/issuance-rule.py` | in `byte` (needs matplotlib for the picture; the integer checks run first) |
| Genesis block | `python -m mesh.fairnet check FILE` | in `byte-mesh` |
| App interface against real nodes | `python tools/run_app_tests.py` (list: `--list`; some only: `--only finder_test,names_test`) | in `byte-app`; needs Playwright, Node, and the `byte-mesh` and `byte` checkouts as siblings (or `--mesh DIR`, `--byte DIR`) |
| Rust reference core | `cargo test` | in `byte` |

The tests start real nodes on fixed ports of your machine; run them on a spare machine or with nothing else on
`8480`/`8481`. Tests that need a second device or a real phone are not run by default and are listed by `--list`.

## 8. Reproduce and verify the hashes

Two builds of the same commits give the same bytes, if the toolchain is the same. The tools:

| Tool | Use |
|---|---|
| `byte-mesh/tools/source_archive.py` | one tar with the committed files of `byte-app` and `byte-mesh` at two commits (names sorted, times = commit times): same commits give the same archive hash. Example: `python -I -X utf8 tools/source_archive.py --app ../byte-app --app-commit <c> --mesh . --mesh-commit <c> --out src.tar` |
| `byte-app/tools/repro_build.py` | builds from frozen commits in fresh work folders: `python tools/repro_build.py --app-commit C --mesh-commit C --work DIR --out DIR [--what apk,win,x86]`. Writes `byte-app-unsigned.apk`, `byte-app.apk`, `byte-app.exe`, the zip bundles, `build.json` and `SHA256SUMS` |
| `byte-app/tools/repro_compare.py` | `python tools/repro_compare.py A B` compares two `out` folders or two `SHA256SUMS` files; exit 0 only if every file both sides have is the same |
| `byte-mesh/tools/rebuild_note.py` | your node signs "I built this version and got these files" and spreads it; devices that follow you see "rebuilt by ..." |

What must be equal for equal bytes: the same commits; the same toolchain (JDK 17.0.20.1, build-tools 35.0.0, android-34,
the pinned Python-for-Android files, the same `rustc` for Windows, the same Docker image for Linux). A different compiler
gives a different file; say so in your rebuild note. The signed APK differs by design; compare the unsigned APK, the
desktop programs and the zip bundles. Every step takes `SOURCE_DATE_EPOCH` (the newest commit time), so no build date or
local folder name is in the files.

Steps for the published release:

1. Fetch the source archive and check its SHA-256 against the announcement.
2. Extract it or check out the two commit ids named in the announcement.
3. Run `repro_build.py` with those commits and compare with `repro_compare.py` against the published `SHA256SUMS`.
4. Check the genesis block as in [`JOIN.md`](JOIN.md) section 3.2, and that `mesh/mainnet_genesis.json` in your tree has the
   same hash as the published block.

## 9. The network key and the genesis block

- The node needs a **link key** to complete link handshakes. Since 0.133 every build uses the **public link key**
  `PUBLIC_JOIN_KEY` in byte-mesh `mesh/network.py` unless the node config (or a `.secret.json` next to the node code, or
  `assets/node/net.json` in the APK) names another `join_key`. It is derived from a fixed sentence and is not a secret:
  the network is open, so a source build and the published builds link with each other without any extra file. A key of your
  own (a private test network) links only with devices that carry the same key.
- The genesis block is `mesh/mainnet_genesis.json`. A build carries the block that was in the tree at build time. The block of
  the real start is cut on the day ([`GENESIS-PROCEDURE.md`](GENESIS-PROCEDURE.md) section 5); the block in an older
  checkout is a rehearsal block with another network id.
