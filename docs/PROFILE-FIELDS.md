# Profile, field by field: private · contacts · public free · public for BYTE (built 1.1.2027, concept 14.12.2026)

*Built 1.1.2027 (task 2b3b): the profile fields with four levels, precision, consent, risk line, «make everything private», lookup by @name or address and the paid field after a signed payment (byte-mesh `mesh/profilefields.py`, byte-app `ui/pfields.js`). Selling **usage data** is not built (💡, waits for the lawyer question below). Decisions: `the internal decision log` rows 14.12. What exists is marked ✅, the rest 💡. Status legend in the [README](../README.md#status-levels).*

## the maintainer's decisions (the frame of this concept)

1. **Pure opt-in** Nothing is recorded or sold unless the owner switches it on in the profile, field by field.
 «Record and sell my usage data» is one more such switch, off from the factory. the maintainer finds that fair.
2. **Rules and consent at the moment of switching on**, in plain words: you can be identified (who / where),
 what is fetched once can be kept by the one who fetched it, your own responsibility. Per field the owner also sets
 **how precise**: exact location or only the city, age or date of birth.
3. **Whoever shares name or address wants that**, as elsewhere on the internet; whoever wants to **earns BYTE** when
 somebody looks it up. **Reselling is forbidden** in the terms of use.
4. Goal: a **workable, clean way instead of a ban**. Revocation, data of third parties, re-identification and the consent
 texts are solved below.

## What exists today ✅

| Today | Where | What it is |
|---|---|---|
| Name and picture | byte-mesh `mesh/contacts.py` `my_profile`, byte-app Settings > My profile (`settings-hub.js`, task 9158 «Me») | what contacts see, nothing else; exchanged only in a contact request |
| @name and bought names | `mesh/names.py`, byte-app `ui/nick.js`, `ui/names.js` | the only public part of a profile: a name that resolves to the device |
| Rough region, opt-in | `node.py` `map_cell` (2-degree cell) | only when the owner opted in, for the Network Explorer map |
| Live channels | `mesh/livestream.py`, byte-app `ui/live.js` (0.26, `docs/LIVE.md`) | location, battery, motion, camera as channels: **the first fields that are already sold per byte**, with who (anyone / contacts) and the warning sheet of decision|
| App profiles | byte-app `ui/profiles.js`, `docs/PROFILES.md` | several identities on one device (own keys, own purse), not a public profile |

So the pieces are there: a profile with name and picture (contacts only), names (public), one opt-in region, and live
channels that are fetched and paid per byte. What is missing is the **one profile sheet** where every field has its
visibility, precision, price and consent.

| Built 1.1.2027 ✅ | Where | What it does |
|---|---|---|
| Profile fields: name, picture, home address, work address, birthday | byte-mesh `mesh/profilefields.py`, byte-app `ui/pfields.js` (My profile › «Profile: who sees what») | one card per field: value, **Only me · Contacts · Everyone · For BYTE**, how exact, price of one look; **everything «Only me» from the factory** |
| Precision | same | name: nickname / real name · address: country / city / full · work: city / full · birthday: age group / age / full date |
| Consent | same | going more public or more precise shows the text below once; the node keeps time, text version, level and precision per field (`consent`), a new text version asks again |
| Risk line and panic off | same | «Low / Medium / High» from the public fields together; «Make everything private» drops every field at once |
| Lookup | `POST /api/profile_fields/look {to}` (@name, three words or device), app page «Look up a profile», «Profile» on a contact's page | onion request `{kind: "profile"}` to the owner's device: free fields with value, contacts fields only for a proven contact, paid fields with label and price only, private fields not named |
| Paid field | `POST /api/profile_fields/buy {to, field, price}`, app button «Show for X» | the viewer pays the owner with a normal signed receipt (note «Profile view · Birthday · <tag>», tag = 12 hex digits of SHA-256 of a secret only the viewer holds), then fetches with receipt id and secret; the owner checks the receipt (to itself, the field and tag in the note, secure in its ledger, at least the price) and only then sends the value. A viewer that is no contact asks without its device id, so the owner sees only the paying account, as with every payment; a price that rose since it was shown is refused; a second look uses the same receipt, nothing is paid twice |
| Earned from profile views | owner's History row «Earned from profile views · Birthday · seen by …», Profile page total and count; the viewer's row «Profile view» | |
| Under 16 | same | a birthday under 16 keeps every field off «Everyone» and «For BYTE» |
| Only the owner's interface | byte-mesh `mesh/apps.py` OWNER_ONLY | no paired app reads the values or pays for a look |

No network rule changes: rounds, mint and consensus never read a profile field; it is a service of the owner's device like
a hosted site. Tests: byte-mesh `tests/test_profile_fields.py` (unit + four real nodes), byte-app `tools/pfields_test.js`.
Lab proof 1.1.2027: owner @name looked up, «Show for 2.5 kB», owner +2,500 BYTE, viewer −2,500 BYTE, History row.

## The model ✅ (usage data 💡)

**One profile = a signed set of fields** published by the owner's device, like a hosted site or a live channel: the
offer carries the field list with visibility and price, the content is fetched (never pushed) over the BYTE channel.

| Field (examples) | Precision steps the owner picks | Factory setting |
|---|---|---|
| Picture | none · small (64 px) · full | contacts |
| Name | nickname · real name | contacts, nickname |
| Address | country · city · street | private |
| Company address | hidden · city · full | private |
| Birthday | hidden · age group (18-24 …) · age · full date | private |
| Live channels (location, battery, motion, camera) | city · 1 km · exact (location); as in `docs/LIVE.md` | off; location and camera contacts-only |
| Usage data 💡 not built | aggregated per week · per day · raw events | **off**, needs the full consent text below |

Visibility per field, four levels: **private** (device only) · **contacts** (confirmed contacts, proven by the
contact's key as in `livestream.serve`) · **public, free** · **public, for BYTE** (whoever fetches pays the owner's price
per byte, relays as always). The owner changes a level at any time; the next fetch follows the new level.

Nothing is stored anywhere but on the owner's device. A fetch is a request to the device; while it is off, the field is
not available (as with files and streams). A «profile card» a contact already holds is a copy on
that contact's device: it is what the warning means with «can be kept».

## Consent text (English, short; shown once per field group when it goes on)

> **Before this goes public**
> You are about to share **{field}** ({precision}) with **{anyone | your contacts}**{, for {price} per byte}.
> Whoever may see it can work out **who you are and where you are**, especially together with your other fields.
> What somebody fetched once can be **kept by them**; switching off stops new fetches, it does not delete copies.
> You do this **by your own choice and on your own responsibility**. Reselling what you share is forbidden by the
> BYTE terms of use; BYTE itself keeps nothing.
> [Not now] [Share]

For **usage data** (decision) the sheet adds one paragraph:

> **Record and sell my usage data**
> Your device will keep a log of how you use BYTE (pages, searches, channels; **never** chat content, contacts or what
> other people do) and offer it {aggregated per week | per day | as raw events} to anyone who pays {price} per byte.
> Buyers get access while this is on; they may analyse it for their own purpose only, not resell or re-identify you.
> You can stop at any time; buyers lose access to anything newer than that moment.
> [Not now] [Record and sell]

The tick is stored on the device with time, text version and the chosen precision (`consent.json`), so «what did I agree
to» is always answerable, and a changed text asks again.

## The hard points, solved

**Revocation.** Three rules, all enforceable because BYTE only ever fetches:
(1) *New fetches stop at once*: the field leaves the offer, every later request is refused («no longer shared»), exactly
like a revoked file grant (`mesh/filegrant.py`).
(2) *Access, not copies, for paid data*: a buyer of usage data gets a **subscription** (a live channel with a key per
buyer), never a download of the archive; the archive stays on the owner's device and is served piece by piece with an
**expiry** (e.g. 30 days per piece, the buyer re-fetches while allowed). Revocation ends the subscription; what the buyer
already fetched it may keep for its own analysis within the expiry, then the terms oblige deletion.
(3) *Honest limit*: a copy on another device cannot be pulled back by technology; the consent text says so. The terms
make resale and re-identification a breach, with the fraud-proof mechanism as the sanction (`mesh/fraud.py`: a proven
breach blocks the buyer's key everywhere, like a double spend).

**Data of third parties.** The usage log records only the owner's own actions, never other people: no chat content, no
contact names or keys, no device ids of others, no counterpart of calls. Pages and searches are logged by **domain and
category**, not full URL with query (a query can name a person). Live channels of others that the owner watched are
logged as «watched a channel» without owner. A filter list runs before anything leaves the device (`usage_filter`), and the
app shows the owner the exact lines that would be sold («Preview what buyers get») before the switch goes on and at any
time after.

**Re-identification.** Per field the owner picks the precision; the profile sheet shows a **risk line** computed from
the fields that are on: «Name + street + exact location = identifiable; nickname + city + age group = low». For sold
usage data the default is **aggregated per week** with **noise** (counts rounded to 5, small counts dropped, times to
the hour, location to the city or a 10 km cell); raw events are a separate, explicitly worse step the owner must choose.
Buyers of aggregated data cannot join it to a name unless the owner also made name and address public, which the risk
line says.

**Who buys, and what for.** A buyer is any BYTE account that pays per byte, so the owner cannot know who it is unless
the buyer is a contact. The terms (accepted by every app user) forbid resale, re-identification and use against the
owner; breach = fraud proof = key blocked. Payment itself does not reveal the owner either: the data comes over relays
like everything else.

## Honest assessment

**Law (national data-protection act DSG, revised 1.9.2023; EU GDPR for users in the EU).** Sharing one's own data knowingly is lawful; the
owner is the data subject and the controller of the publication at once, and BYTE as a protocol stores nothing. What
matters legally is the **buyer**: whoever fetches and uses personal data becomes a controller with duties (purpose
limitation, information, deletion, no profiling with high risk without explicit consent, DSG art. 6 para. 7; sensitive
data such as health, religion, biometrics or precise location patterns need explicit consent and must not be passed
on without it, DSG art. 30 para. 2 lit. c). Consent must be free, specific, informed and revocable (GDPR art. 7, DSG art.
6 para. 6); «sold once, gone forever» would not be a valid consent model, the subscription model above is. Minors: no
selling of fields for users under 16 (GDPR art. 8), the app should not offer the switch there. Open question for a
lawyer: whether BYTE (the team that publishes the app) is a «provider of a data marketplace» with its own duties under
the EU Data Act / Data Governance Act (data intermediation service), which would require registration. Conclusion: the
model is workable if the buyer side carries the duties, the owner keeps the kill switch, and the texts are honest.
Sources used (not checked against full text): an online commentary on DSG art. 6 para. 6-7, Vischer DARO slides on the
revised DSG (art. 30), the data-protection commissioner's guide to the new DSG (2022).

**Misuse.** The two real dangers are **stalking via exact live location** and **identity theft via name + address +
birthday + picture**. Mitigations in the model: location channel off and contacts-only from the factory, precision
steps (city first), the risk line, the consent text naming «where you are», no public field for the full date of birth
without an explicit worse step, and a one-tap **panic off** that drops every public field and live channel at once.
Nothing protects against an owner who deliberately publishes everything; that is decision («wants that»).

**Market value of such data (honest).** Estimates differ by a factor of ten depending on what is measured: Proton (2024
analysis of platform reports) puts the value of a US user's data at **at least ~700 USD a year**, with Meta's revenue per
US/Canada user ~217 USD a year and Google's ~460; the Web3 Foundation («Hidden price of free», 2025) estimates **6,563 USD
a year** for the average American and **1,604 USD** for UK/Europe as *commercial value extracted*, not as a price anyone
pays a person; data brokers pay fractions of a cent per record. Expectation for a BYTE user: **cents to a few BYTE per
month** from raw sensor or usage data, unless the data is rare (a sensor in a place nobody else measures) or the buyer
is a contact who wants exactly this person's stream. The honest marketing line: «you earn from the first viewer», not
«you get rich from your data».
Sources: Proton «What is your data worth» (proton.me/blog/what-is-your-data-worth); Web3 Foundation «The hidden price
of free» white paper (web3.foundation/hidden-price-of-free); vpncentral.com data-brokering statistics 2026 (industry
revenue 268.7 bn USD 2022 → 365.7 bn 2029 projected).

**Comparison.**

| | Model | What BYTE does differently |
|---|---|---|
| Brave / BAT | the browser shows ads, 70 % of Brave's ad revenue goes to the user (brave.com/brave-rewards); the user is paid for attention, not for data, and Brave is the platform in the middle | no ads, no platform share, the viewer pays the owner directly per byte |
| Datacoup (2012-2019) | sold aggregated personal data to buyers, paid users a few USD a month, closed: too little demand, too little value per user | same lesson: raw personal data of an average person is worth little; BYTE makes it a side effect of streams and profiles, not a business of its own |
| Ocean Protocol | data assets tokenised on a blockchain, compute-to-data so buyers analyse without a copy | «access, not copies» is the right idea; BYTE does it without a token or chain (decision 14.12.): a subscription served from the owner's device |
| Streamr | real-time data streams on a token-paid network, pub/sub over broker nodes | BYTE Live is the same shape without brokers or token: owner's device serves, viewers pull, relays earn per byte |
| Nostr profiles (kind 0) | a signed profile event (name, picture, about) replicated to relays, public for everyone, no field-level visibility, no price | BYTE: field by field, four levels, precision steps, price, served only while the owner is on; relays keep nothing |

## Recommendation and safe defaults

- Build the profile sheet as **one page** with the four levels per field and the precision chips, the risk line, the
 preview of what leaves the device, and the panic off. Reuse `livestream.py` for every «for BYTE» field: a profile field
 is a sensor channel with one value.
- Factory settings: everything **private** except nickname and picture (contacts); location and camera off and
 contacts-only; usage data **off**; no selling under 16.
- Usage data only as **aggregated-with-noise by default**, raw events behind a second, clearly worse consent; always
 as a subscription with expiry, never as a download.
- Terms of use: no resale, no re-identification, no use against the owner; breach = fraud proof.
- Before building the usage-data part: one lawyer question (data marketplace / intermediation duties in CH and EU).

**Decision for the maintainer (A/B):** **A** = profile fields first (name, picture, address, birthday with visibility and
precision; live channels already done), usage-data selling later after the lawyer answer. **B** = usage-data selling in
the same step. Recommendation **A**: fields and live channels are safe and clear today; selling usage data carries the
legal open point and the smallest earnings.
