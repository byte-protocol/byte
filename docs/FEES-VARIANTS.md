# Fees apart from the issuance: three variants (prepared only, task e5bb, 26.12.2026)

> **DECIDED 26.12.2026 18:23 (the owner): variant A.** Worked out as the rule `fees:work` on the branches `gebuehren-a-e5bb`
> (byte-mesh `docs/REWARD.md` §36, `tests/test_fees_work.py`), 80 % relays by receipted work / 20 % stakers, no free place lot for
> fees, a round without work gives the relay fees to the stakers; aligned with `pay:traffic` (task b4d1) and the flat 1 YB rule
> (task 2b49). Built, NOT applied: no network carries the tag, a reset needs the owner's separate yes. Variants B and C below are kept
> as the record of the choice.

The owner 26.12.2026 17:50: the round reward consists of two things that are shown apart since 0.132 (node: `reward.fee_part`,
byte-mesh `docs/REWARD.md` §33): the **issuance** (new BYTE, `supply:…`) and the **fees** (name fees and network fees paid
into the rule account, paid out again by the first round after the epoch of their certificate). He asks whether the two can
also be HANDLED apart. Nothing here is in any network; it is only the preparation of his decision.

**Today (all one pot):** `pots(r, fees)` splits `reward(r) + fees` 20:80. The 20 % go to the stakers by stake, the 80 % to the
relays by weight = free place lot (1 B per chip place) + what the relay got from the wage tickets drawn to it. Fees therefore
fall to a chip place the same way new BYTE does, whether it relayed anything or not. With `payout:whole` a side without
weight gives its pot to the other.

**Fixed frame for every variant (the owner's rules, `byte-keine-obergrenzen`, `byte-entscheide`):** no cap, no phase, no special
account, the same rule for everybody from round 0, decentral, derived from the receipts alone. A change of the split is a
money rule of the network: it goes into the genesis name as a tag (like `lot:place`, `payout:whole`, `supply:…`), so a running
network never changes, and only a new block with the tag uses it (a network reset, like every consensus change).

## Variant A: the fees follow the work, not the free place (recommended)

The fee part of the pot goes 20 % to the stakers by stake (as today) and 80 % to the relays **by wage traffic only**: the weight
of a relay is what it got from drawn wage tickets, WITHOUT the free place lot. The issuance keeps the place lot (it is the way a
fresh device with 0 balance earns from its first round, the owner 21.12.2026 22:41); fees are paid by people for a service, so
they should reach those who did the work. A round without any wage ticket gives the relay part of its fees to the stakers
(`payout:whole` logic), so nothing is stranded and nothing is burned.
- **Consequence:** a chip place that only sits on the closing list earns issuance but no fees; a relay that carries drawn
  traffic earns both. Wage tickets cost the sender money that goes to strangers in a circle, so farming the weight does not pay
  (same protection as today's relay weight). While fees are tiny (today: only name fees) nobody notices; once the issuance has
  halved away (about 10 years) the fees are the income, and then they reward work.
- **Effort:** small to medium. `lottery.derive` builds a second weight dict (wage weights only), `reward.rule_receipts` gets a
  second pot for the fees (two `side()` calls, `chip["fees"]` and a new `chip["fee_rule"]` so every node checks the same
  arithmetic), `fairnet` a tag `fees:work`, tests next to `test_reward_places.py`, REWARD.md section. The display of 0.132
  stays correct if `fee_part` reads the pot split from the chip (one more case).
- **Consensus change:** yes, new tag, only in a new block.

## Variant B: another key for the fees than 20:80

The fees get their own stake share, `fees:stake=N` per mille in the genesis name (for example 500 = half to the stakers, half
to the relays), the place lot and the 20:80 of the issuance stay. Reason: the stakers confirm payments and certify rounds, which
is exactly what makes the name fees valid, while the relay side already gets 80 % of the large issuance.
- **Consequence:** with N = 200 nothing changes (today's rule); with N = 500 the fees reach the stakers more, a relay less.
  It is a number, so the question of the right N has no proof, only a taste; N is the same for everybody and has no cap.
- **Effort:** small. `pots(r, fees)` splits the two parts with two keys (issuance 20:80, fees N), the chip names N, a tag, tests.
- **Consensus change:** yes, new tag, only in a new block.

## Variant C: burn the fees

The fees stay on the key-less rule account for ever and leave the circulation (the rule of 0.67, task 85c1, 16.12.2026 11:44).
- **Consequence:** deflation; the supply grows by the issuance minus the fees; nobody earns from name fees, so the name price
  is a pure sink. It is the simplest rule (the reward then depends on the table alone, no node must agree on «the fees of the
  epoch»). **But** The owner replaced exactly this on 16.12.2026 15:07 («fees join the next round's reward», like Bitcoin's block
  reward + fees), and it would take away the later income of relays and stakers when the issuance has halved away.
- **Effort:** smallest (take the code of 0.67 back as a tag `fees:burn`), **consensus change:** yes, new tag, new block.
- **Not recommended.**

## Recommendation

Variant A. It keeps the owner's 16.12. decision (fees are paid out, not burned), needs no special account or cap, makes the free
place lot what it was meant for (a way in for a fresh device, issuance only) and lets fees reach the work, which matters later
when the fees are the main income. Variant B can be added to A afterwards because it is only a number. If the owner says yes, the
next step is the design of A in a branch (code, tests, doc) with no change to any running network, to be started only with a
new block and his explicit yes to the network reset.
