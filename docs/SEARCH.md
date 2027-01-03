# BYTE Search: concept (stage plan, 2026-12-10)

Working name until decided: **BYTE Search**. The name lives in one constant (`BRAND` in `search.py`, `BS.name` in the app).
Status of this document: concept plus a working stage-1 prototype (see "What exists"). Nothing is published, nothing is bought, no coin is paid.

## 1. Goal and rules

1. **Empty field:** the most important pages of the network, ranked by link authority (PageRank principle).
2. **With input:** relevant hits (title, address, first sentences, small icon) plus **Similar** pages; relevance (BM25, later semantic) combined with link authority.
3. Rules that cannot be bent: no tracking, no user profile, no query log; decentralised first; small cost; works offline/over the mesh where possible; clean licences.

## 2. Building blocks checked

| Block | What it gives | Verdict |
|---|---|---|
| **Common Crawl web graph** (host and domain level; ranks by *harmonic centrality* and PageRank, `cc-main-…-domain-ranks.txt.gz`, columns `#harmonicc_pos #harmonicc_val #pr_pos #pr_val #host_rev #n_hosts`) | Free link authority for the whole web without crawling it ourselves. Harmonic centrality is harder to inflate with link farms than PageRank (Common Crawl's own statement). Files are large (host ranks 5.7 GiB; the domain file is far smaller) | **Stage 1 data source.** Read once, keep only the top few 100 000 sites, sign, distribute. *Licence: the Common Crawl terms of use apply; not confirmed in my search, to be read on the release page before any redistribution.* |
| Common Crawl index / WET text | Full text of crawled pages | Too big for devices. Use only to build a *small* topic-focused index off-device (e.g. one language, 1 % of sites). Same licence question as above |
| **YaCy** (P2P search, DHT of word hashes, Java; GPL as far as I remember, to verify) | Proof that a DHT index over volunteers works | Concept source, not a dependency: Java, heavy, GPL, ranking quality low. The term-hash idea is taken over for stage 2 |
| **Marginalia** (open source, AGPL as far as I remember, to verify; small-web index) | Good "non-commercial web" ranking ideas, public API | Idea source; its data/API is a third party, therefore only optional |
| **Wikipedia dumps** (CC BY-SA, small texts) | Clean, legally safe seed content and a good test corpus, offline-capable (Kiwix) | **Stage 1 seed content**, with attribution |
| **Brave Search API** | Real web results | **Option only.** About $5 per 1 000 queries (sources disagree, free tier apparently gone, prepaid); terms limit storing/re-serving results. Every query would leave BYTE and be tied to an API key = against the promise. Not used |
| **Mojeek Search API** (own index, no tracking) | Independent results | **Option only.** Pay-as-you-go, price not public in what I found. Same privacy problem as above (query leaves BYTE) |
| Local embeddings (small multilingual models) | Semantic similarity | Optional hook exists (`embed=` in `Search`); BM25 + TF-IDF cosine are enough for stage 1 |

Decision: **the engine is our own and small**, the web-wide authority comes from a *signed ranking bundle*, the content comes from what BYTE nodes read themselves.

## 3. Ranking

- Relevance: BM25 (k1 1.2, b 0.75), title words count 3x, keyword stuffing demoted.
- Authority 0..1 per *site*: median of the trusted signers' bundles (a single lying signer does not move it) blended 70/30 with the node's own PageRank over the links it has read (every site pair counts once, self-links never).
- Final score = relevance (normalised) x (1 + 1.5 x authority); at most 2 hits per domain; empty field = top sites by authority (one page per site, the one most other sites link to). With no data at all the answer says `source: "starter"` and the app shows its starter suggestions, labelled as not ranked.
- **Similar:** TF-IDF cosine of the best hits' centroid against all other pages (not already in the hits).

## 4. Distribution (stage 2) and signed ranking data

- **Index sharding:** the domain space is split by rendezvous hashing (`responsible`): per domain the 2 nodes with the highest `hash(domain|node)` read and hold it; node changes move only few domains. Stage 2 adds a DHT over *term hashes* (YaCy idea): a query word is sent as hash to the responsible nodes, who return short lists; no node learns the whole query phrase. Stage 1 asks the neighbours (TTL 2) with the plain query; the answer carries no scores.
- **Merging:** reciprocal rank fusion of all lists; authority is always recomputed *locally*; one list = one vote per URL; each peer is capped; malformed entries dropped (`merge`, tested with a lying peer).
- **Ranking bundles** (`sign_ranks`/`check_ranks`): `{source, issued, entries{site: 0..1}}` signed with Ed25519; a node accepts only signers it trusts (default: the BYTE builders' key, extendable); newest per signer wins; several signers are combined by the median. Distribution through the normal offer gossip, a few 100 kB, offline over any link.
- **Privacy of queries:** nothing about a query is stored on any node (checked in a test); the neighbours see the words but not who asked (links only know the previous hop); the switch `search_peers` turns fan-out off. Stage 2 (term hashes, 2-hop onion for the query) shrinks what neighbours see; this is the main privacy gap of stage 1 and is stated openly.

## 5. Which pages are read (selection rules, also the anti-farm shield)

Implemented in `search_select.py`, all rules plain and testable:

1. **Block** spam score >= 0.7 (keyword stuffing, no language, many links for little text) or blocked site.
2. **Admission:** (a) at least 2 different *sites* among already indexed pages link to it; (b) its domain is named by the anonymous popularity counter (`popular.py`, >= 5 calls); (c) it was **submitted** (5 per submitter and day) *and* passes the sample: a new site's first submission always (probation), later ones 1 in 5.
3. **Content** (after the read): enough words, looks like language, no near-duplicate.
4. **Budget** per *site* and day = 3 + 12 x authority; probation 2. Subdomains do not multiply it.
5. **Order:** log(1+linking sites) + 0.5 log(1+visits) + authority.
6. **Refresh** by change rate: daily / weekly / monthly; unchanged re-reads are not paid again.

**Politeness:** robots.txt (403 = keep out), `Crawl-Delay` and own delay (default 5 s per host), noindex/nofollow, 1 MB per page, gate **on power and Wi-Fi/cable only** (detected on the device; the app shell can report mobile data), runs only when the user presses "Search the network now"; no background service is installed. **Copyright:** the index keeps only the word counts, a 200-character snippet and the title; no full copies are stored or served.

## 6. Site card (a look before the full download)

A page in the BYTE network publishes a signed card of a few hundred bytes: title, short description, language, topics, size, pages, content hash, 8-hash fingerprint, link-list hash, last change, optional **32x32 PNG/WebP icon <= 1 kB** (checked by the node: only a picture, exact size, standard PNG chunks, nothing after the end; without icon the app draws a letter tile in the brand colour). BYTE Search reads the card first (almost free), then decides with the selection rules whether the paid full read is worth it; **same hash = nothing is downloaded or paid again.** Without a card: a small range read (`fallback_probe`, first 4 kB). **Fraud:** the card must fit the delivered content (`card_matches`); a card that lies halves the site's authority per strike, the third blocks it; random spot checks compare the hash by another route.

**Wired in stage 1 (tested over three real nodes):** every node that hosts a page service answers a `seitenkarte` request with the signed card of that service (address `SERVICE.NODE.byte`, optional `icon.png` from the service folder, checked). `POST /api/search/network` makes the BYTE Search node go through all page services in the offers: card first (about 1.5 kB), then `consider_card` decides; only then the full read (`roh` form, parsed by BYTE Search's own parser, nothing rendered); the card must be signed by the node that serves it and must fit the content; same hash = no download at all; a changed page is read again. The app button «Search the network now» calls exactly this; hits on `.byte` pages open from the hosting node over the mesh. Limits: one page (the start page) per service; the scan history is kept in memory (after a restart every page is read once more); the payment ledger is not yet fed by these reads.

## 7. Paying page operators (concept + simulation only)

the maintainer's idea: BYTE Search pays the node/operator that serves a page when it reads it **once** (per content version); this distributes coins and rewards putting pages into BYTE. (The first idea, paying crawlers, is dropped: crawling the *outside* web has no payee on the BYTE side and invites fake work.)

- **Funding:** a fixed daily pool (emission by fixed plan or a fund). Payout never exceeds the pool; cheating dilutes honest hosts but creates no coins. Payer is the own **BYTE Search wallet** (being created by another agent); the simulation uses the sender `SIMULATION:byte-search-wallet`. **No real transfer exists in the code.**
- **Rules** (`search_pay.py`, each answers an attack): only pages BYTE Search itself selected; once per (domain, content); near-duplicates pay nothing (first publisher only); thin pages and non-language pay nothing; weight = 0.2 + 0.8 x authority; unit price cap 1.0; per-domain daily cap 50; **signed receipts** from both sides (host signs what it delivered, searcher signs receipt); payout held 14 days; **spot checks** (15 % by signature hash) fetch the URL by another route: cloaking = day's credit lost, penalty 10 unit prices, 3 strikes = excluded (tested: faking receipts has negative expectation).
- **Sybil/farm:** many domains do not multiply income (fixed pool, per-site budget, authority weight, admission needs links/visits, probation); duplicate/template/gibberish/thin content pays 0. Residual risk, stated openly: *unique, language-like junk on many domains with real inbound links bought elsewhere* still earns small amounts; counter-measures for stage 3: stake per host key, payout proportional to *independent* visits, human reports, longer hold for new sites.
- Any real payout needs **the maintainer's explicit yes**.

## 8. Stage plan

| Stage | Content | State |
|---|---|---|
| **1 (now)** | Node: index + BM25, signed ranking bundles + Common Crawl file reader, local PageRank, similar pages, polite crawler on demand, neighbour fan-out (TTL 2), selection rules, site card + icon, payment simulation. App: start page (top pages / starter), hits + Similar, "Search the network now" | **working, tested** (section 9) |
| 1.5 | Build the first real bundle: read the Common Crawl domain ranks off-device, keep top 300 000 sites, sign with the builders' key; Wikipedia seed index; wire `Frontier` into the crawler loop; shell reports power/Wi-Fi | next, needs the file download (several GB; not done) |
| 2 | Term-hash DHT with replicas, shard hand-over, onion-routed queries, bundles over gossip, embeddings hook with a small local model | design above |
| 3 | Search nodes as a node type with paid reads (after the maintainer's yes), stake, reputation, independent-visit counting | simulation only |

## 9. What exists (byte-mesh branch `suche-stufe1`, byte-app `main`)

- `netz/search.py` (index, authority, search, similar, merge, sharding, crawler, device gate), `netz/search_select.py` (selection, site card, icon check), `netz/search_pay.py` (payment simulation). In the English tree the package is `mesh`; the files import both names.
- Node API (token as for all calls): `GET/POST /api/search {q, n, wait}` -> `{hits, similar, source: rank|starter|index|index+peers, indexed}`; `POST /api/search/crawl {seeds, pages, delay, shard}` (outside web); `POST /api/search/network {pages}` (BYTE network, card first); `POST /api/search/ranks <bundle>`. Mesh messages `such_frage`/`such_antwort`.
- App: `ui/bytesearch.js` wraps the start page of `search.js`/`suggest.js` without changing them.
- Tests: `python -m unittest tests.test_search` (36 tests: ranking, authority, forged bundles, lying peers, robots/delay/gate, selection, card/icon, payment attacks, three-node network incl. HTTP API) and `python tools/search_test.py OUT` in byte-app (browser test against the real engine).

## 10. Follow-up 2026-12-10 (domain list, all pages, real payment per read)

- `search_netz` now follows the links inside every page service (same host, `per_service`, default 10, max 50) after the start page. Only the start page has a card; sub pages are read in full only when the start page changed or they are new.
- `Search.directory` / `POST /api/search/domains`: list of all known domains with title, five typical words, snippet, page count, authority, last read.
- Payment: config `search_pay {aktiv, preis, max_je_lauf}` (default **off**). If on, the first read of a page version pays the operator `preis` coins through the real BYTE ledger (`zahlen`, signed receipt); same version is never paid twice (memory only, lost on restart). Test network coins only; a real payout needs the maintainer's yes.
- Not yet: app list view of the domains (API only), persistence of the pay ledger, web domains in the directory beyond what the crawler indexed.

## 11. Price to view (Publish with a price, 2026-12-10)

Idea from the maintainer: put a price on a file, a folder or a whole web site, so people pay to look at it. Kept simple on purpose.

- **Publish:** optional «Price to view» (choice: Free / 0.10 / 0.50 / 1 BYTE / own amount; 1 BYTE = 1000 units). The pieces are encrypted with one random key per content (ChaCha20-Poly1305). **Card, title, description and the 32x32 icon stay public**, the card carries a signed `price:` tag, so BYTE Search shows a small **price tag** next to the hit and nobody can lower it (it is signed twice: card and manifest). A folder or web site is **one package with one price**.
- **Republish:** a republisher keeps the same encrypted pieces (same hash = same content, counts for the original), can hand them on and earns by relaying, but **cannot read them** (no key). Links and forwards of a priced content never contain the key.
- **Unlock for X BYTE:** (1) the app asks the publisher «are you there?» (signed answer, nothing paid yet); (2) it pays the price in a normal signed BYTE receipt to the **publisher's profile purse**, reference `unlock:<id>`; (3) it sends the receipt plus its own X25519 key, signed by the paying profile (a copied receipt cannot be used with another key); (4) the publisher checks recipient, reference, amount, signature and coverage, records the profile as a buyer and answers with the content key **sealed for the buyer's key** and signed by the publisher. Paid = unlocked for this profile for good; asking again never charges again, and a payment whose answer got lost is reused by the retry.
- **Who holds the key (decision):** the publisher's own device(s), no third-party key service. Reason: a key service would hold every key of every paid content (it could read everything and sell it, a new thing to trust and to attack), while the publisher's devices already hold the content and the purse. Several devices of one profile can all answer (own devices share the purse). If every device of the publisher is offline, «Unlock» says so **before** any payment and waits; the encrypted pieces stay available from republishers meanwhile. Not solved on purpose: a publisher who takes the money and never answers (the receipt is the proof; reputation/reports later).
- **Honest limits:** after the purchase the buyer holds the plain content and **can copy it** (like with any download, video, e-book); the price is a door fee, not copy protection. A publisher who is offline cannot sell. Test network coins only, no real value.
- Details, API and tests: byte-mesh `docs/SHARES.md` (section «Price to view»), `tests/test_price.py`.
