# BYTE Names: readable names for the network (concept, 2026-12-10)

Working name: **BYTE Names**. Status: concept plus a working prototype in byte-mesh (`mesh/names.py`, `tests/test_names.py`). Test coins only, nothing is bought, no real payment exists.

## 1. Goal

`myname.byte` instead of `SERVICE.NODE.byte`. A name belongs to a **wallet** (account key), not to a device, and points to anything published on BYTE: a page service, a node, a content hash, a wallet, or another name. The owner moves it between devices by signing a new entry. Subdomains (`blog.myname.byte`) are free for the owner.

## 2. How it works (no central registry)

A name is the sum of **signed records** of its owner. Everybody who hears the records folds them with the same fixed rules into the same state.

| Record | Meaning | Signed by |
|---|---|---|
| `commit` | first step of a paid claim (§14): `#<hash>` of name + salt + wallet, certified by the confirmers; nobody sees the name | wallet |
| `claim` | take a free name for **one year** (§14: price = seconds of relay wage by length (10^5 / 10^6 / 10^7) x the wage of a relay place, paid to the rule account and paid out again with the next round's reward; the own free name costs nothing and never expires); a paid claim reveals its `commit` with the `salt` | wallet |
| `renew` | one more year **from this payment**, at the price of the day; allowed during the grace period | owner |
| `set` | entries `{"": [targets], "blog": [targets], "*": [targets]}`, rising `seq`; newest valid `seq` wins | owner |
| `transfer` | give the name to another wallet; entries start clean | owner |

Targets: `service` (SERVICE.NODE.byte), `node` (key), `content` (hash), `wallet`, `name` (alias, max 3 steps). Checked for form; up to 20 entries and 4 targets each.

**Spreading:** records are public data. Nodes send them on every new link and after every new record (gossip, like address cards). A node that does not know a name asks its neighbours (TTL 3); the answer *is* the signed records, so a neighbour cannot invent or alter anything, it can only withhold. Records are cached on disk: resolving works **offline**. A third party can check a whole proof offline (`verify_proof`).

**Conflicts:** the first claim wins. Order = signed time, but a record cannot be older than the moment the node first saw it (beyond 10 min clock tolerance): **back-dating does not help**. Records from the future are refused. The same fee receipt cannot pay two records. Equal times: claim before renew before set before transfer, then record hash.

## 2a. Confirmed names: certified by the confirmers with a stake

Problem before: two parts of the network that were apart for long could both hand out the same name; after the merge one
owner lost the name and the fee. A neighbour could also hold back a newer `set`.

Decision (owner, 14.12.2026): names are confirmed like online payments, by the **confirmers with a stake**
(byte-mesh `docs/NOTARY.md`). How it works (`byte-mesh/mesh/names.py`, `node.py`):

| Step | What happens |
|---|---|
| Chain | Every new record names the record it follows (`prev`, the head of the name; empty for the first claim). The **slot** `nm:<name>:<prev>` gets at most one certified record. |
| Votes | The owner's node asks the confirmers over the free control channel (`vote_ask` with `name` and the known certified chain, 4 hops). A confirmer votes only for a record that follows the certified head, applies to the certified state (free name, owner's own name, look-alike and limit rules) and, for a claim or renewal, is covered by the owner's balance; at most ONE record per slot. |
| Certificate | Votes of more than 2/3 of the stake. It hangs on the record (`{record, cert, fee, fee_cert}`), travels by gossip (`name_certs`, on every new link, inside `names_reply`) and can be checked offline by anybody who holds the stake statements. |
| Fee | **Due only with the certificate.** A new claim or renewal carries no fee. First the slot is certified (a reservation, no money moves), then the owner's node pays the fee with the reference `namefee:<record id>`; the confirmers vote for that fee only while they gave the slot to this very record. A reservation whose fee does not come within 3 epochs (30 minutes) opens the slot again; once a confirmer voted for the fee, the slot stays with that record. |
| Provisional | A record without a certificate (made offline, or while no confirmer is reachable) works on top of the certified state on the devices that heard it and is shown as **not confirmed yet** (`confirmed: false`; app: Names and @name pages, card «Not confirmed yet»). The owner's node certifies it by itself when the confirmers are in reach again (online tick, chain order). A provisional claim must be covered by the owner's balance (no free flood). |
| Conflict | The certified record wins. A provisional record whose slot went to another record is **lost**; it never paid anything, so nothing has to be refunded. The app shows «Someone else's confirmed name came first · nothing was charged», the node says it once as an event. |
| Offline | A confirmed name works offline from the cache (records + certificates on disk). |
| Withholding | A name answered from the cache asks the neighbours again once a minute (`names_query`, 4 hops, answers carry the certificates); the newest certified record wins wherever it arrives, a stale branch never applies again. |
| Back-dating | A certified record counts from its certificate on, not from the time it was signed offline. |
| Startup | While nobody holds a stake, records keep the older form (fee inside, first-seen order), like payments keep the witness rule. Older records still fold as before while a name has no certified record. |

**Why «fee only with the certificate» and not a refund:** a refund would need the Team account's key in every node (or an
automatic rule receipt out of the Team account that every ledger must derive); a fee that is only paid after the slot is
certified needs neither, and a losing record never paid anything. The order «reserve, then pay» costs a second round of
votes (about 2-4 ms with the PC as main confirmer), nothing else.

Measured on real devices (15.12.2026, 0.40 build 35d6d5b/4dcf9b5, PC Genesis profile = main confirmer
with 99.8 % of the stake, the laptop and phone A confirmers with 1,000 BYTE each; scripts (internal test notes),
`e220_phone_c_ui.py`, output `e220_echt.log`, `e220_phone_c_ui.log`):

| Step | Result |
|---|---|
| the laptop cut off (all ways off over the node API, Wi-Fi itself untouched): links `[]` | claims `@e220echt` and `e220frei.byte`: stage **provisional**, `confirmed: false`, balance 4,060.00 before and after (no fee) |
| PC claims `@e220echt` | **confirmed** in 53 ms (certificate + fee) |
| the laptop ways back on | after 4 s the laptop resolves `@e220echt` to the PC's wallet, `confirmed: true`; its own claim and set are **lost**, event «another confirmed record came first; your provisional claim lost, no fee was charged» |
| the laptop's own node, online tick | `e220frei.byte` **confirmed** («1.00 BYTE fee to the Team fund, certificate of 3 confirmers»); balance 4,059.00: only this fee was paid |
| phone A app, cut off | My @name shows «@e220handy … not confirmed yet» and the card «Not confirmed yet · Waiting for the confirmers · fee 1.00 BYTE only when confirmed» (internal test notes) |
| phone A ways back on | confirmed after 40 s, the card is gone (`2-phone A-bestaetigt.png`) |

Found on the devices and fixed in 0.41: the price shown before a claim counted every name the wallet holds, the fee paid
with the certificate counted only certified ones (shown 2.00, paid 1.00); both count the same now
(`tests/test_names_confirm_nodes.py` test 3).

Honest limits: if two claims of one free name split the votes so that neither gets more than 2/3, that slot stays undecided
(the startup phase cannot split: one confirmer holds more than 2/3); certificates older than the unlocking time are checked
against the stake statements a node still holds (weak subjectivity, as for checkpoints); a neighbour that cuts a device off
completely (eclipse) can still hide records until another path exists, but never forge or reorder them; name heads are not
part of the ledger checkpoint yet. A record of the older form that lost against a certified record keeps its old fee
(test networks only). Tests: byte-mesh `tests/test_names_confirm.py` (12, unit), `tests/test_names_confirm_nodes.py`
(3, real nodes with a network split, price shown = price charged).

## 3. Squatting and mass registration

- **Since 15.12.2026 the fee goes to the rule account, not to a person (§11); from 16.12.2026 15:07 (0.71, task 0e32) it is no longer burned: it joins the next round's reward (20 % stakers / 80 % relays); the burning of 0.67 is superseded.** Old text, kept for the history: **Fee** per year in test coins, **paid to the Team fund** (decision by the maintainer, 11 Dec 2026, replaces the earlier "back to Genesis": domain income is for development work / the team; neither burned nor paid to relays nor to Genesis): 3 letters 64, 4 letters 16, 5 letters 4, 6 and more 1. Every name a wallet already holds raises the next price by one base unit (the 10th name costs 10x). Payee: the account (public key) of its own profile **"BYTE Team"** (own purse + own account, created with the normal "Add profile" of the app; the keys stay in the profile folder and in the encrypted vault, never shown), `eb84c243dd1e5155870f6ee82a873b7f4f57eeeeb6953de0ec95bcf75186db73`, hard-coded as `TEAM_ACCOUNT` in `mesh/names.py`. Every node refuses a fee receipt to any other account (also Genesis and the old burn address). The receipt is signed by the payer and sits in the ledger, so every fee can be traced to the Team fund; the app shows the payee next to the price, and the **Explorer** has the card "Team fund (name fees)" (Team account, total, latest fees; node API `GET /api/names/fees`). Fee receipts must be covered in the ledger (no fee from an empty account; tested). `GENESIS_ACCOUNT` only holds the test supply at the start (`testnet.py`).
- ~~At most 10 active names per wallet~~ **No cap per wallet since 16.12.2026 (§14):** the price is the only brake: every name costs 100,000 s (1,000,000 s, 10,000,000 s) of one relay place's wage per year, for ever.
- **Expiry:** one year from the last payment (§14), then a **30-day grace period** (still resolves, only the owner may renew), then it is free for everybody. The free random name never expires.
- **Reserved:** byte, search, genesis, wallet, node, relay, share, publish, republish, names, www, app, admin, bank, pay and more (list in `RESERVED`).

## 4. Look-alikes (safety)

Only `a-z`, `0-9` and a hyphen inside, 3-32 characters, lower case. **No non-ASCII, no punycode** (`xn--` and any double hyphen are refused), so Cyrillic or accented look-alikes cannot exist. Inside ASCII a **skeleton** is compared (rn=m, vv=w, cl=d, 0=o, 1=l=i, 5=s, hyphens removed): a name whose skeleton equals an earlier name of another owner is refused, and a record that bypasses the check is void on every node. Names that look like a node key (hex, 8+ characters) are refused.

## 5. Where it plugs in

- **Search:** the domain list (`POST /api/search/domains`) shows a `.byte` name instead of the long address when a name points to the service; authority/ranking is computed per *site*, so the name is an alias: all addresses of a site count once. A name cannot buy rank (ranking-protection rules stay the only input). Done in the app: hits on a named page show `yourname.byte` (node API `GET /api/names/aliases`, target -> name, lapsed names drop out). Not done: the node-side `/api/search/domains` list itself (it lives in the unmerged search branch) does not carry the alias yet.
- **Publish:** the Publish dialog gets an optional choice "Name": pick one of your names (list, no typing) and the app writes a `set` record pointing to the new item. Or claim a name there.
- **Account switcher:** names belong to the **active account's wallet key**; switching the account switches "My names".
- **Browser:** the address bar resolves `x.byte`: name -> target -> normal opening. Unknown name: "Name is free" with a Claim button. Old `SERVICE.NODE.byte` addresses keep working.

## 6. Brand names and disputes

Real brand names are **not** blocked automatically (that would be a central list and a censorship tool). Dispute sketch: (1) a complaint form signed by the claimant with proof; (2) a **dispute record** gets attached to the name and shown in the app ("disputed, owner not verified"); (3) the owner may answer with a signed statement; (4) a panel of volunteer, publicly named wallets can sign a **recommendation**; nodes and the app *show* it, nothing is taken away by force; apps may choose to hide disputed names by default. Fees are non-refundable, which discourages bulk grabbing. Legal claims against a real person stay outside the network.

## 7. Does ".byte" collide with ICANN?

Checked 2026-12-10 against the IANA list `tlds-alpha-by-domain.txt` (version 2026121000): **there is no TLD `BYTE`** today (also no `ONION`, no `LOCAL` in the root). Consequences and alternatives:

- No clash now. Risk: ICANN's new gTLD round could one day delegate `.byte` to a company; then a normal DNS lookup of `x.byte` would reach it, and BYTE names would be ambiguous *outside* BYTE. Inside BYTE nothing changes (names are resolved by the node, never by DNS). **Not checked:** whether an application for `.byte` exists in the current round; to be looked up in ICANN's application list before any public launch.
- Mitigation: the app never hands `.byte` to the system resolver; a plain browser outside BYTE does not resolve it at all. Do not promise outsiders that `x.byte` works in any browser.
- Alternative if it ever matters: `.alt` (RFC 9476, reserved for alternative name systems, never delegated), e.g. `myname.byte.alt`; the records stay the same, only the display changes.

## 9. Nicknames: `@name` for a person

Instead of the 64-character address (shown as `eb84c243…86db73`) a person owns a free-chosen handle like **`@hanspeter`**.
Friends type «Hans-Peter» and find one; a company or a site writes «questions: @support-acme». The invite code (QR / short
code) stays as the second way. **Anonymous:** the handle is any word, no real name is needed, it only points to an address;
the app shows that with a small mask icon and the words «any word, not your real name» (no explanation text).

**Same system, own space.** A nickname is a BYTE Name record whose name field starts with `@` (`mesh/names.py`, `NICK`).
Everything else is shared: the signed records (claim / renew / set / transfer), the fee receipt to the **Team account**,
gossip and the neighbour query, the first-claim rule, back-dating protection, the proof. Nothing was built twice. Apart from
domains:

| | Domain `name.byte` | Nickname `@name` |
|---|---|---|
| Points to | sites, services, content, nodes, wallets, other names; sub levels | the **wallet** of its owner (always) and the devices the owner names (`wallet` / `node` targets only, apex only) |
| Limit per wallet | ~~10~~ none (16.12.2026, §14) | ~~3~~ none |
| Price per year | **since 1.1.2027 (§14):** seconds of relay wage by length (6+ letters 10^5, 4-5 letters 10^6, 1-3 letters 10^7) x the wage of one verified relay place per second, no ladder; 16.12.2026-1.1.2027: 1 / 30 / 365 relay days; before: 3 letters 64 · 4 letters 16 · 5 letters 4 · longer 1 BYTE plus one base unit per name held | the same rule |
| Renewal, grace period (30 days), transfer | yes | yes (same records) |
| Reserved words | `RESERVED` | `RESERVED_NICK` = the domain list plus roles and «everyone» words: team, byte-team, staff, moderator, mod, security, bot, everyone, all, here, anonymous, anon, unknown, nobody, me, you, owner, founder, dev, developer, verified, service, info, contact, noreply, abuse, police, government, official-byte … |
| Look-alikes | skeleton rule inside the space | skeleton rule inside the space: `@h0lger` cannot exist next to `@holger`, `@hans-peter` not next to `@hanspeter` (hyphens are ignored); a bypassing record is void on every node |
| Collision between the spaces | ~~none~~ **since 15.12.2026 (0.48, §10): one word, one owner.** `@hanspeter` and `hanspeter.byte` are the same name; the skeleton rule runs across both spaces | |

**Claim:** `POST /api/names/claim {"name": "@hanspeter", "years": 1}`; the node pays the fee from the open profile's wallet to the
Team account, publishes the claim and a `set` record `{"": [wallet = account, node = this device]}`. `GET /api/names` returns
`nicks`, `nick` (the main handle, shown in Wallet and My profile: the one last set as main, else the oldest), `nick_limit`.

**Finding a person:** `POST /api/names/search {"text": "Hans-Peter"}` normalises what was typed (lower case, spaces to
hyphens, nothing else) and returns active handles: exact first, then «starts with», «contains» (hyphens ignored), then
look-alikes (same skeleton); if nothing matches exactly the neighbours are asked for the exact handle (the answer is the
signed records). Every hit says whether the person is already a contact, which named device is online, and the wallet.

**Contact by handle:** `POST /api/contacts/request {"text": "@hanspeter"}` sends the signed contact request to the device
behind the handle. New with this: a contact message to a device that is **not a direct neighbour** travels as an onion over
the normal route (`kind: contact`, same signed body, relays see nothing); the answer comes back the same way.

**Send to handle:** `POST /api/pay {"to": "@hanspeter", "amount": 25}` picks the online device behind the handle; in the app
the search hit and the contact's profile have «Send BYTE», the Send sheet says «to @hanspeter». What was typed may differ in
hyphens or look-alike letters (`@Hans-Peter`): the skeleton is unique in the network, so that handle is meant.

**Limits, said plainly:** a handle proves nothing about a real person (no verification, by design); companies should publish
their handle on their own site. A handle found by search is only as fresh as the records this node has heard (offline: cache).
The owner's device must be reachable for a contact request or a payment; a handle without any online device is shown as
«Not in reach right now». Tests: `byte-mesh/tests/test_names.py` (class `Nicknames`, 8 unit tests; `Network`: found two hops
away, contact request over the relay, payment to the handle), byte-app `tools/nick_test.py` 33/33 against three real nodes.

## 10. One name for everything: `@word` = contact address AND `word.byte` = own web site

> **Since 1.1.2027 16:38 (§15):** a device (its wallet) holds exactly ONE `@name`; choosing another one replaces it (the node
> gives the old one up with a record `give`, the free random name can be taken back for nothing). Extra `word.byte` web names
> exist again: any number per wallet, the same price by length, typed as `word.byte` in the app («Add a web name»). The rest of
> this section (one word = one owner across both forms, the site in the handle, main name) stays as it is.

the maintainer bought a name on the phone A and saw several names plus «yourname.byte» under Host, and asked whether that is the same.
It was not: `@name` (contacts) and `name.byte` (sites) were two spaces with two purchases. Now there is **one name**:

- **What you buy is `@word`.** Friends send a contact request with it (instead of the QR code, the invite stays as the second
 way), BYTE goes to it, and **the same word opens your web site at `word.byte`**. `POST /api/names/check|claim` turn a typed
 `word` or `@word` into `@word`; a typed `word.byte` is a web name of its own since 1.1.2027 (§15; 15.12.2026-1.1.2027 it
 meant `@word` too and no domain was sold).
- **One word, one owner.** `names.same_word`: the skeleton rule (look-alikes, hyphens) compares the word without `@` across
 both spaces, in `can_claim`, in the fold (`_skeleton_blocked`, consensus: a bypassing record is void everywhere) and in the
 confirmers' vote. The same wallet may hold both forms of its word (its older domain wins for the site).
- **The site lives in the name.** A handle's apex entry may carry, besides `wallet` and `node`, **at most one** site target
 (`content`, `app` or `service`, `SITE_KINDS`). `resolve("word.byte")`: no older domain of that word → the site of `@word`
 (`no-entry` if it has none, with `handle`); no sub levels (`blog.word.byte` = `no-entry`). Aliases (Search shows
 `word.byte` instead of a node address) include the sites of handles. A neighbour asked for `word` also answers with the
 records of `@word`. `POST /api/names/site {"name": "word"|"@word", "value": <publish id>|null, "kind"?}` swaps only the site
 target; wallet and device stay.
- **Main name.** `POST /api/names/main {"name": "@word"}` publishes a `set` with the same entries and `"main": true`; the
 newest such set makes it the main handle (`nick_of_wallet`, and `nick_of_device` for contacts). A site set on another name
 does not move it. `GET /api/names` gives each handle `web` (`word.byte`), `site`, `main`, the main one first.
- **One tap = one action (idempotent).** The same claim within 10 minutes returns `{"already": true, "price": 0}`; a renewal
 while another renewal of that name is still unconfirmed, or within 2 minutes of the last one, returns
 `{"already": true}` without a new record and without a fee. The app keeps the buttons off until the node answered.
- **App:** one page **My names** (Wallet card, Settings > Me > My names): the main name big, `word.byte` under it, the state in
 plain words («Confirmed · valid until …», «Not confirmed yet · works on devices that already heard it», «Expired · renew
 now»), one sentence what it is for, round actions **Share** (text «Add me on BYTE: @word»), **Web site** (opens Host with
 that name) and **Renew · price**; other names below with **Main name**, **Web site**, **Renew**; older domains under «Older
 web names». **Host** offers only the own names as chips (main name first), no text field, no purchase; without a name it
 offers «Choose your name». Names never appear in a nearby list (anonymity: only who knows the word can ask).

**Why several names on the phone A (15.12.2026):** `@e220handy` was claimed by the test agent of task e220
(confirmed names, real phone A test) on the maintainer's wallet; the maintainer's own purchase is `@jesus` (3 years). The old page showed the
test name as «My @name» with a «Renew · 1 BYTE» button; it was tapped twice :26 and 09:58:33 and both renewals were
certified (2 × 1 BYTE). Because the wallet already held a handle, the price ladder doubled `@jesus`: 2 × 4 × 3 = 24 BYTE
instead of 12. Detail (internal test notes).

**Real devices 15.12.2026 (0.48 , 0.49 on phone A, PC, the laptop, phone B):** on the phone A `@jesus` was set as main
name; 15 test BYTE went back from Genesis to the phone A for the costs the
test name caused (1 BYTE test claim, 2 × 1 BYTE renewals, 12 BYTE price doubling of `@jesus`), receipt certified, phone A
balance 3260.14 → 3275.14. 0.49: the state line follows the certified ownership, so a waiting change no longer makes a
confirmed name read «Not confirmed yet».

Tests: `byte-mesh/tests/test_names.py` (`test_one_name_for_contact_and_site`, `test_older_domain_of_the_same_owner_comes_first`,
`test_main_name`, network test: claim spreads, site swap, double claim and double renewal pay once), byte-app
`tools/names_test.py` (one-name flow against a real node) and `tools/nick_test.py` (three real nodes, request over a relay).

## Fees flow back to the network

**Your fee is shared with everyone who runs BYTE in the next round.** A name fee (an own `@name`, its renewal) goes to
`names.FEE_TO = reward.RULE_ACCOUNT`, an account without a key: nobody can spend from it, not a company, not a founder.
The first round that opens after the epoch of the fee's certificate pays it out again (`names.Names.pot_fees`, since 0.71,
task 0e32), on top of the new BYTE of that round. In a network whose genesis name carries `fees:work` (every block since
0.133) the fee is paid apart from the issuance, by work: 80 % to the relays by the traffic other places paid them for in
that round, 20 % to the stakers by stake; no relayed traffic in the round = all to the stakers, no stake = all to the relays,
neither = equally to the chip places of the closing list (byte-mesh `docs/REWARD.md` §36). Nothing is kept, nothing burned.

![Fees flow back to the network](images/fees-flow-back.svg)

Where people see it (byte-app, task a9ed): the name page («Your fee is shared with everyone who runs BYTE in the next
round · nobody keeps it»), History and Earnings (every round reward split into *New BYTE* and *From network fees*, the
opened row «Name fees shared with everyone»), the Explorer (a round's fee pot and «Where from»: the name claims and
renewals behind it, `names.Names.pot_sources`, round event `fee_from`). Other prices are no network fee: relay wages go to
the relay, the price of a contact request to the person asked, visitor prices to the owner.

## 11. Free name for everyone, own name for a fee to the relay pot

- **Every wallet gets a random name for free**, like the anonymous network name («BYTE-Glen15»): `@<word><6 digits>`, e.g.
 `@moss946894`, derived from the wallet key (`names.free_names`, four candidates in case another wallet's free name came
 first). The node claims it by itself when the wallet holds no handle (`Node.names_free`, also offline = provisional until
 the confirmers certify it; switch for tests `BYTE_FREE_NAME=0`). Claim and renewal of the free name cost nothing, and
 since 16.12.2026 it never expires (§14); there is no limit of handles and no price ladder any more.
- **Choosing an own name (changing the name) costs the fee** (§14: seconds of relay wage by length (10^5 / 10^6 / 10^7) x the wage of a relay place,
 protection against grabbing names by script, and it goes over the confirmers/relays with a commit-reveal). The own name
 becomes the main name; the free name stays and keeps working.
- **The fee goes to nobody:** payee `names.FEE_TO = reward.RULE_ACCOUNT`, the account without a key that holds the fair
 launch supply and pays the round reward to the relays (byte-mesh `docs/REWARD.md` §8). Confirmers vote only for a fee to
 this account. Fees paid to the Team fund before (e.g. `@jesus`, the test names of task e220) stay valid.
- **The free form is reserved:** word + 6 digits (and look-alikes such as `glen4829l3`, `glen-482913`) only the wallet whose
 free name it is may claim (`names.free_like`), so a script cannot block the free names of others.
- App: My names shows the free name with «Your free name» and **Change name**; the choose page shows the price and
 «Your fee is shared with everyone who runs BYTE in the next round · nobody keeps it» (since task a9ed; before «goes to the
 relay pot, not to a person»). Explorer names the account «Round reward (mints, pays fees out again)».
- Tests: byte-mesh `tests/test_names_free.py`, byte-app `tools/free_name_test.py` (screens (internal test notes).

## 12. Add contact finds only the exact name

«Find by @name» finds a person only by the **exact** name; capitals, spaces, hyphens and the @ do not matter (« HANS
peter » finds `@hanspeter`), a part of a name or a look-alike finds nobody, and nothing is suggested while typing
(anonymity, like «no nearby list»). Nothing found says so in a sentence: «No one is called @…» or, for a device name such
as `BYTE-Brook2E` (the anonymous name of a device, not a contact name), «… is a device name, not a contact name». Node
`Node.nick_search` (`hint`: device / none / short), `names.device_like`; app `NK.notFound`; test byte-app
`tools/nick_test.py`.

## 13. Paths under a name and the short address

Like the web: a name carries **path keys** next to its sub levels. `name.byte/<folder>` = another whole site of the
owner (`content`), `name.byte/app/<prog>` = a program (`app`, Host > Program), `name.byte/live/<channel>` = a live channel
(`stream` = `<device>/<channel>`). `app/`, `live/` and `id` are reserved first segments; `blog.name.byte` and
`name.byte/blog` are one entry; the longest matching prefix wins and nothing matching means the main site serves the
path. Paths cost nothing (a `set` record), only claim and renewal pay. **Short address:** every identity (the own-devices
group, or the account of a lone device) has `three-words.id.byte` for free, from its key like a device address; `id.byte`
can never be bought, so it never collides; the signed identity card travels like address cards, first claim wins, a
mix-up shows the check characters. The same paths work below it. Details: byte-mesh `docs/IDENTITY.md`; app: My names >
Web paths (Add a path: where, what, folder word), My profile shows the short address.

## 14. Price = seconds of relay wage (steps of ten) x the wage of a relay place; one year; commit-reveal; no caps

**The rule.** A name of one's own choice costs, for registering AND for changing (a change is a new claim), what **one
verified relay place earns in a number of seconds** (its average daily wage from the round reward of the day before, divided
by 86,400), in steps of ten like every other step of the network (decision 1.1.2027 15:53; until then 1 / 30 / 365 relay days):

| length of the word | seconds of one place's wage | that is | the app says |
|---|---|---|---|
| 6 characters and more | 100,000 (10^5) | ≈ 1.2 days | «≈ 1 day of relay earnings» |
| 4-5 characters | 1,000,000 (10^6) | ≈ 11.6 days | «≈ 12 days of relay earnings» |
| 1-3 characters | 10,000,000 (10^7) | ≈ 116 days | «≈ 4 months of relay earnings» |

(1-3 character names exist since this rule; before, three was the minimum.) The same for `@word` and `word.byte` (one
name, §10). A paid name is valid **one year from its last payment**; **Renew** costs the price valid on the day it is paid
and starts the year again; after the year and the 30-day grace period the name is free for everybody. The random free name
(§11) stays free and **never expires**. The fee goes to the rule account and is paid out again with the next round's reward,
20 % stakers / 80 % relays (decision 15:07).

**Why this anchor.** The price in BYTE falls by itself with every new relay place (and with a halving under the older rules; the flat rule of 0.132 has none) (more places =
smaller wage per place); the price in effort stays the same for ever: a name costs every participant about a day (12 days,
4 months) of relay earnings, in round 0 and in round two million alike. No table, no market, no price feed, no cap, no tier per
wallet, no special account. Hoarding is a permanent cost: 1,000 names = about 1,160 relay days a year.
Task caf2 compared the alternatives (a fixed amount stays practically free for decades, a fraction of the round reward or
of the circulation grows in effort by 10^5 with the network).

**How every node computes it (byte-mesh `mesh/nameprice.py`, `names.Names.price_at`, `nameprice.of_wage`).** The daily
wage = what the rule paid to relay places (reward receipts of the roles «relay» and «start», `mesh/reward.py`) in the
reference day, divided by the number of distinct accounts it paid, per round with receipts, times the rounds of a day (86 at
1000 s); the price = that wage x the seconds of the step / 86,400, integer arithmetic. Every node derives the reward receipts
itself from the same closing lists, so every node that agrees on the lots computes the same price; integer arithmetic. The
**reference day** is the last complete day (144 rounds) settled everywhere when the certificate's round began, so the
price changes once a day and the app can show the price that will be charged (`names_check` → `price`, `seconds`,
`days_text`, `wage`, `places`, `known`, `basis`). Before the first complete day the rounds settled so far count, normalised
to a day. **Day 0** (decision 1.1.2027 15:49/15:50): without any receipts (the first rounds of a network, a day the network
stood still) the EXPECTED wage stands in: the relay pot of a day divided by the number of verified relay places the network
has (`Node._relay_places`: the accounts the rule paid in the last settled round with receipts; before the first one the chip
places the node saw revealing in the beacon, its own included; `basis` «places»). Until 1.1.2027 the denominator was one
(one place got the whole pot of the day, `basis` «pot», 2.2 ZB in era 0), so at the start of a network a six-letter name
cost as much as every place together earns in a day; a node that knows no place at all still divides by one. The lab
(`tools/lab_name_day0.py`, 4 places, 1.1.2027): round 1 637 EB instead of 2.54 ZB, and from round 3 the receipts give exactly
the same 637 EB (the expected and the measured wage are the same pot shared among the same places). The reference round of a
record is the round of its fee certificate's epoch (every node sees the same certificate); the older form that carries its
fee uses the round of its own time. A confirmer votes for a fee only when it is at least its own computed price; a third
party checking a proof offline (`verify_proof`) has no receipts and checks the signed receipt, not the price.

**Commit-reveal (like ENS).** Before this rule a confirmer or relay saw the clear name in the vote request and could claim
it first with its own key. Now a paid claim has two steps: (1) the owner's node publishes a **commit** record
`#<hash>` with hash = sha(name, salt, wallet), the confirmers certify it (slot `nm:#<hash>:`, no money moves, the wallet
must only be good for the cheapest name); (2) in a **later epoch** the claim is published with `commit` and `salt`
(the reveal), certified like before, then the fee. Confirmers vote for a paid claim only with a commit certified in an
earlier epoch and not older than `COMMIT_EPOCHS` (144 = one day); the vote request carries the commit bundle along.
Whoever sees the reveal can only make a younger commit, which never passes against it. The app shows the first step as
«Reserved · confirmed in a few minutes»; the node's online tick reveals by itself (`Node._names_reveal`). A reservation
that finds the name taken by then is dropped without any cost; a second tap while reserved changes nothing. Offline, a
paid name is therefore only reserved (the name stays hidden), not provisionally active; free names and all other records
(renew, set, transfer) need no commit and keep working provisionally. The salt stays in the node's `names.json` until
the reveal.

**Gone.** The price ladder (every held name raised the next price), `MAX_NAMES` 10 / `MAX_NICKS` 3 per wallet,
`MAX_NAMES_TOTAL` 20,000, `MAX_YEARS` 5 and the `years` field (an older record with `years` 1 is the same; other values
are refused); «Limit reached» and the «For how long?» chips in the app. `MAX_RECS_PER_NAME` (60 records per name) and the
bundle bound stay: they are message and memory bounds, not economic caps.

**App.** Choose page: the price as a byte amount with «≈ 1 day / ≈ 12 days / ≈ 4 months of relay earnings» (on day 0 a
note: what one of the N verified relay places is expected to earn), «Valid one year, then
renew at the price of that day», the fee «goes into the next round's reward». My names: «Confirmed · valid until <date>» or
«never expires» for the free name, **Renew 1 year · <price>** (today's price from the node, `renew_price` / `renew_text`
in `GET /api/names`), pending «Reserved · confirmed in a few minutes, then the fee <price>». Short names are allowed from
one character.

**Tests.** byte-mesh `tests/test_names_price.py` (price per length, reference day, deterministic between stores, a missing
round changes nothing, no receipts = the expected wage (pot / verified places, whole pot without places; `tests/test_names_day0.py`
for `Node._relay_places` and the whole chain), price falls with growth (and with halvings under the older rules) but stays 100,000 s of a relay place, term
and renewal, old `years` refused, free name never expires, commit-reveal: no commit / same epoch / wrong salt / another
owner / copycat / forgotten after a day / the commit hides the name, no caps: 20 names at one price, code scan for the old
limits and the ladder), `tests/test_names*.py` adapted, `tests/test_names_confirm_nodes.py` on real nodes (reserved offline,
revealed and paid in the next epoch, the price shown is the price charged, 2 and 5 letters cost 10^7 and 10^6 seconds),
byte-app `tools/nick_test.py`; the dress rehearsal step «name» (byte-mesh `tools/start_rehearsal.py`) checks reveal, fee
and «price shown = price charged»; `tools/lab_name_day0.py` buys a name on day 0 of a fresh network without any test wage
(price on every node, reveal, fee = price shown, the fee paid out in the round `pot_fees` names, the app page).

## 15. ONE `@name` per device, a rename gives the old one up, web names without limit (1.1.2027 16:38)

**The rule (the owner, 1.1.2027 16:38; replaces «3 handles per wallet» of 12.12.2026 and «the free name stays next to the
chosen one» of 16.12.2026).** Every device (its wallet, the chip's purse) holds **exactly one `@name`**: the free random name
(§11) until a chosen one replaces it. **Renaming costs** the fee of the new name (§14) and **gives the old handle up**; the
own free name can be taken back for nothing at any time (it replaces the chosen one then). Next to the one handle a wallet
holds **any number of `word.byte` web names**, at the same price by length, linked to the wallet and shown under its handle.

**How it works.**
- A new record op **`give`** (byte-mesh `mesh/names.py`): the owner gives a name up, no fee; the ownership period ends at the
  record's time and the name is free for everybody from that moment (`state` → `free`, `given`). A stranger's give changes
  nothing (owner check in the fold). Confirmers vote for a give like for a renewal (owner, active or grace).
- **The confirmers refuse a second handle** (`vote_for`): a claim of `@word` by a wallet that holds another active handle in
  the certified state gets no vote until that handle is given up (`Names.other_nick`). Web names are not counted.
- **The node gives up by itself** (`Node._give_other_nick`): before it claims a new handle (free or paid, in the reveal of the
  commit-reveal or right before the record of the older form), it publishes the give for the handle it holds. A handle the
  confirmers never certified (the free name of the first start, claimed before any stake existed) is given up in the older
  form (no `prev`), so nothing waits for a certificate that can never come. Event: «@old given up for @new: one @name per
  device».
- **API.** `POST /api/names/check {"name": "word"|"@word"}` → the one handle, with `replaces` = the handle held now (if any);
  `{"name": "word.byte"}` → a web name (`domain` true, `replaces` empty). `GET /api/names` lists `nicks` (one) and `mine`
  (the web names).
- **App** (byte-app `ui/nick.js`): My names shows the one handle, «Web names» with every `word.byte` and «Add a web name»,
  «Change your name · one @name per device · a new one replaces @old»; the Choose page says which handle is given up; a new
  page «Add a web name» (input + `.byte`, price «same price as a @name of that length», claim).

**Why.** One person, one handle: a @name is an address people remember and pay to, a second one would only serve
impersonation or hoarding; web names are sites and may be many. The price (§14) stays the only brake on web names.

**Tests.** byte-mesh `tests/test_names_one_handle.py` (give in the older form frees the name at once and anybody may take it;
a stranger's give changes nothing; the confirmers refuse a second handle until the give; web names without limit next to the
one handle, one word one owner across both forms; a node renames its free name away and back and holds web names apart; a
never-certified handle is given up in the older form), `test_names_free`, `test_names`, `test_names_confirm_nodes` (the
rename gives `@owner` up, certified), byte-app `tools/nick_test.py` (one handle in My names, web name `shop.byte` bought at
the same price as a 4-letter handle).

## 8. Open decisions

1. ~~Fee per year in real coins.~~ **Decided 16.12.2026 (§14):** seconds of relay wage by length (10^5 / 10^6 / 10^7) x the wage of a relay place, one year, commit-reveal, no caps. Payee since 15.12.2026 the rule account without a key (§11), paid out again with the next round's reward (16.12.).
2. ~~Ledger anchoring~~ **Solved 14.12.2026 (0.40, §2a):** records are certified by the confirmers with a stake; after a long partition the certified record wins, a provisional one loses without having paid.
3. ~~Withholding~~ **Solved 14.12.2026 (0.40, §2a):** records form a chain with certificates; a name from the cache asks the neighbours again every minute and the newest certified record wins. Limit: a neighbour that cuts a device off completely can delay, not forge.

## 9. What exists

`byte-mesh` branch `namen`: `mesh/names.py` (rules, fold, resolve, proof), node messages `names`/`names_query`/`names_reply`, API `GET /api/names`, `POST /api/names/{check,resolve,claim,renew,set,transfer}`, 22 tests (`python -m unittest tests.test_names`) incl. double claim, back-dating, forged signature, wrong/low/reused/uncovered fee, look-alikes, mass registration, expiry and grace, move between devices, transfer, offline proof, and three real nodes. `byte-app` branch `namen`: "My names" in the wallet and the address bar.
