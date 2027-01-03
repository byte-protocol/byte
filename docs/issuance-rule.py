"""Draws docs/images/issuance-rule.png: the BYTE issuance rule (fine halving, then a fixed tail).

Run from anywhere:   python docs/issuance-rule.py            (needs matplotlib: python -m pip install matplotlib)

The rule (docs/NETWORK-RULES.md section 2), all amounts in whole BYTE:
  - a round lasts 1000 s, an era is 20,000 rounds;
  - era 0 pays 32 EB a round, era 1 16 EB, era 2 8 EB (each era half of the one before);
  - the halving stops when the total issued is EXACTLY 1 YB = 10^24 BYTE (the round that would cross it is cut);
  - from then on, for ever, 1 EB = 10^18 BYTE a round.
All numbers are computed with integers; the script stops with an error if a control value differs from the rule.
"""
import os

ROUND_S = 1000
ERA_ROUNDS = 20_000
EB = 10 ** 18
YB = 10 ** 24
FIRST = 32 * EB
TAIL = 1 * EB
YEAR_S = 31_557_600                     # Julian year, 365.25 days
CONTROL = {1: "0.825", 2: "1.018", 5: "1.113", 10: "1.271", 20: "1.586", 30: "1.902"}   # YB, 3 decimals


def reward(r):
    """BYTE minted in round r (integer arithmetic)."""
    if r < 0:
        return 0
    cum = 0
    k = 0
    while True:
        v = FIRST >> k
        if cum + ERA_ROUNDS * v >= YB:           # the 1 YB line falls inside (or at the end of) this era
            full, rest = divmod(YB - cum, v)     # `full` whole rounds of v, then one cut round of `rest`
            first = k * ERA_ROUNDS
            if r < first:
                return FIRST >> (r // ERA_ROUNDS)
            if r < first + full:
                return v
            if r == first + full and rest:
                return rest
            return TAIL
        cum += ERA_ROUNDS * v
        k += 1


def emitted(r):
    """BYTE minted in rounds 0 .. r-1."""
    if r <= 0:
        return 0
    cum = 0
    k = 0
    while True:
        v = FIRST >> k
        if cum + ERA_ROUNDS * v >= YB:
            full, rest = divmod(YB - cum, v)
            first = k * ERA_ROUNDS
            end = first + full + (1 if rest else 0)          # first round of the tail
            if r <= first + full:
                return cum + (r - first) * v
            if r <= end:
                return YB
            return YB + (r - end) * TAIL
        if r <= (k + 1) * ERA_ROUNDS:
            return cum + (r - k * ERA_ROUNDS) * v
        cum += ERA_ROUNDS * v
        k += 1


def yb3(units):
    """units / 10^24 as a string with 3 decimals, rounded half up, integers only."""
    n = (units * 1000 * 2 + YB) // (2 * YB)
    return f"{n // 1000}.{n % 1000:03d}"


def rounds_at_year(y):
    return (y * YEAR_S) // ROUND_S


def main():
    # integer checks
    end_round = next(r for r in range(0, 60_000) if reward(r) == TAIL)       # first tail round
    assert emitted(end_round) == YB, "the 1 YB line is not met exactly"
    assert all(reward(r) == (FIRST >> (r // ERA_ROUNDS)) for r in range(0, end_round, 997))
    assert emitted(end_round + 1000) == YB + 1000 * TAIL
    for y, want in CONTROL.items():
        got = yb3(emitted(rounds_at_year(y)))
        assert got == want, f"control value of year {y}: {got} != {want}"
    months_to_1yb = end_round * ROUND_S / (YEAR_S / 12)
    print(f"1 YB is met at the end of round {end_round - 1} = {months_to_1yb:.1f} months; control values ok")

    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt

    INK, GREY, GRID, BLUE, RED = "#212529", "#565d68", "#d9dde2", "#1f5fbf", "#b3261e"
    plt.rcParams.update({"font.family": "DejaVu Sans", "text.color": INK, "axes.labelcolor": INK,
                         "xtick.color": GREY, "ytick.color": GREY})
    fig, (a1, a2) = plt.subplots(2, 1, figsize=(12, 10.5), dpi=150, facecolor="white",
                                 gridspec_kw={"height_ratios": [1.35, 1], "hspace": 0.38})

    # ---- panel 1: cumulative supply over 30 years
    step = 100
    last = rounds_at_year(30)
    rs = list(range(0, last + 1, step))
    xs = [r * ROUND_S / YEAR_S for r in rs]
    ys = [emitted(r) / YB for r in rs]
    a1.plot(xs, ys, color=BLUE, lw=2.2)
    a1.set_xlim(0, 31.5)
    a1.set_ylim(0, 2.25)
    a1.grid(color=GRID, lw=0.8)
    a1.set_axisbelow(True)
    for s in ("top", "right"):
        a1.spines[s].set_visible(False)
    a1.set_xlabel("Years since round 0 (3 January 2027)", fontsize=11)
    a1.set_ylabel("Total issued (YB = 10^24 BYTE)", fontsize=11)
    a1.set_title("Cumulative issuance: fine halving to exactly 1 YB, then 1 EB a round for ever",
                 fontsize=13, weight="bold", loc="left", pad=12)

    xm = months_to_1yb / 12
    a1.plot([xm], [1.0], "o", ms=9, color=RED, mec="white", mew=2, zorder=5)
    a1.annotate(f"1 YB reached exactly\nafter {months_to_1yb:.1f} months (round {end_round - 1} is the last cut round)",
                xy=(xm, 1.0), xytext=(6.2, 0.40), fontsize=10.5, color=INK, va="center",
                arrowprops=dict(arrowstyle="-", color=GREY, lw=1))
    a1.text(0.25, 1.55, "Phase 1: halving\n32 EB, 16 EB, 8 EB a round\n(eras of 20,000 rounds)", fontsize=10.5,
            color=GREY, va="center")
    a1.text(12.0, 0.72, "Phase 2: 1 EB a round for ever (about 31.6 ZB a year),\nno upper bound, no cliff",
            fontsize=10.5, color=GREY, va="center")
    for y in CONTROL:
        v = emitted(rounds_at_year(y)) / YB
        a1.plot([y], [v], "o", ms=6, color=BLUE, mec="white", mew=1.5, zorder=4)
        off, ha = {1: ((9, -14), "left"), 2: ((10, 26), "left"), 5: ((8, -16), "left")}.get(y, ((0, -17), "center"))
        a1.annotate(f"{y} y: {CONTROL[y]} YB", xy=(y, v), xytext=off, textcoords="offset points",
                    ha=ha, fontsize=9.5, color=INK)

    # ---- panel 2: reward per round as steps, log scale
    pts = [(0, FIRST)]
    for r in range(1, end_round + 40):
        if reward(r) != reward(r - 1):
            pts.append((r, reward(r)))
    xr, yr = [], []
    for i, (r, v) in enumerate(pts):
        nxt = pts[i + 1][0] if i + 1 < len(pts) else end_round + 40
        xr += [r * ROUND_S / YEAR_S, nxt * ROUND_S / YEAR_S]
        yr += [v / EB, v / EB]
    tail_x0 = end_round * ROUND_S / YEAR_S
    a2.step([0] + xr, [FIRST / EB] + yr, where="post", color=BLUE, lw=2.2)
    a2.plot([tail_x0, 3.2], [1, 1], color=BLUE, lw=2.2)
    a2.set_xlim(0, 3.2)
    a2.set_yscale("log")
    a2.set_ylim(0.6, 60)
    a2.set_yticks([1, 2, 4, 8, 16, 32])
    a2.set_yticklabels(["1", "2", "4", "8", "16", "32"])
    a2.minorticks_off()
    a2.grid(color=GRID, lw=0.8)
    a2.set_axisbelow(True)
    for s in ("top", "right"):
        a2.spines[s].set_visible(False)
    a2.set_xlabel("Years since round 0 (3 January 2027); axis zoomed to 3 years", fontsize=11)
    a2.set_ylabel("Reward per round (EB, log scale)", fontsize=11)
    a2.set_title("Reward of one 1000-second round (first 3 years; the tail continues unchanged for ever)", fontsize=13, weight="bold", loc="left", pad=12)
    era_s = ERA_ROUNDS * ROUND_S / YEAR_S
    a2.text(0.05, 40, "era 0: 32 EB a round", ha="left", fontsize=10.5)
    a2.text(era_s + 0.05, 20, "era 1: 16 EB", ha="left", fontsize=10.5)
    a2.text(2 * era_s + 0.05, 10.2, "era 2: 8 EB, cut at exactly 1 YB", ha="left", fontsize=10.5)
    a2.text(tail_x0 + 0.15, 1.35, "tail: 1 EB a round for ever", ha="left", fontsize=10.5)

    fig.text(0.01, 0.005, "Year = 365.25 days. Every value is computed with integers (docs/issuance-rule.py). "
             "EB = 10^18 BYTE, ZB = 10^21, YB = 10^24.", fontsize=8.5, color=GREY)
    out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "images", "issuance-rule.png")
    os.makedirs(os.path.dirname(out), exist_ok=True)
    fig.savefig(out, metadata={"Software": None}, facecolor="white", bbox_inches="tight")
    print("wrote", out)


if __name__ == "__main__":
    main()
