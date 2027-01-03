# One identity for everything: devices, names, paths (plan 2026-12-14, stages E1-E4 built 2026-12-16)

the maintainer, 14 Dec 2026 18:44: «Plan how to bring it all together.» Every user has **one identity** (one key), and everything
hangs on it: chat messages, wallet and bytes, profile (fields private / public / paid, concept of task af74), hosting (static
sites), programs (app hosting, task 311d), live streams (task af74). Several devices are coupled to one identity. A bought
name points to the identity; below it, paths work like on the web. Without a bought name there is an automatic short address.

This started as a **plan with a stage list**; stages E1-E4 are built since 16.12.2026 (BYTE 0.72, tasks c1d7/0218, see §10 and byte-mesh `docs/IDENTITY.md`). Status levels as in the [README](../README.md#status-levels):
✅ working · 🔧 in development · 💡 planned. Everything stays offline and private until the maintainer releases it
([byte-nichts-online]). Companion: [GENESIS-DISTRIBUTION.md](GENESIS-DISTRIBUTION.md). One-page picture:
`docs/identity-and-genesis.png` (drawn by `docs/identity-and-genesis.py`).

> **Update 16.12.2026 (tasks 85c1, b17c, 0e32; versions 0.64-0.70):** one **balance** per identity (Account and Purse are merged; offline is only a payment mode). Every identity gets a random name for free; a chosen name or a change costs a fee, and the fee joins the **next round's reward** (since 0.71, task 0e32; no Team account, no person receives it, nothing is burned). Contacts: contacts only, a request costs, the receiver sets the price (templates 1 MB-1 GB, default 10 MB). Staking only in the wallet: several stakes side by side, each unlocks alone after 21 days. Where this file still says «fee to Team» or «Account + Purse», the line above wins.

## 1. What exists today (checked in the code, 14.12.)

| Building block | Where | Hangs on | Status |
|---|---|---|---|
| **Account key** = wallet, derived from 12 words (BIP39, HKDF-SHA256, Ed25519; one per profile) | byte `module/account`, byte-app `platforms/desktop/src/words.rs`, `ui/profiles.js` («Add profile» / «Restore with 12 words») | the 12 words | ✅ keys, backup, restore in the module (27 tests); 🔧 node endpoints for backup/restore (RECOVERY.md) |
| **Device key** (node key, Ed25519 + X25519) | byte-mesh `mesh/crypto.py`, `node.py` | the device | ✅ |
| **Own devices**: group id = account key; every device joins with a certificate signed twice (first device + new device); adding and revocation only by the first device (the wallet, founder-only rule of the wallet audit 22.12.2026, the same rule for third parties since dc24 25.12.2026), every device may leave by itself; QR `byte-own:1:…` or 8-character code with a 4-digit check on both screens | byte-mesh `mesh/owndevices.py`, `node.py` `/api/own/*`; byte-app `ui/owndevices.js` | identity | ✅ (Settings > Devices) |
| **Names** `name.byte`: signed records claim / renew / set / transfer, owned by the **wallet**, fee (since 16.12. into the next round's reward; 11:44 burned; earlier plan: Team account), no limit per wallet, price = relay days x the daily wage of a relay place, one year (16.12., NAMES.md §14), sub-levels free, targets `service` / `node` / `content` / `wallet` / `name`, gossip + neighbour query (TTL 3), offline cache, first claim wins with back-dating guard, 30-day grace | byte-mesh `mesh/names.py`, [NAMES.md](NAMES.md) | identity | ✅ test coins |
| **Nickname** `@name` for a person: same records, own space, no limit per wallet (16.12.), points to wallet + named devices | `mesh/names.py` `NICK`, byte-app `ui/nick.js` ([NAMES.md §9](NAMES.md)) | identity | ✅ 0.17 |
| **Three-word address** per device (`lime river fox · 7R4Z`, from the node key), address cards gossiped, QR `BYTE1:…` | `mesh/address.py`, [byte-mesh docs/ADDRESS.md](../../byte-mesh/docs/ADDRESS.md) | **device** | ✅ |
| **Contacts and chat**: states per **device id**, invite code/QR per device, onion `kind: contact` over relays | `mesh/contacts.py`, byte-app `ui/chatui.js`, `contacts.js` | **device** | ✅ but per device: a friend who adds your phone has not added your PC |
| **Hosting**: a site = one public Publish (`kind:page` card) + `set` record (`content`); browser resolves `yourname.byte` and `yourname.byte/about.html`; crawler finds every site | `mesh/shares.py`, `mesh/crawler.py`, byte-app `ui/hosting.js`, `finder.js`, [byte-app docs/HOSTING.md](../../byte-app/docs/HOSTING.md) | identity (name) + the hosting device | ✅ |
| **Live channels** `name.byte/gps` (sensor / GPS / camera streams, price per byte) | byte-mesh `mesh/livestream.py` | name + device | ✅ (phone A sensors and camera to PC, paid per byte, 2026-12-14; `tests/test_live.py` 2027-01-01) |
| **Programs** (sandboxed backend under a name, own sub-account with a limit) | byte-mesh `mesh/programs` (WebAssembly in wasmtime, computers only) | name + hosting device | 🔧 (`tests/test_programs.py` passes 2027-01-01; no program run between real devices yet, phones have no engine) |
| **Profile fields** (private / contacts / public free / public for BYTE; name, picture, home and work address, birthday; precision, consent, lookup by @name or address, paid field after a signed payment) | byte-mesh `mesh/profilefields.py`, byte-app `ui/pfields.js`, [PROFILE-FIELDS.md](PROFILE-FIELDS.md) (task 2b3b, 1.1.2027); selling usage data 💡 | identity | ✅ |
| **Balance**: since 16.12. ONE balance per profile (Account and Purse merged, offline is only a payment mode); staking in the wallet only (several stakes, 21 days each) | ARCHITECTURE.md §3/§4, PURSE-NOTES.md | identity | ✅ test coins |

**Gap in one sentence (14.12.):** names, devices and money already hung on the account key; contacts, chat and the short address
still hung on the device key, and the name system knew sub-levels (`blog.name.byte`) but no path mounts
(`name.byte/blog`), no stream and no program targets. **Closed 16.12. (0.72):** path mounts, `stream` and `app` targets,
the identity card with the short address, contacts and chat per identity (§10).

## 2. Target model

```
 12 words ──► ACCOUNT KEY = the identity (also the ledger account)
 │
 ┌──────────────┬───────────────────┼─────────────────┬───────────────────┐
 devices names contacts/chat profile balance
 (certificates) name.byte, @name (bound to the (signed record, Account + Purse
 PC, phone, + path mounts identity, delivered fields with (exists)
 laptop … (new) to any own device) visibility, new)
 │ │
 each device name.byte = main site (content)
 has its own name.byte/<folder> = another site (content)
 node key, name.byte/app/<p> = program (new target `program`)
 anonymous name name.byte/live/<c> = live channel (new target `stream`)
 (anonname.py) blog.name.byte = still works, same entry as /blog
```

Rules:

1. **The identity is the account key.** Nothing new is invented: it is the key that already owns names, the own-devices
 group and the balance. The 12 words restore it. A device key is only «this device of that identity».
2. **A device is coupled** exactly as today (own-devices certificate). New: the identity's public **identity card**
 `{account, devices: [device ids with role flags], profile_head, sig}`, signed by the account key, replaces the per-device
 address card wherever a *person* is meant. Only the devices the owner marks «reachable» are listed (see §5).
3. **Contacts bind to the identity.** A contact request carries the identity card; «accepted» means: every listed device of
 that identity may chat and call, and a message goes to whichever of them is online first. Own devices sync the chat
 through the own-devices group (encrypted, same as the backup in RECOVERY.md §4).
4. **Names point to the identity**, as today (owner = wallet). The `set` record gets **path keys** next to sub-level keys.
5. **No bought name:** the identity has an automatic short address, §4.

## 3. Address scheme (web-like, decision 18:44)

| Address | Meaning | Record entry (`set`) | Target kind | Today |
|---|---|---|---|---|
| `name.byte` | main site | `""` | `content` (site card) | ✅ |
| `name.byte/about.html` | a file inside the main site | (none, path inside the content) | | ✅ |
| `name.byte/<folder>` | another whole site under the same name | `"<folder>"` | `content` | 💡 (today only `folder.name.byte`) |
| `name.byte/app/<prog>` | a program (sandbox, task 311d) | `"app/<prog>"` | `program` (new) | 💡 |
| `name.byte/live/<channel>` | a live channel (task af74) | `"live/<channel>"` | `stream` (new) | 🔧 channel exists, no name mount |
| `sub.name.byte` | kept for compatibility | `"sub"` | any | ✅ |
| `@name` | the person (wallet + devices) | apex only | `wallet`, `node` | ✅ |

**Resolution of a path:** split the path, take the **longest entry key that is a prefix** of the path
(`app/shop` before `app`, `blog` before `""`), the rest of the path is the file inside that target. No entry matches: the
main site serves the path (as today). `app/` and `live/` are **reserved first segments**: a plain `content` site cannot
have a folder called `app` or `live`, so a program can never be confused with a page (`RESERVED` already lists `app`;
`live` and `id` are added).

**Why path mounts and not only sub-levels:** the maintainer wants it «like we know it from the web». A visitor types
`shop.byte/app/checkout` the way they type `shop.com/checkout`. Sub-levels stay valid (same fold rules, one more key form),
so nothing that works today breaks: `blog.name.byte` and `name.byte/blog` are two spellings of entry `"blog"`.

**Where the data comes from:** a `content` target is served by the device(s) that host the site card (as today, `host.sites`
in the signed offer, paid over the BYTE channel). A `program` target names the device that runs the sandbox. A `stream`
target names the device that publishes the channel. If the owner has several devices, several may be listed; the browser
takes the online one with the cheapest route (`route_selection`).

## 4. Automatic short address (no bought name)

The identity gets a **three-word address derived from the account key**, with the existing derivation of
`mesh/address.py` (`BYTE-address-v1`, 7776-word list, 4 check characters). Shown as `lime river fox · 7R4Z`, written as

```
lime-river-fox.id.byte
```

- `id` is a reserved apex label (added to `RESERVED`): nobody can claim `id.byte`, so `*.id.byte` can never collide with a
 bought name, and `lime-river-fox.byte` stays claimable as a normal name by anybody.
- Resolution: the identity card is gossiped like the address cards today (`addresses` / `addr_query`, same flood and
 eviction rules, 4 cards per address against floods). A `mix_up` (two identities, same three words) is shown with the
 check characters, as today for devices.
- Paths below work the same: `lime-river-fox.id.byte/live/gps`.
- Honest limit: the address **finds**, it does not **prove** (38.8 bits, see ADDRESS.md). Trust comes from the key, first
 contact by QR or invite code. A bought name is nicer, not safer; both point to the same key.
- Not chosen: a long hex address (`eb84c2…db73.byte`): nobody can type or say it. Not chosen: a free automatic *word*
 name in the main space: it would collide with bought names and is a free name through the back door (fees fund the team).

## 5. Anonymity (byte-entscheide: anonymous device names, @name is any word)

- The identity key is **pseudonymous**: no name, number, mail or IP is attached to it, ever. A profile is optional, field
 by field (task af74: private / friends / public free / public paid; decision 18:29 pure opt-in with a clear notice).
- **Device names stay anonymous** (`mesh/anonname.py`): the identity card lists device **ids**, no
 model, no host name. Spitznamen for own devices are visible only to the owner (0.23).
- **Which devices belong to an identity is revealed only as far as needed:** (a) to accepted contacts (in the contact
 handshake), (b) publicly for the devices that **host, run a program or stream** under a name (they are public by the
 owner's choice already: the offer carries `host.sites`). A phone used only for chat is never listed publicly; it is
 reachable through contacts only. Default for a new device: «private» (reachable by contacts, not listed in names).
- Relays see onions only; one relay knows both ends, from two relays none (byte-mesh `docs/PRIVACY.md`). Nothing changes
 here: the identity card is carried inside the onion, never in the relay layer.
- Money is already separated: traffic uses device keys, balance uses the account key (ARCHITECTURE.md §3). The identity
 card links them **for contacts and for named services only**, which is exactly what a bought name does today.

## 6. Change device, lose device, lose everything

| Situation | What the user does | What the network does | Status |
|---|---|---|---|
| New device | Settings > Devices > Add: scan QR or type the 8-character code on the old device | certificate signed by both, group synced, chat and contacts synced through the group (new), names and balance follow the account key | ✅ pairing; 💡 chat/contact sync |
| Device lost | on any other own device: Devices > Remove | signed revocation gossiped; the identity card is re-signed without that device; contacts update on the next handshake | ✅ revoke; 💡 card refresh |
| All devices lost | «Restore with 12 words» on a new device | account key back, names back (owned by the key), balance back from the backup copies on contacts/other devices + reconciliation lists (RECOVERY.md); the account key signs a **new root** certificate and revokes all old devices in one step (new: revocation by the account key, not only by a member) | ✅ words; 🔧 node wiring; 💡 revoke-all |
| Purse (chip) lost | nothing to do | gone, like cash (RECOVERY.md §2, decision 06:12) | ✅ by design |
| Name expires | renew in the app (fee into the next round's reward) | 30-day grace, then free | ✅ |

## 7. Conflicts, gossip, expiry (unchanged rules, listed for completeness)

- Names: first claim wins, order by signed time, a record cannot be older than first seen (10 min tolerance), one fee
 receipt pays one record, newest valid `seq` wins for `set`; 1-5 years, grace 30 days (NAMES.md §2-3). Path keys follow the
 same `seq` rule: one `set` record carries all entries.
- Identity cards: newest `seq` signed by the account key wins; a card lists at most 16 devices (`MAX_DEVICES`); a device
 not in a valid own-devices certificate chain is ignored by every node (`owndevices.wallet_of`).
- Short addresses: cards flood with eviction (ADDRESS.md); `mix_up` shown; later Kademlia responsibility when the mesh is
 large (already prepared in `Directory._trim`).
- After a long partition two nodes may disagree on a name until they exchange records (NAMES.md §8.2); same for cards.

## 8. Stage plan (small and undisputed first; big rebuilds as stages)

| Stage | What | Where (files) | Done when | Size |
|---|---|---|---|---|
| **E0** (this task) | Plan, decision rows, reserve `live` and `id` as labels | `docs/IDENTITY-AND-NAMES.md`, `the internal decision log`; byte-mesh `names.RESERVED` (+ `live`, `id`) | docs in main; `test_names` still green after the two words | S |
| **E1** ✅ 16.12. (0.72) | **Path mounts** in `set` records: keys `"<folder>"`, `"app/<x>"`, `"live/<x>"`; longest-prefix resolution; sub-levels kept | byte-mesh `names.check_entries` / `resolve`; byte-app `finder.js` (`.byte` loader), `hosting.js` («Host another site under this name»); `docs/NAMES.md` | `gartenwelt.byte/shop` serves a second site from the PC; `shop.gartenwelt.byte` opens the same; tests in `test_names.py` | M |
| **E2** ✅ 16.12. (0.72) | New target kinds `stream` and `program`; the live page and the program page claim `live/<c>` / `app/<p>` on an own name | byte-mesh `names.TARGET_KINDS`, `livestream.py` (af74), program module (311d); byte-app Live and Host pages | `name.byte/live/gps` opens the phone A stream on the PC by name; `name.byte/app/hello` answers | M |
| **E3** ✅ 16.12. (0.72) | **Identity card** (account key signs devices + roles + profile head), gossip like address cards, automatic short address `three-words.id.byte` | byte-mesh `mesh/identity.py` (new), `address.py` (derive from account key), `node.py` messages; byte-app Wallet / My profile shows the short address + QR | two PCs resolve `x.id.byte` to the right device list; `mix_up` test; offline cache | M |
| **E4** ✅ 16.12. (0.72) | **Contacts bind to the identity**: request carries the identity card, accept = all listed devices; delivery to the first online device; chat + contacts synced through the own-devices group | byte-mesh `contacts.py`, `owndevices.py` (sync payload), `node.py`; byte-app `contacts.js`, `chatui.js` | a friend accepted on the phone can write to the PC without a second request; message sent to the phone shows up on the PC | L |
| **E5** | **Profile record** under the identity (task af74 concept): fields with visibility, served by any own online device, paid fields over the BYTE channel like pages | byte-mesh `mesh/profile.py` (new), byte-app Settings > Me | a public free field is readable by name; a paid field pays the owner; a private field is never sent | L |
| **E6** | **Recovery wiring**: node serves backup/restore endpoints, 12 words revoke all old devices (new root), backup copies to own devices and chosen contacts | byte-mesh `node.py` (`/api/account/*`), byte `module/account` bindings; byte-app `profiles.js` restore flow | restore on a fresh PC: names, balance, contacts back; old phone cannot chat as me any more | L |
| **E7** | Rust core alignment: the core says «a device without a chip has no account of its own» (ARCHITECTURE.md §3), the Python node gives every profile an account; decide and document one rule | `docs/ARCHITECTURE.md`, byte `src/` | one sentence in ARCHITECTURE.md matches both implementations | S (decision) |

Order: E0 → E1 → E2 can go in parallel with E3; E4 needs E3; E5 needs E3 and the af74 concept; E6 is independent. Every
stage updates README status rows and the docs in the same change ([byte-doku-immer-aktuell]). Nothing online, nothing pushed.

## 10. Built 16.12.2026 (BYTE 0.72, tasks c1d7/0218)

decision of 16.12. «Ja» to the planned rows of the picture. What works now, and how it is shown:

| Address / feature | How | Evidence |
|---|---|---|
| `name.byte/<folder>` another site under the name | path keys in the `set` record, longest prefix wins, `blog.name.byte` = `/blog`; app: My names > Web paths > Add a path (site, folder word), Browse opens the second site with the rest of the path | byte-mesh `tests/test_identity.py` (`PathMounts`, `Devices.test_3`), byte-app `tools/identity_test.py` 23/23 |
| `name.byte/app/<prog>` a program | target kind `app` under `app/<label>`, Browse opens the program with the rest of the path (`PRG.open`) | same |
| `name.byte/live/<channel>` a live channel | target kind `stream` = `<device>/<channel>`, `POST /api/live/mount`, `watch` by address, the channel's `address` reads `name.byte/live/<channel>`; Browse goes to Live and watches it | same |
| `<three-words>.id.byte` automatic short address | identity key = own-devices group (or the account), signed identity card, gossip + query (TTL 3), offline cache, first claim wins (no back-dating), check characters on a mix-up; `id` reserved; My profile / My names show it with Copy and Share, paths below it like under a name | `Devices.test_1/2` (four real nodes: resolved two hops away), `ShortAddress` |
| Chat per identity | own-devices certificates ride in contact and chat messages (`own`), `may_talk` by identity, contact book synced between own devices, a message to a person goes to whichever device is in reach, every entry copied to the own devices (ticks follow), one chat per person in the app | `Devices.test_4` (friend accepted on the PC chats with the Tablet without a second request, copies on the PC, read tick back, removal everywhere) |

Decided by the build (open points 1 and 2 of §9): the typed form `lime-river-fox.id.byte` exists (next to the spoken
«lime river fox · 7R4Z»); a new device is private until the owner adds a path (nothing public without a card).
Not built: E6 recovery wiring (E5 profile fields built 1.1.2027, task 2b3b), E7 (unchanged); pending requests are not synced between own devices.

## 9. Open decisions for decision

1. **Short address form:** `lime-river-fox.id.byte` (recommended) or only the spoken form «lime river fox · 7R4Z» without a
 typed address.
2. **Default visibility of a new device:** private (recommended) or listed in the identity card.
3. **E7:** one account per profile on every device (recommended, matches the app today) or «no chip, no account» (Rust core).
