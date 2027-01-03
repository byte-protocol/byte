"""Draws docs/identity-and-genesis.png (2400x1350). Status of 21 December 2026 (one identity for everything, issuance like Bitcoin, fees join the next round's reward). Run: python identity-and-genesis.py"""
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import FancyBboxPatch, FancyArrowPatch

W, H = 2400, 1350
INK, GREY, LINE = "#212529", "#565d68", "#8a929c"
fig = plt.figure(figsize=(W / 100, H / 100), dpi=100, facecolor="#f8f8f6")
ax = fig.add_axes([0, 0, 1, 1]); ax.set_xlim(0, W); ax.set_ylim(H, 0); ax.axis("off")

def box(x, y, w, h, title, lines=(), fc="white", dashed=False, ts=22, ls=16):
    ax.add_patch(FancyBboxPatch((x, y), w, h, boxstyle="round,pad=0,rounding_size=26", fc=fc, ec=LINE,
                                lw=2, ls=(0, (5, 4)) if dashed else "-"))
    ax.text(x + w / 2, y + 42, title, ha="center", va="center", fontsize=ts * .75, weight="bold", color=INK)
    for i, t in enumerate(lines):
        ax.text(x + w / 2, y + 88 + i * 23, t, ha="center", va="center", fontsize=ls * .75, color=GREY)

def arrow(a, b, dashed=False, rad=0):
    ax.add_patch(FancyArrowPatch(a, b, arrowstyle="-|>", mutation_scale=18, color=GREY, lw=2,
                                 ls=(0, (5, 4)) if dashed else "-", connectionstyle=f"arc3,rad={rad}"))

def text(x, y, s, size, color=INK, weight="normal", ha="left", mono=False):
    ax.text(x, y, s, fontsize=size * .75, color=color, weight=weight, ha=ha, va="center",
            family="monospace" if mono else None)

text(75, 61, "BYTE: one identity for everything  +  issuance like Bitcoin", 36, weight="bold")
text(75, 121, "Status of 21 December 2026 (docs/IDENTITY-AND-NAMES.md, docs/GENESIS-DISTRIBUTION.md). Nothing online, test coins only. "
     "Solid = exists, dashed = planned.", 20, GREY)
ax.plot([1215, 1215], [172, 1275], color=LINE, lw=1.5, ls=(0, (3, 4)))

# ---- A
text(75, 200, "A  One identity", 30, weight="bold")
box(72, 252, 291, 118, "12 words", ["BIP39, on paper"], ts=22)
arrow((363, 311), (438, 311))
box(440, 214, 486, 194, "IDENTITY = account key", ["", "one key per profile", "also the ledger account",
    "(exists: names, devices, balance hang here)"], fc="#dce7f7", ts=24)
kids = [("Devices", ["PC, phone, laptop", "certificates, revoke", "anonymous names"], "#e4efe0", False),
        ("Names", ["random name: free", "own name / change: fee", "-> next round reward"], "#fce9d6", False),
        ("Contacts / chat", ["contacts only, per identity", "request costs; receiver", "sets price (1 MB-1 GB,", "default 10 MB)"], "white", False),
        ("ONE balance", ["Account + Purse merged", "offline = payment", "mode only"], "#f3e2f0", False),
        ("Staking", ["wallet only", "several stakes, each", "unlocks alone, 21 days"], "#dff0ec", False)]
xs = [57 + i * 228 for i in range(5)]
for (t, l, c, d), x in zip(kids, xs):
    box(x, 522, 210, 178, t, l, fc=c, dashed=d, ts=19, ls=15)
    arrow((683, 408), (x + 105, 520))
text(1170, 735, "chat per identity: own devices share one chat, a friend of one device is a friend of all", 14, GREY, ha="right")
box(57, 762, 1123, 440, "")
text(618, 811, "Address scheme (like the web)", 24, weight="bold", ha="center")
rows = [("name.byte", "main site", "exists"), ("name.byte/about.html", "file inside the site", "exists"),
        ("name.byte/<folder>", "another site under the name", "exists"),
        ("name.byte/app/<prog>", "program (sandbox)", "exists"),
        ("name.byte/live/<channel>", "live stream", "exists"),
        ("blog.name.byte", "still works = /blog", "exists"),
        ("lime-river-fox.id.byte", "automatic short address, no bought name, free", "exists")]
for i, (a, b, s) in enumerate(rows):
    y = 857 + i * 44
    text(98, y, a, 20, mono=True); text(562, y, b, 19, GREY)
    text(1146, y, s, 16, "#2a7a3b" if s == "exists" else "#a66a00", ha="right")
text(98, 1170, "Resolution: signed records, gossip + neighbour query, offline cache, first claim wins; longest path prefix wins.", 15, GREY)

# ---- B
text(1275, 202, "B  Issuance like Bitcoin", 30, weight="bold")
box(1512, 214, 700, 130, "GENESIS: 0 in circulation", ["no pre-allocation, no team / search / fund share", "no founder account, no key"], ts=24, ls=17)
box(1275, 400, 1070, 140, "ROUND REWARD: the only way new BYTE come to exist", [
    "every round (1000 s): 32 EB, 16, 8 EB until 1 YB (17 months), then 1 EB for ever",
    "exactly 1 YB after 17 months, then 1 EB a round, no cap; nothing minted without work"], fc="#f0e9d8", ts=22, ls=17)
arrow((1862, 344), (1862, 398))
box(1275, 610, 520, 210, "20 %  Stakers", ["by stake (pledge)", "chip not needed", "several stakes, each 21 days lock"], fc="#dff0ec", ts=22)
box(1825, 610, 520, 210, "80 %  Relays", ["by forwarded paid traffic", "wage only for a verified device chip", "(TPM / Android attestation)"], fc="#fce9d6", ts=22)
arrow((1560, 540), (1560, 608)); arrow((2085, 540), (2085, 608))
box(1275, 880, 520, 150, "Everybody may relay", ["earns relay fees from payers", "no chip: no round reward"], ts=20, ls=16)
box(1825, 880, 520, 150, "Fees go to the round reward", ["own name / change, network fees:", "next round, 20 % stakers / 80 % relays", "requests: paid to the receiver"], ts=20, ls=15)
box(1275, 1075, 1070, 130, "New user: no free starter credit (Sybil)", [
    "earn: relay with a verified chip, stake, host a site (crawler pays), share internet; or a friend sends first bytes",
    "units B / kB / MB / GB ... YB, 1 BYTE = 10^8 units; in app: B and kB..YB"], ts=22, ls=16)
text(75, 1312, "End state: 1 YB after 17 months, then 1 EB a round for ever, no cap (old networks: 21 YB), every BYTE earned by relaying or staking, no special account left; nothing is burned, fees flow back to relays and stakers.", 18)
fig.savefig("identity-and-genesis.png", dpi=100, facecolor=fig.get_facecolor(), metadata={"Software": None})
