# BYTE security review: threat model and attack vectors (2026-12-10)

*Status levels: ✅ working (really tested) · 🔧 in development (code started, untested) · 💡 planned (idea only); legend in the [README](../README.md#status-levels).*

**Levels in this document:** the reviewed code is ✅ working or 🔧 in development as the README lists it. Every mitigation and recommended design below is 💡 planned (nothing was changed). The parts described as not existing yet (test phase, operator key, token grant, Bluetooth link, audio watermark, hosting of own pages) are 💡 planned.

Status: analysis only. No production code was changed. Proofs of concept live in `byte\security-review\` and run only in memory, on localhost, or against our own instances. Nothing was uploaded.

## Status update 2026-12-11 (audit of layer 1 protocol and layer 2 balance)

Re-checked against the code of 2026-12-11. Only F4 and part of F6 were changed; everything else below is still the state of the review.

| Finding | State 2026-12-11 | Evidence |
|---|---|---|
| F1 clone inflates supply | open (design: offline caps / fraud proofs need an owner decision) | PoC `a1` still passes (attack works) |
| F2 attestation not bound to the ledger | open (Android path not integrated in the core) | code unchanged |
| F4 credential outside the signature | ✅ fixed: receipt format v2 signs a digest of the credential, protocol version 3; same fix for coin spends (spend v2) | `balance::tests::f4_credential_strip_breaks_signature`, `coins::tests::f4_coin_credential_strip_breaks_signature`, `link::tests::version_2_node_is_refused_after_receipt_v2`, PoC `a2_credential_strip_is_refused_since_receipt_v2` |
| F6 core DoS | partly fixed: the table of unfinished handshakes is capped (`MAX_HANDSHAKES` = 1024). Open: dust (no minimum amount), reconnect amplification (`sent` reset on every handshake), CPU cost per Hello1 | `tests/attacks.rs::f6_hello_flood_keeps_handshake_table_bounded`; PoC `a4`, `a5`, `a6` still pass |
| F1 clone inflates supply (groundwork) | still open as a policy; groundwork: `SoftwareVault::set_offline_cap` (default None = unchanged), `online_confirmed`, open amount survives a backup | `vault::tests::offline_cap_default_off_then_limits_copied_chip` |
| F8 Android bridge / local port | partly fixed 11.12.: node calls signed + reply proof (`NodeAuth.java`, byte-mesh `mesh/appauth.py`), SMS app sends only to +41 and at most 40/day, `mesh_token` change needs the user's yes, WebView debugging only when debuggable or USB debugging on. Open: field-test node `:8470` without token | byte-mesh `tests/test_appauth.py`; both APKs build |
| F16 token compare | fixed in the Python node: `hmac.compare_digest`, `?token=` compared per parameter | `tests/test_appauth.py::Unit::test_token_compare` |
| F13 gossip list is a public ledger | open (design) | `Message::Redeemed` unchanged |
| F14 payee account not bound / invoices unsigned | open; note: in the core the invoice arrives over the authenticated link of the creditor, the risk is the out-of-band channel (sound, LAN) | `Message::Invoice` unchanged |

## Status update 2026-12-14 (security building blocks instead of a blockchain, owner)

Built in the Python node (byte-mesh 0.23, the code that runs on the devices); the Rust core and its PoCs are unchanged.

| Finding | State 2026-12-14 | Evidence |
|---|---|---|
| F1 clone inflates supply | **mitigated in the Python node**: a second receipt of one number from one key is a fraud proof (`mesh/fraud.py`), made at the payee, in gossip or from a neighbour's countersign answer, spread to every neighbour and to every new link; the key is blocked everywhere the proof arrives, neither version is accepted any more. Still open: receivers that credited the first version before the proof arrived keep it (`disputed_held`, shown, not clawed back); the Rust core has no proofs (PoC `a1` still passes against the core) | byte-mesh `tests/test_fraud.py` 11/11 (three real nodes), `tests/test_balance.py` |
| «online» = a ping (acceptance rule without a chip) | **fixed in the Python node**: `node.online` = signed list heads (count, digest, time) of at least K distinct neighbours fresher than 90 s (`mesh/witness.py`, cfg `witnesses`, default 3, never below 2); received receipts without a chip are countersigned by neighbours («same», up to 16), a differing version yields a fraud proof; the 1.1.1.1 ping is `internet_up`, display only. Limit: K node ids are not K people (Sybil) | `tests/test_witness.py` 6/6 (four real nodes), full suite 530 tests green 14.12. |
| keys in the clear in `keys.json` (data folder = account) | **fixed in the Python node**: `keys.json` v2, seeds in a ChaCha20-Poly1305 blob, key from DPAPI (Windows), a device secret (Linux/Android) or a passphrase; plain files migrated once; an unreadable file stops the node instead of creating a new account (`mesh/keystore.py`). Limit: the same user / root on the same device still reads it | `tests/test_keystore.py` 7/7; desktop shell reads the public ids (`profiles.rs`, cargo test 12/12) |
| external audit | prepared, not ordered (costs money, the owner's yes is needed): threat model, scope and limits in `AUDIT-SCOPE.md` | document |

## Status update 2026-12-14 (four core layers; open tasks F17-F19 pinned by tests)

The core is now four layers (keys, link, relay + price, ledger), everything else a service above it (`LAYERS.md`;
byte-mesh `mesh/layers.py`, `tests/test_layers.py`). Three gaps found by the independent critique of 14.12. (report 4bd6)
are recorded as **open tasks, not fixed**: F17 LIST_MAX wall, F18 witnesses on one hotspot, F19 leaked chip key. Each is
pinned by byte-mesh `tests/test_security_gaps.py`: the «today» tests pass and show the gap, the «wanted» tests are marked
expected failures and will report «unexpected success» once a fix lands. Order of work and loss rules: owner decides.

## Status update 2026-12-15 (night shift, task 096e: confirmers and witnesses)

Python node only (byte-mesh, the code on the devices); found by reading `mesh/notary.py` / `mesh/balance.py` of 0.41
against untrusted input, each reproduced by a test that fails on 0.41 and passes now.

| Finding | Severity | State 2026-12-15 | Evidence |
|---|---|---|---|
| N1 forged checkpoint smuggles a stake: `adopt_checkpoint` took the body's stake statements without coverage BEFORE checking the certificate; a stranger without money gained more than 2/3 of the committee weight (own certificates for its double spends, own checkpoints that rewrite balances) | Critical | ✅ fixed: certificate checked against the statements already held, body stakes only afterwards | byte-mesh `tests/test_notary.py::CheckpointTest::test_forged_checkpoint_cannot_smuggle_a_stake` |
| N2 unlock shorter than 21 days: `check_stake` accepted any `until > t`; a confirmer could free its stake at once and spend it before a proof of its double vote arrived | High | ✅ fixed: only `until = t + UNBOND_S` | `test_notary.py::StakeTest::test_unlock_cannot_shorten_the_21_days` |
| N3 honest confirmer slashed from outside: checkpoint votes for any epoch, record kept only for the 64 highest epochs; 64 far-epoch asks + one back-dated stake = two digests for one epoch = equivocation proof against an honest confirmer (reproduced on 0.41: `take_slash` True) | High | ✅ fixed: votes only for this epoch ± 1, records pruned by age, no checkpoint more than one epoch ahead | `test_notary.py::CheckpointTest::test_far_epochs_cannot_get_an_honest_confirmer_slashed` |
| F18 witnesses on one hotspot | High | ✅ fixed: witnesses count per network attachment (`node._net_tag`), own devices each on its own | `tests/test_security_gaps.py::G2WitnessesOnOneHotspot` |
| N4 back-dated stake statements (statement time chosen by the holder) | Low | open, documented (byte-mesh `docs/NOTARY.md` «Honest limits»): covered by balance, can only delay checkpoints | - |
| N5 confirmers away: with a stake in the network nothing turns secure while confirmers holding more than 1/3 are off (today the PC holds 99.8 %) | Liveness | open, owner decides (fallback to witnesses or spread the stake) | - |

## Status update 2026-12-16 (internal audit of the money core, four critical gaps closed in 0.74)

An internal audit of the round reward (16.12.2026) found four critical gaps; all four are closed in 0.74 with a test
that was red before and is green after (byte-mesh `tests/test_audit_gaps.py`) and an attack simulation run against the
old and the new code (`tests/sim_audit_gaps.py`):

| | Gap | Before | After |
|---|---|---|---|
| K1 | wage tickets counted without a time check: pay after the next round's seed is public, drawn onto one's own chip places | 3 of 10 places took 100 % of the relay pot with one late ticket, the ticket money came back in full | a ticket counts only if the node held it in its list during its round: 28.6 % (fair 30 %), nothing back |
| K2 | the start share went to every account with a 0-stake statement | 999 free keys 99.9 % | start share to chip places only: 0.0 % |
| K3 | an Android place was a key, not a phone: any app on a locked phone made any number of places, a key attested once worked for ever | 50 keys of one chip = 50 places | place = the chip's attestation certificate (1 place), the chip key must sign the beacon of every round (harvested keys: 0 taking part), Google's revocation list bundled as a snapshot; no app signing key decides (maintainer's decision) |
| K4 | every node minted a round from its own view | two confirmers with different views minted different receipts, a permanent fork | with confirmers a round is minted only from the certified inputs (> 2/3 of the stake), a node with another view mints the certified body; without certificate nothing; timing rule only in the bootstrap (nobody staked) |

Also closed: W2 (checkpoints forgot rule receipts after round 0; now by round, a round inside the checkpoint can never be
minted again). Honest residual risks: a leaked, not yet revoked Android key box is one extra place per key box (the
revocation snapshot is as fresh as the build); older phones with a batch attestation key share one place per batch;
confirmers that disagree on a round leave it unminted; the data of a wage ticket do not ride over the drawn relays yet.

## 0. Scope, method, honesty about coverage

Reviewed (read in full or in the security-relevant parts):

| Area | Path |
|---|---|
| Core (receipts, vault, gossip, handshake, onion) | `byte\src\` (`balance.rs`, `vault.rs`, `node.rs`, `link.rs`, `crypto.rs`, `transport.rs`) |
| ESP32 collector firmware | `byte\esp32\src\main.rs`, `sdkconfig.defaults` |
| Desktop app (service, chat, installer) | `byte-app\platforms\desktop\src\{main,chat,setup}.rs`, `linux\byte-firewall.sh`, `linux\deb-build.sh` |
| Android app | `byte-app\platforms\android\` (`MainActivity.java`, `Chip.java`, `AndroidManifest.xml`) |
| App UI / browser view | `byte-app\ui\app.js` (`sanitize`) |
| Mesh node prototype with internet exit and hosted pages | `byte-mesh\mesh\{node,internet_exit}.py` |
| Sound modem (framing only) | `byte-routes\routes\phone\modem.py` |
| CI | `byte-app\.github\workflows\build.yml` |
| Docs | `docs\ARCHITECTURE.md`, `docs\RECOVERY.md`, `docs\WHITEPAPER.md` |

**Not reviewable yet (no code on disk at review time):** the testphase with operator checkpoints, reset right and block list; the token grant via GitHub application form; the Bluetooth link; the audio watermark; the hosting of own pages/profiles (only a plan exists); the installer beyond what is in `setup.rs`. For these, sections 5 and 6 give design-level requirements, labelled as such.

**Not done:** no dependency audit (`cargo audit` is not installed and I did not install anything), no fuzzing beyond the existing `tests\fuzz.rs`, no test on real hardware, no live sound test (audio rule), no test of the Android app on a device, no WebView2/WebKitGTK test (only headless Chromium for the HTML filter).

Evidence labels used below: **[PoC]** = reproduced by a test I wrote and ran; **[code]** = read in the source, not executed; **[design]** = depends on something not built yet.

## 1. System model and trust boundaries

Actors: payer, payee, relay, collector (ESP32, no chip), operator (testphase), exit node operator, passive eavesdropper, active local attacker (same room / LAN / Wi-Fi), remote attacker (internet exit), supply-chain attacker, app-store/CI attacker.

Assets: balances (receipts), account keys, node identity keys, privacy of who pays whom and who is near whom, availability of payment at the point of sale, operator key (testphase), operator anonymity, build and update integrity.

Trust assumptions the protocol makes (these are the real security boundary):

1. **T1 Chip assumption.** Everything about double-spend rests on: the account key lives in a chip, debit + counter + signature are one atomic step, the counter cannot be rolled back, and an attestation chain proves it. `ARCHITECTURE.md` section 4 says this honestly ("made much harder, not provably impossible").
2. **T2 Root assumption.** Genesis lists manufacturer roots (`Genesis.roots`). Whoever holds one root key can mint unlimited "chips".
3. **T3 Online flag.** Receipts without a chip are accepted after an "online check" which is today a boolean set by the app (`Node::set_online`, `node.rs`) plus a lookup in the locally known gossip list. There is no authoritative source.
4. **T4 Channel is untrusted.** Link layer is Noise-XX-like (X25519 + Ed25519 + ChaCha20-Poly1305). Identities are not pinned to anything.

STRIDE summary (details in the findings):

| | Spoofing | Tampering | Repudiation | Info disclosure | DoS | Elevation |
|---|---|---|---|---|---|---|
| Receipts / vault | clone chip (F1), fake attestation (F2, F3) | strip credential (F4) | none needed (receipts are signed) | public ledger via gossip (F13) | dust list growth (F6) | rogue root (F2) |
| Link / transport | unpinned peers (F14), UDP spoof in app chat (F10) | none found in AEAD | n/a | stable node ID, name, beacon (F13) | hello flood, reconnect amplification (F6) | n/a |
| Collector | fake receipts shown as money (F5) | unauthenticated `init` (F5) | n/a | unauthenticated `hand_over` (F5) | fill 8 slots (F5) | n/a |
| App / WebView | forged chat sender (F10) | letter deletion (F10) | n/a | direct image/ping fetch (F9) | unbounded reads (F10) | JS bridge on Android (F8) |
| Installer | n/a | script swap (F7) | n/a | n/a | n/a | root via pkexec race (F7) |
| Exit node | n/a | n/a | n/a | file read, SSRF (F3 in section 3.2) | n/a | n/a |
| Supply chain | unsigned artifacts (F12) | n/a | n/a | build paths (F15) | n/a | n/a |
| Operator (testphase) | stolen key (section 5) | reset right (section 5) | n/a | GitHub identity of applicants (F11) | block list abuse (section 5) | n/a |

## 2. Ranked findings (summary)

Severity is my judgement for the system as intended (offline payments between strangers), not for today's test balances. Effort = rough work for one developer who knows the code.

| ID | Sev | Finding | Evidence | Effort |
|---|---|---|---|---|
| F1 | Critical | One extracted/cloned chip key spends the whole balance N times offline; supply silently inflates; no ban/revocation exists | [PoC] a1 | design decision + weeks |
| F2 | Critical | Chip attestation is not bound to the balance logic. Android Keystore protects the key, not the counter or amount; the app code can sign any amount | [code] `Chip.java`, `vault.rs` | architecture: months (secure applet/TEE app) |
| F3 | Critical | Internet exit passes any URL to `urllib`: `file://`, loopback, LAN. Exit is on by default in the device presets | [PoC] E1 | hours |
| F4 | High | Chip credential is outside the signature: any relay can strip it and downgrade a receipt to "wait for online check" (✅ fixed 2026-12-11, see status update) | [PoC] a2 | hours |
| F5 | High | ESP32 collector accepts and displays fake receipts; no balance or chip check; `hand_over` deletes before the owner confirms; `init` unauthenticated | [PoC] a3, [code] | days |
| F6 | High | Resource exhaustion in core: dust receipts live forever in every list; reconnect re-sends the whole list (x2269 amplification); unlimited unauthenticated hellos | [PoC] a4, a5, a6 | days |
| F7 | High | Linux installer writes a root-executed script into a user-writable directory, then runs it via `pkexec`/`sudo -n` (race, local privilege escalation) | [code] | hours |
| F8 | High | Android: JS bridge exposes SMS, contacts, node calls to anything that reaches script execution; debugging on; `mesh_token` extra accepted from any app | [code] | days |
| F9 | Medium | Browser view: denylist filter leaks (remote images, `ping`, `<picture>`) straight from the user's device, bypassing the exit; no CSP; `javascript:` links survive | [PoC] W1, W2 | days |
| F10 | Medium | App chat: no sender authentication, unauthenticated delivery ack and `ticked_off`, 317-year letter lifetime, unbounded reads | [PoC] C1, C2 | days |
| F11 | Medium | Token grant by GitHub form: Sybil-trivial and de-anonymises applicants | [design] | design |
| F12 | Medium | Supply chain: no signed releases or updates, CI actions pinned by tag, no `--locked`, no audit, unsigned artifacts | [code] | days |
| F13 | Medium | Privacy: the gossip list is a public ledger; stable node ID and device name are broadcast | [code] [PoC] C3 partly | design |
| F14 | Medium | Peer identity is never pinned; payee account is not bound to the node key; invoices unsigned | [code] | days |
| F15 | Medium | Operator traces: Windows user name embedded in the built exe, commit e-mails | [PoC] strings check | hours |
| F16 | Low | Local service token handling, non-constant-time token compare, prefix check without separator, Windows firewall scope | [code] [PoC] E2 | hours |
| F17 | High | LIST_MAX wall: the whole list is sent on connect, a list over 4096 entries is refused entirely; from the 4097th receipt in the network honest nodes stop reconciling (open, 14.12.) | [test] byte-mesh `tests/test_security_gaps.py` G1; measured 14.12. | days (split on send / bounded slices on receive) |
| F18 | High | Witnesses: K distinct node ids count as K witnesses; three devices of one attacker on one hotspot make the victim «online» (the relays' `_net_tag` rule is not applied to witnesses) (open) | [test] `test_security_gaps.py` G2; AUDIT-SCOPE §4 limits 1 and 9 | days |
| F19 | Critical (design) | Leaked chip key (TPM AK in software): one number proven twice, two offline recipients both accept; bounded by coverage (no money from nothing, unlike the Rust account vault R1) (open, residual risk) | [test] `test_security_gaps.py` G3; byte `tests/stress_test.rs` R1 | design decision (revocation per chip, second chip, online-only above a sum) |

## 3. Detailed findings

### 3.1 Double-spend and chip (task points: double spend, rollback, clone, software vault)

**F1. Cloned or extracted chip key, rollback, software vault. Critical. [PoC] `security-review\poc\tests\attacks.rs::a1_*`**

- Test: Anna holds 1000 with a credentialed key, a clone of that key pays Bob 1000 and Carol 1000, both accept offline. Carol passes the coins on to Dave with a valid chip receipt. Total of all balances: 2000 where the genesis fixed 1000.
- The inflation is permanent: the core has no ban list, no fraud-proof object and no clawback. `grep` for revocation/ban in `src\` finds nothing. Gossip later reveals the conflict (`Error::DoubleSpend`), but receivers who already credited keep a balance that will pay out, and "first heard wins" means an arbitrary honest victim ends up holding the receipt the lists reject.
- Rollback: `SoftwareVault::restore` (`vault.rs`) deliberately allows restoring an old counter (test-only by design). A real chip must refuse it; with `setMaxUsageCount(1)` coins (see `Chip.java`) rollback protection is the keystore's, which is hardware-dependent and not verified on a device (as the docs admit).
- Software vault instead of chip: `SoftwareVault::new` needs a `Credential` signed by a root. In the prototype the root is a software key (`Mesh::root` in `sim.rs`). If any build ever ships with a software root in `Genesis.roots`, every user can mint chips. Today `Genesis::create` accepts any list of roots, so the mainnet genesis must be reviewed for exactly this.
- **Impact bound:** one compromised chip multiplies its *own* balance only, but the balance can be moved to the chip first (receive big amount, then split-spend). With "no amount limits" the loss per victim is unbounded.
- **Mitigations (ordered by value):**
 1. Per-receipt, per-chip, per-24h offline caps enforced by the chip, or by the payee wallet for receipts whose chip class is weak. This contradicts the owner's "no limits" decision, so it is an owner decision: I recommend a default offline cap with an explicit "at your own risk" override. Effort: 1 to 2 days in the wallet.
 2. Fraud proofs: two different receipts with the same `(from, counter)` form a self-contained proof. Gossip them, and make every node refuse further receipts from that key and from that attestation device class when it repeats. Effort: 3 to 5 days, plus the policy question of whether a key is banned or only flagged.
 3. Attestation freshness and device-class revocation list (signed by the root set), so a leaked class can be switched off. Effort: needs F2 first.

**F2. The attestation proves a key, not the ledger. Critical. [code]**

- `Chip.java` creates a one-use P-256 key with `setMaxUsageCount(1)` and checks the certificate chain only for internal consistency: `chain[i].verify(chain[i + 1].getPublicKey)` (`Chip.java`). It never compares the root with Google's attestation roots, never checks challenge freshness, `verifiedBootState`, `attestationSecurityLevel` (it reads the security level but does not enforce it), or the app identity. A device owner can fake the whole chain and obtain `attested=true`. The result is only a local UI hint (cached in SharedPreferences), but nothing on the receiving side verifies anything yet: the core uses Ed25519 `Credential` objects signed by a root, and there is no code that turns an Android attestation chain into a `Credential`.
- Deeper design gap: Keystore guards *a key*. Balance, amount and counter are app state. A rooted phone with a genuinely hardware-attested key can run a modified app and sign a receipt for any amount with that key. "Debit, counter and signature in one inseparable chip step" (`ARCHITECTURE.md` 4) needs a programmable secure element or a trusted app inside the TEE; the coin model (one single-use key per coin, `coins.rs`) is the right direction because the coin value is then fixed at issuance, but that only works if the chain back to genesis is verified by the receiver on every hop, which belongs to the not-yet-integrated Android path.
- **Mitigations:** (a) implement receiver-side X.509 attestation verification (Google roots, challenge, boot state, security level, patch level, tag 405) before any real value; (b) keep real value out of anything not tied to a coin-per-key model; (c) treat TEE (non-StrongBox) keys as lower class with lower caps, because TEE extractions have been published for several vendors. Effort: (a) 1 to 2 weeks, (c) days.

**F4. Chip credential is not signed. High. [PoC] `a2`**

- `Receipt::hash` and the signature cover everything except `credential` (`balance.rs`, the comment in the code says so). Any relay, collector or sound/LAN man-in-the-middle can remove it. Result in the test: signature still valid, hash identical, `accept_receipt(.., false)` returns `Error::Offline`. The receipt is then a no-chip receipt that must wait for the "online check", so an attacker can force a shop to refuse an offline payment (griefing at a point of sale) without breaking any cryptography.
- Reverse direction is not possible (an attacker cannot add a credential for a key that has none), which is why this is High and not Critical.
- **Mitigation:** put the hash of the credential into the signed bytes, or have the chip sign the credential id. Change of format, so it belongs to the next protocol version. Effort: hours plus test updates.
- **✅ Fixed 2026-12-11:** `Receipt` signs `BYTE-receipt-v2` with `Credential::digest` (zeros without credential); `Spend` signs `BYTE-spend-v2` with each `OneShotCredential::digest`; `link::PROTOCOL_VERSION` = 3 so version-2 nodes are told "old version". Stripping or swapping the credential now breaks the signature (`Error::Proof`). Tests: `balance::tests::f4_credential_strip_breaks_signature`, `coins::tests::f4_coin_credential_strip_breaks_signature`, PoC `a2_credential_strip_is_refused_since_receipt_v2`. The ESP32 collector must be rebuilt against the new core (it links `byte_core`); the desktop app does not use the core crate.

### 3.2 Remote and local code paths

**F3. Internet exit reads local files and internal services. Critical for exit operators. [PoC] `security-review\exit_poc\exit_file_read.py`**

- `mesh/node.py` calls `internet_exit.prepare(Fetcher, a["url"], a["form"])` with `a["url"]` taken from the onion request of any peer; `internet_exit.py` `_fetch_http` calls `urllib.request.urlopen(url)` with no scheme or address filter.
- Test results: `file:///...` returns the content of a canary file I created (True); a loopback-only HTTP service answers through the exit (True). The same path reaches `http://192.168.x.x/` (router admin), `http://169.254.169.254/` (cloud metadata) and the node's own API on 127.0.0.1 (which still wants its token, but other local services do not).
- The exit is on by default in the presets: `byte-mesh\devices.py` sets `exit={"active": True, ...}` in both presets.
- **Mitigation:** allow only `http`/`https`; resolve the host and refuse loopback, link-local, RFC1918, CGNAT, multicast, and re-check after redirects (DNS rebinding); cap response size and time; default exit to off; per-requester rate limit. Effort: a few hours; **do this before any other peer can use an exit.**
- Related, low: the hosted-pages folder check `target.startswith(realpath(folder))` has no path separator (`internet_exit.py`). [PoC] E2: with folders `pc` and `pc-private`, the request `../pc-private/x.txt` is served. Today only `pc` and `the laptop` exist, so it is latent. Fix: `os.path.commonpath` or append `os.sep`.
- Exit operator risk (not technical): the exit fetches whatever peers ask, so abuse reports land on the operator's IP. Document it; the offer price does not change this.
- **Status 11.12. (audit fix, byte-mesh `4f66653`, `mesh/internet_exit.py`):** ✅ fixed for the URL filter: only `http`/`https`; every resolved address of the page, of each embedded image/stylesheet and of each redirect must be public (loopback, RFC1918, CGNAT, link-local incl. 169.254.169.254, multicast, unspecified refused), the socket connects to the checked IP (no DNS rebinding), no `file:`/`ftp:`/`data:` handler and no environment proxy; gzip decompression capped at the page limit; page cache capped. The folder check uses `os.path.commonpath` (`../pc-private/x.txt` and `%2e%2e` refused). Tests `byte-mesh/tests/test_internet_exit.py` (8, local servers only). Still open: exit default off in the presets (`devices.py`), per-requester rate limit.

**F7. Installer: root execution of a user-writable script. High. [code]**

- Linux: `setup.rs` writes the script into the user's data directory (`~/.local/share/byte/byte-firewall.sh`, overridable by `BYTE_DATA`) and then runs `sudo -n sh <path>` or `pkexec sh <path>` (same file). `pkexec` waits for the user's password; during that window any process of the same user can replace the file and root runs the replacement. With passwordless sudo it needs no prompt at all. This is a textbook local privilege escalation and it is triggered automatically at first start (`on_start`).
- Windows: `setup.rs` re-launches `current_exe` with `-Verb RunAs`. If the exe sits in a user-writable folder (Downloads, `%LOCALAPPDATA%`), the same race applies between the path read and the elevated start, and the firewall rule is then bound to a path that stays user-writable (the rule `program=<exe>, protocol=any, profile=private,domain`, same file, lets whatever binary later occupies that path accept inbound traffic). `profile=private,domain` also trusts the user's own labelling of a café Wi-Fi as "private", and no `remoteip` restriction is set, so on a routed or IPv6-global private network the ports are open to the world.
- Linux script restricts sources to RFC1918 and link-local only for IPv4 and only for ufw/firewalld; if neither is active it does nothing, which is fine.
- **Mitigations:** ship the script inside the package at a root-owned path (`.deb` already installs `/usr/lib/byte-app/byte-firewall.sh`; make the app call that path, never write one), or embed the commands in an argument list for `pkexec` with a fixed polkit action file; on Windows install into `%ProgramFiles%` (admin-only write) and add `remoteip=LocalSubnet`. Effort: 1 to 2 hours Linux, half a day Windows.
- `deb-build.sh` itself is fine (root-owned files, `--root-owner-group`); `postinst` runs the packaged script as root, which is the correct pattern.
- **Status 11.12. (audit fix, byte-app `e8790ff`):** 🔧 Linux: the app no longer writes the script; root runs the packaged `/usr/lib/byte-app/byte-firewall.sh` only if it and its folder are root-owned and not group/other-writable, otherwise the embedded text via `sh -c` (no file, no race). Unit test `setup::tests` green on Windows, Linux code type-checked for `x86_64-unknown-linux-gnu`, not run on a Linux machine. Windows: rule now `remoteip=localsubnet` (inbound from routed/WireGuard peers is closed; those fall back to outbound fetching). Still open: Windows exe path stays user-writable (`%LOCALAPPDATA%`), so the rule is bound to a path the user can replace.

**F8. Android WebView and exported entry point. High. [code]**

- `MainActivity.java` exposes `BYTEHost` with `call`, `fetch`, `mesh`, `chatSend`, `phoneBook`, `smsSend`, `dial` (among others). Any script that runs in the app origin can send SMS to chosen numbers (premium-rate fraud), read contacts, pay through the local node, and fetch LAN URLs. I could not make the HTML filter execute script (F9), so this is "impact if a bypass or a hosted-page bug ever appears", which is exactly why the bridge should be minimal.
- `setWebContentsDebuggingEnabled(true)` with the comment "remove before release"; make it `BuildConfig.DEBUG`-only.
- `MainActivity` is `exported=true` and accepts a `mesh_token` intent extra from any app on the device: another app can overwrite the stored node token. Combined with `usesCleartextTraffic=true`, `127.0.0.1:8480` and `:8470` are reachable and bindable by any app on Android, so a malicious app can run a fake node and receive the token header and requests.
- `READ_CONTACTS` and `SEND_SMS` are very sensitive (store policy). Prefer an explicit SMS intent that the user confirms.
- **Mitigations:** remove SMS/contacts from the JS bridge or require a native confirmation dialog per call, per-call `Origin` check (`WebViewCompat.addWebMessageListener` with allowed origin rules instead of `addJavascriptInterface`), non-exported activity or signature-permission, no token via intent, cleartext off. Effort: 2 to 3 days.

### 3.3 Browser view and hosted pages

**F9. HTML filter in the app. Medium. [PoC] `sanitizer_poc.py`, `sanitizer_poc2.py`**

- `sanitize` (`app.js`) is a denylist (`script, style, iframe, ..., svg`; drops `on*`, `style`, `class`, `id`), then the cleaned HTML is injected with `innerHTML` into the same origin that serves `/host/*`, `/core/*`, `/mesh/*` (with the node token attached by the shell).
- Headless Chromium (audio muted, no network), 13 payloads including math/mglyph, svg/style, noscript mutation, `ontoggle`, `formaction`, `javascript:` hrefs: **no script executed.** I am therefore not claiming XSS. What does survive:
 - remote `<img src>` in the `full`/`light` levels is requested by the user's device itself (test saw the request to the foreign host): the page author learns the user's IP and a unique ID, bypassing the exit and anonymity story;
 - `<a ping=...>`, `<picture><source srcset=...>` also survive (the latter even in `read` where images are meant to be removed);
 - `javascript:` hrefs survive (a click opened `about:blank` in headless Chromium and did not run in the app page; WebView2/WebKitGTK/Android behaviour is not verified);
 - `<input type=password>` and `<button>` survive, so a page can show a fake "enter your 12 words" box inside the app's own frame.
- No Content-Security-Policy is set by the desktop service (`main.rs` responses carry none). The Python exit builds pages with a strict CSP (`default-src 'none'`) and embeds images, but the app-side path does not use that.
- **Mitigations:** use a vetted sanitizer with an allowlist (DOMPurify config: no `ping`, `srcset`, `source`, `picture`, `input`, `button`, `math`, `svg`; allow only `http(s)` and `mailto` hrefs); render fetched pages in a sandboxed `iframe srcdoc` with `sandbox=""` and a CSP `default-src 'none'; img-src data:` so the page cannot reach the app origin at all; set a CSP on the app itself. Effort: 1 to 2 days.
- **Hosting own pages and profiles (planned, [design]).** Profile pages from other users are untrusted HTML coming from the mesh. Generate them from structured fields only (no free HTML), escape on output, and show them through the same sandboxed frame. Never let a hosted page share an origin with the app. Impersonation: show the node ID fingerprint next to the page title, because names are free text.

### 3.4 Chat (desktop app) and local service

**F10. App chat has no sender authentication and can be censored. Medium. [PoC] `chat_poc.py`** (own instance, own PID, temp data directory)

- C1: the sender is a field inside the encrypted letter (`chat.rs`, `"from": self.me, "name": ...`). Anyone can seal a letter to a public key with any `from` and any `name`. Test: a letter claiming `from=abab...`, `name="BYTE Support"` was shown to the user as exactly that. Phishing inside a payment app ("send 100 BYTE to ...") is the obvious use.
- C2: `ticked_off` (`chat.rs`) trusts the `me` field of the incoming request. Anyone who claims to be the recipient and lists letter IDs causes carriers to delete them. Test: carried letters 1 before, 0 after, without any authentication. Cheap, silent censorship of messages in transit. The `accepted` list is also self-asserted by the peer (acks can be forged, so the sender app reports "delivered" for a letter that went nowhere); UDP discovery overwrites the neighbor table by public key and source IP without verification (`chat.rs`), so a LAN attacker can redirect "direct" delivery to itself, swallow the letter and still return a valid ack.
- The letter lifetime field `expires` is outside the AEAD and has no upper bound: test accepted 317 years; `MAX_CARRIED = 400` FIFO lets a sender evict honest carried letters by flooding. Letters are also unbounded in count/size per connection: `read_line` has no limit (`chat.rs`), one thread per connection, 400 KB letters, and the full JSON store is rewritten on every accept (`save`), which is a cheap CPU/disk DoS.
- The `seen` replay memory is a 5000-entry in-RAM list; after a restart or after 5000 other letters an old letter replays (and `expires` can be bumped by whoever replays it).
- **Status 11.12.:** desktop letters now carry an HMAC sender check (`auth`, `verified`), but letters without it are still accepted (`verified: null`), so a forger simply omits it; the Android `ChatService.java` has no sender check at all. Audit fix byte-app `e8790ff` (🔧, unit tests `chat::tests`): `expires` clamped to 7 days from arrival, exchange lines capped at 32 MB, at most 32 inbound connections at once. Still open: unauthenticated `acked`/`ticked_off` (C2), UDP neighbour overwrite, 5000-entry in-RAM `seen`.
- **Mitigations:** sign the inner message with the sender's identity key and show the verified key, not the name; authenticate the `ticked_off` request (sign with the recipient key, or include a MAC derived from the letter); put `expires` and `to` into the AEAD associated data and clamp lifetime to 7 days; line-length cap, per-IP connection and rate limit, and bounded thread pool. Effort: 2 to 4 days.

**F16. Local service details. Low. [code]**

- The service token travels in the URL (`/?t=...`) and, with `--service`, is written to `service-address.txt` in the data directory (`main.rs`, confirmed in the PoC). On a shared machine another user may read it depending on directory permissions; the log did not contain it. Cookie is `HttpOnly; SameSite=Strict` (good). The cookie check is `contains("byte_t=<token>")`, not constant-time and not exact-match; the service has no `Host` header check (DNS rebinding is blocked in practice only by the token).
- `/host/holen` fetches any http(s) URL for the page (SSRF to the LAN from the user's own machine; only with a valid cookie).
- `node_watchdog` executes the command in `node-start.json` from the data directory (`main.rs`). Anyone who can write into that directory gets code execution at the next node outage, and the directory is user-writable by design. It is not a privilege escalation (same user) but turns "write a file" into "run a program" and persists. Prefer a fixed, signed path.
- Node API (Python): `X-Byte-Token` is compared with `==` (`node.py`), and `POST /api/genesis` lets a token holder replace the network genesis. Fine on 127.0.0.1 with a secret, but note it when the token leaks via F8.

### 3.5 Network attacks (replay, MITM, eclipse, partition, DoS)

**Replay.** The link layer is sound: AEAD with per-direction keys, strictly increasing counter (`link.rs` `decrypt`), handshake hash bound to version and network id. At receipt level replay is a no-op: `(from, counter)` is the key and identical hashes are `Replay`. I found no replay weakness in the core. The weak spots are in the *app chat* (F10) and in the lack of persisted replay memory in the ESP32 collector after reboot (`load` rebuilds only from current contents; harmless because the owner's vault rejects replays).

**Man-in-the-middle over sound or LAN.**
- Cryptographically the handshake is authenticated, but only to *some* key. Nothing in the core pins the peer to an intended identity. If the payee's account arrives over the same untrusted channel (sound, LAN beacon), an active attacker in the room substitutes his own account and the payer signs a receipt to the attacker. The `Profile` contains no account (`crypto.rs`), the account is never signed by the node key, and the `Invoice` message carries an unsigned `account` (`node.rs`, `Message::Invoice`). **Required rule:** the payee presents a payment request signed by the account key (account, amount, `reference`, expiry, network id), and the payer shows the first bytes of the account fingerprint on both screens. QR or NFC out-of-band transfer is safe; sound is not. Effort: 2 to 3 days.
- Active responder probing: the responder sends its identity encrypted only to the initiator's ephemeral key (`link.rs` Hello2), so any unauthenticated party who sends Hello1 learns the stable node ID. That is the price of a 3-message handshake without a pre-shared responder key; mitigate by rotating node IDs (F13).
- Sound framing (`byte-routes\routes\phone\modem.py`): fixed public preamble/postamble and CRC32 only, no authentication (the AEAD above it provides that). Consequences: anyone can inject frames, and an attacker can jam just the known preamble with a narrow burst for DoS at low power.

**Eclipse and partition.**
- The no-chip path (T3) depends on gossip lists which an attacker who controls every neighbour of the victim can withhold or shape. The documented limit ("on two separate islands both can go through until the lists meet") is real, and `online` is a flag set by the app, not a proof of being connected to the wider network. A user who flips "online" while eclipsed gets the opposite of safety. Recommendation: treat no-chip acceptance as "at your own risk" in the UI text and cap the amount, and make `online` mean "heard a signed, fresh list head from at least k distinct identities" (k >= 3) instead of a boolean.
- The chip path does not depend on gossip, which is why F1 and F2 dominate.

**Sybil in the relay and gossip layers.** `MAX_KNOWN = 4096` bounds the offer table, but an eclipsing attacker fills it with signed throw-away identities (each costs one Ed25519 key). Existing tests cover the case "fake senders do not drain the relayer" (`f6_fake_senders_do_not_drain_the_relayer` in `tests\attacks.rs`). Fine for now.

**Denial of service (core). [PoC]**

- a4 dust: there is no minimum amount; each 1-unit receipt is about 1.2 kB of JSON and is stored forever in every node's redeemed list (2000 receipts = 2.4 MB at the recipient; docs say "trimming is open"). Anyone with a balance of N smallest units can make every node store N entries. Needs a minimum amount or a per-sender fee, plus the trimming that is already a TODO.
- a5 reconnect amplification: each completed handshake clears `sent` for that peer (`node.rs`) and the victim re-sends up to `MAX_LIST = 4096` entries. Measured: the attacker sent 8,433 bytes (two handshake frames x 3), the victim sent 19,137,481 bytes: **x2269**. Fix: remember the peer's list position per identity, rate-limit full-list sends, and send a compact summary first (set reconciliation).
- a6 hello flood: 3000 unauthenticated Hello1 from 3000 addresses were all answered (each costs the victim an X25519 + Ed25519 signing); the `handshakes` map has no size cap or expiry in the code read (`node.rs`). On a real network add a cap, a timeout and a stateless cookie. *2026-12-11: the cap exists (`MAX_HANDSHAKES` = 1024, oldest dropped, test `f6_hello_flood_keeps_handshake_table_bounded`); timeout and cookie are still open, so every Hello1 is still answered.*
- a3 collector in the core: `Wallet::Collector` stores unlimited receipts and an unbounded `seen` map (core only; the ESP32 firmware caps at 8, see F5).

**ESP32 memory fill-up.** The firmware caps at `MAX_RECEIPTS = 8` (`main.rs`) and 16 KB per line, which is the right instinct and it stops heap exhaustion. The weakness is the opposite: eight junk receipts fill it (F5). NVS write wear is limited because a full collector rejects without writing; after `hand_over` an attacker could cycle fill/empty but only with physical access today (serial only).

**Sound jammer / downgrade.** A broadband or 18 to 20 kHz jammer stops ultrasonic transfer; the documented fallback to audible tones then makes the exchange audible and recordable by anyone nearby (no content leak because of the AEAD, but it exposes timing, size and the "payment happened here" event). Mitigation: let the user choose "never fall back" and show when a downgrade happened. Not tested (audio rule).

**F5. ESP32 collector. High. [PoC] `a3` (core logic), [code] firmware**

- The collector accepts any receipt addressed to its owner whose signature is valid, including receipts without a chip from a fresh random key with no balance: `collector_accept` (`node.rs`) and `main.rs` `accept`. In the PoC a throw-away key produced a receipt of `u128::MAX/4`; `balance` (which the OLED shows) reported that sum. The display calls `anz.eingang(&b...)` for no-chip receipts as well. At a point of sale this is a way to be paid with fake money that looks real on the device. The docs say "the owner has to verify", but the shopkeeper sees "+N" on the screen right now.
- `hand_over` returns the list and clears it and the flash blob in one step (`main.rs`), before the owner confirms receipt. A cable glitch, a power loss, or any host that asks and does not store the answer destroys the money in transit (the payer's chip has already debited). Make delete a second command (`acknowledge id-list`) after the owner verified.
- `init` has no authentication (`main.rs`): anyone with the serial port can set a new owner and genesis, which also overwrites the stored collection with an empty one (`save` is called with the new empty `Collector`). Today the only interface is serial, so it needs physical access; the moment Wi-Fi or BLE is added this becomes critical, so add a pairing secret now.
- No secure boot or flash encryption in `sdkconfig.defaults`; the device stores no secret (owner and genesis are public, node key is regenerated each boot), which is good: a stolen collector yields nothing to steal. A tampered firmware could display false receipts; for a shop, signed firmware matters more than flash encryption.
- **Mitigations:** show "unverified" for no-chip receipts and never add them to the headline sum; show chip-class, amount and `from` fingerprint; two-step delete; pairing secret for `init`; secure boot v2 before shipping. Effort: 2 to 3 days.
- **Status 11.12. (audit fix, `esp32/src/main.rs`):** 🔧 headline sum and `status.sum` count only chip/genesis receipts, no-chip receipts show "Not paid yet" and go to `sum_unchecked`; `hand_over` is read-only and `hand_over_done {count}` deletes; `init` is refused while receipts are stored. Firmware builds; not flashed or run on the device yet. Still open: pairing secret for `init` on an empty collector, secure boot.

### 3.6 Privacy and de-anonymisation of users

**F13. Metadata. Medium. [code], parts [PoC]**

- The "list of redeemed receipts" is gossiped to every neighbour as full signed receipts: payer account, payee account, amount, counter, memo hash (`reference`) (`node.rs`, `Message::Redeemed`). In effect every participant receives a public ledger of the whole network, only pseudonymised by account key. The docs acknowledge that neighbours see accounts and amounts; it is stronger than "anonymous" suggests, and it makes chain-analysis style clustering possible. A per-purpose account helps only if users actually do that.
- `Invoice` and settlement tie a relay's node ID to its account (an invoice carries `account`). Offers (`Offer`) broadcast the stable node ID and price up to `range` hops. The app chat beacon broadcasts, every 3 seconds on the whole LAN, the permanent public key, the **computer name** (`COMPUTERNAME` or `/etc/hostname`, `main.rs device_name`) and the node address (`chat.rs`, UDP beacon). Anyone on the same Wi-Fi sees "alice-laptop" and a persistent identifier. Letters carry the recipient key in clear (`Letter.to`), so carriers learn the social graph.
- Handshake responder identity leak to active probing (see MITM above).
- **Sound fingerprint:** a device's speaker and microphone response, clock offset (the modem measures the pre/postamble distance to estimate clock deviation, `modem.py`) and chosen modulation stage are stable per device and can link sessions across rotating identities, especially in a place with one known receiver. Not measured; plausible from the modem's own clock-drift estimate. Mitigation: add randomised jitter and fixed amplitude profiles; document the residual risk.
- **Mitigations:** rotate node IDs per session or per day (the node key is separate from the account key, which is already designed in); make the beacon opt-in and name-free (random display name); replace the plaintext `an` of letters with a per-recipient rotating mailbox tag; for ledger privacy, gossip only hashes plus a Bloom/IBLT summary and fetch full receipts only when needed. Effort: 1 to 2 weeks for the ledger change, hours for the beacon.

**Peers and pinning (F14).** Contacts come from "nearby or QR" (`chat.rs` header). Make the QR the only way to establish trust, store the peer key at first contact, and show a warning on change (TOFU). Effort: 2 days.

### 3.7 Supply chain (F12). Medium. [code]

- `.github/workflows/build.yml`: `actions/checkout@v4`, `actions/upload-artifact@v4` pinned by tag (movable), `brew install xcodegen` unpinned, `apt-get install` unpinned, `cargo build --release` without `--locked`, no checksum or signature on artifacts, iOS built with `CODE_SIGNING_ALLOWED=NO`. A compromised action or tap runs in the build.
- Dependencies: `byte-app` pulls `wry`, `tao`, `tiny_http`, `ureq` (with `tls`), `rust-embed`, `if-addrs`. Lock files exist (`byte\Cargo.lock`, `byte\esp32\Cargo.lock`) which is good; I did not run an audit tool (not installed). The app's `Cargo.lock` is at `byte-app\platforms\desktop\Cargo.lock`.
- Updates: I found **no update mechanism** at all, which means no update signature either. Whoever adds one must sign releases with a key separate from the operator key (section 5), verify before install, pin the key in the binary, and support a rollback-protected version counter. The Android debug key / APK signing key and the ESP32 firmware signing key are three more keys that need a documented owner and storage.
- Build reproducibility: the built exe embeds the build host's absolute paths (F15), so builds are not reproducible across machines. Reproducible builds would let third parties verify the published binary against the source.
- **Mitigations:** pin actions by commit SHA, add `cargo build --locked`, `cargo audit` and `cargo deny` as CI steps, produce SHA-256 sums and a detached signature (minisign or sigstore) for every artifact, set `RUSTFLAGS=--remap-path-prefix`. Effort: 1 day for CI hygiene, more for an update channel.

### 3.8 Operator de-anonymisation (F15). Medium. [PoC] strings check

- **Verified:** the release `byte-app.exe` contains `C:\Users\<user>\.cargo\registry\src\index.crates.io-...\ring-0.17.14` and similar paths (panic location strings of dependencies survive `strip = true`), and a `byte_app.pdb` reference. It does not contain the account name or the e-mail addresses. Anyone who downloads the published exe learns the Windows user name. Fix: build in a clean container or with `--remap-path-prefix=%USERPROFILE%=/build`, and with `[profile.release] panic = "abort"` plus `-Zlocation-detail=none` where available.
- **Git history:** the commit author names and e-mail addresses in the local history are personal and distinct from the project identity. A single upload with the old history would de-anonymise the operator; publish only a fresh, neutral history.
- Further traces to consider (not checked): file timestamps and the +0000 time zone in commits (all on one day, one zone), Android APK signing certificate subject, the ESP32 image's build paths (the IDF path in `esp32\.cargo\config.toml` is neutral), GitHub account creation date and IP, the hosting provider and domain WHOIS for any server, CI logs, and operator behaviour (publishing times, language, writing style in the docs). The GitHub application form for tokens (F11) makes the operator the controller of a list of applicants' GitHub identities.

## 4. Testphase, operator key, token grant

The testphase code does not exist yet; the questions below can be answered from first principles and should be written into the design before the code is written.

## 5. Operator key: who holds it, leak, can closing be undone

**Who holds it?** Not determinable from the repository. If the owner's secrets secrets live in an age-encrypted vault repository on GitHub. If the operator key is stored there, its confidentiality equals the strength of the age identity/passphrase plus GitHub account security, and the operator identity is tied to that GitHub account. Decide explicitly: an offline hardware key (YubiKey/HSM, kept off the PC) for anything that can confiscate or block.

**What can a leaked key do?** Depends on the powers. The three planned powers are all destructive:
- *Checkpoints:* signed snapshots of the redeemed list. A forged checkpoint can freeze or rewrite what nodes believe is spent.
- *Reset right:* confiscation by signature. With the key, an attacker resets arbitrary accounts, or the whole network.
- *Block list:* censorship by signature, and a way to lock out specific users or competitors.
- Because nodes may be offline for weeks, the attacker can feed commands to isolated devices (eclipse + key) that never see the real operator's later corrections.

**Mitigations (apply all):**
1. **Domain separation and scope:** every operator message signs `network id | message type | sequence number | not-before | not-after | payload`. A testnet key then cannot act on mainnet, a replayed message expires, and a sequence number per message type stops rollback.
2. **Threshold:** 2-of-3 (or FROST) held on separate devices, so one leak is not enough. Cheapest first step: two independent keys, both required.
3. **Narrow powers:** reset only for named accounts and only up to a named amount; block list entries expire unless renewed; no power over balances of accounts that opted into the mainnet.
4. **Transparency:** every operator action is published (append-only log) so a leak is visible; clients show "operator action applied".
5. **Rotation:** a key-rotation message signed by the old key, and a hard-coded cut-over date after which the old key is ignored.

**Can closing the back door be undone?** It depends entirely on how it is implemented:
- **Safe design (recommended): closure by construction.** Testnet and mainnet are different networks (different `network_id`, already enforced in the handshake and every receipt since 51eff36). The mainnet genesis simply does not contain the operator key and the client version that reads the mainnet genesis has no operator code path. Nothing needs to be "closed" and nothing can be reopened by a leaked key: re-opening would be a different network with a different id. Test-phase balances do not carry over (or are migrated by an explicit one-time snapshot signed before the key is destroyed).
- **Unsafe design: "close" as a message signed by the same key in the same network.** It is irreversible only on devices that have seen it. Offline or stale devices, old app versions and devices restored from backup still obey the key; a leaked key can still act against them, and an "open again" message would be possible unless the rule is a strictly monotone latch stored in the vault state. This must be a one-way flag in the signed state, not a time check (offline clocks are not trustworthy).
- **"Really cannot be undone?"** Technically nothing prevents the developer from shipping a new client with a different genesis; "irreversible" can only mean "not reversible by the key or by any message in the network". To make that true: destroy the key (documented ceremony, witnessed, with the public key's fingerprint and the destruction time published), and add a client check that rejects any genesis containing a key from the retired testnet set. State this limit openly in the documentation; do not claim more.

## 6. Token grant via GitHub application form (F11)

[design]
- **Sybil:** a GitHub account is free, so one person can file many applications. If the form is public (issues), applicants' GitHub identities and their BYTE account keys are public and permanently linked, which de-anonymises them. If private, the operator holds a list that is a prize for subpoenas and for leaks.
- **Fake accounts:** requiring account age and activity is a speed bump only.
- **Mitigations:** cap per person/device, small amounts with vesting, a proof-of-work or a deposit-free "faucet with delay", allow submission without a GitHub account (e-mail alias with a rotating relay) if anonymity is a goal, never store the mapping longer than needed, and do not publish applicant names. For a testnet with no value, accept Sybil and note that the grant is for testing, not distribution.

## 7. What looked good (not findings)

- No home-made crypto: Ed25519 (`verify_strict`, rejects small-order keys), X25519 with `was_contributory`, HKDF-SHA256, ChaCha20-Poly1305. Nonce use: `Envelope` uses a zero nonce with a fresh ephemeral key per envelope (safe); link keys are per direction with counters.
- Handshake binds network id and protocol version (51eff36), so a fork of the network is cryptographically separate; receipts and offers include the network id in the signature.
- Amount arithmetic is checked (`checked_add`, `checked_sub`, `u128`); no negative balances.
- Gossip entries are validated before acceptance and throw-away keys cannot create covered receipts without a chip; the existing tests in `tests\attacks.rs`, `tests\fuzz.rs`, `tests\stress_test.rs` cover several earlier findings.
- The ESP32 holds no secrets; stored receipts are re-validated at boot.
- The Python exit's own output path (CSP `default-src 'none'`, images embedded) is a good pattern, and the app-side filter should adopt it.

## 8. Recommended order of work

1. F3 exit URL filter and default off (hours). Blocks remote file read.
2. F7 installer: no root-executed user-writable script (hours).
3. F5 collector: "unverified" display, two-step delete, pairing secret (days).
4. F4 and F1 design decisions: sign the credential, offline caps, fraud proofs (owner decision first, then days).
5. F6 core DoS: minimum amount or fee, list position per peer, handshake cap (days).
6. F2 receiver-side attestation verification before any real value (weeks).
7. F8 / F9 / F10 app hardening (days each).
8. F12 / F15 CI and build hygiene before the first public build (day).
9. Operator key and testphase design per section 5 before code is written.

## 9. Proof-of-concept index (all local)

| File | What it shows | Result at review time |
|---|---|---|
| `security-review\poc\tests\attacks.rs` | a1 clone inflates supply, a2 credential strip, a3 collector fake balance, a4 dust growth, a5 reconnect amplification, a6 hello flood | `cargo test --release`: 6 passed, 0 failed (2026-12-11: a2 inverted, it now passes because the strip is refused) |
| `security-review\exit_poc\exit_file_read.py` | `file://` read, loopback SSRF, sibling-folder prefix bug in the exit | all three True |
| `security-review\sanitizer_poc.py`, `sanitizer_poc2.py` | HTML filter against 13 payloads; remote image request; `javascript:` click | no script ran; remote request seen; filter leaks listed in F9 |
| `security-review\chat_poc.py` | forged sender, unauthenticated deletion of carried letters, token file | forged name shown; carried 1 to 0; token in file, not in log |

Run: `cd byte\security-review\poc && cargo test --release -- --nocapture` (set `CARGO_TARGET_DIR` away from the main build to avoid disturbing other builds); Python files (`python -I <file>` from a virtual environment with the required packages; the Playwright runs mute audio, the chat PoC starts and kills only its own `byte-app.exe --service` process with a temp data directory; it broadcasts discovery packets on the local network like any BYTE instance).
