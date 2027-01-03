# The issuance graphic

`images/issuance-rule.png` shows the issuance rule of [`NETWORK-RULES.md`](NETWORK-RULES.md) section 2: the cumulative supply
in YB over 30 years (with the 1 YB point after 17.1 months and the control values of 1, 2, 5, 10, 20 and 30 years) and, below,
the reward of one 1000-second round as steps on a log scale (32, 16, 8 EB, then the 1 EB tail).

It is drawn by [`issuance-rule.py`](issuance-rule.py). All amounts are computed with integers; the script first checks that
the 1 YB line is met exactly at the end of round 44,999, that every era pays its halved reward, and that the six control
values come out as stated, and stops with an error if one differs. Only then does it draw.

To regenerate (from the repository root):

```
python -m pip install matplotlib
python docs/issuance-rule.py
```

The picture is written to `docs/images/issuance-rule.png`, without embedded software metadata. Change the rule constants at
the top of the script only if the rule itself changes (a new rule is a new network).
