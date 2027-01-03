"""Generates docs/capacity/capacity-scaling.{svg,png}: capacity vs number of devices (log-log), state 2026-12-15.
Inputs are the figures in docs/capacity/CAPACITY.md: with confirmers every node does the work of every payment, so today's
ceilings are flat (save bound about 3 TPS on a PC, confirmer/bandwidth bound about 100 to 1,300 TPS after fixing the save);
the channel design (proposal D) keeps the pair model: N/2 pairs x 30 acknowledged receipts per second over Wi-Fi."""
import os

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np

out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "docs", "capacity")
n = np.logspace(2, 6.3, 100)
channels = n / 2 * 30         # proposal D: disjoint pairs, 30 acknowledged receipts per second each
demand = n * 10 / 86400 * 10  # 10 payments per device per day, peak factor 10

fig, ax = plt.subplots(figsize=(8, 4.6), dpi=150)
ax.plot(n, channels, color="#1b6ec2", lw=2.2, ls="--", label="With payment channels (proposal D, not built): ceiling N/2 x 30")
ax.fill_between(n, 100, 1300, color="#e67e22", alpha=0.18, lw=0)
ax.plot(n, np.full_like(n, 100), color="#e67e22", lw=1.6)
ax.plot(n, np.full_like(n, 1300), color="#e67e22", lw=1.6,
        label="Today after fixing the save step (A): 100 to 1,300 TPS, whole network")
ax.plot(n, np.full_like(n, 2.8), color="#c0392b", lw=2.4, label="Today (0.46), sustained: about 1 to 3 TPS, whole network (calculated)")
ax.plot(n, demand, color="#888888", lw=1.4, ls=":", label="Assumed demand: 10 payments/device/day, peak x10")
ax.axhline(7, color="#555555", lw=1.0, ls=(0, (1, 3)))
ax.text(1.3e2, 8.5, "Bitcoin, about 7 TPS", color="#555555", fontsize=7.5)
ax.axhline(1700, color="#8e44ad", lw=1.0, ls=(0, (1, 3)))
ax.text(1.3e2, 2100, "Visa, average about 1,700 TPS", color="#8e44ad", fontsize=7.5)
for x in (1e3, 1e5, 1e6):
    ax.axvline(x, color="#dddddd", lw=0.8, zorder=0)
ax.set_xscale("log")
ax.set_yscale("log")
ax.set_xlim(1e2, 2e6)
ax.set_xlabel("Devices in the network")
ax.set_ylabel("Transactions per second")
ax.set_title("With confirmers the whole network shares one ceiling; channels would let it grow again", fontsize=10)
ax.legend(fontsize=7, loc="upper left", frameon=False)
ax.set_ylim(0.05, 1e8)
for s in ("top", "right"):
    ax.spines[s].set_visible(False)
fig.text(0.01, 0.005, "Measured 15.12.2026 in the lab: 5 to 10 secure payments/s in short runs. Ceilings are calculated; see docs/capacity/CAPACITY.md.", fontsize=6.5, color="#555555")
fig.tight_layout(rect=(0, 0.02, 1, 1))
fig.savefig(os.path.join(out, "capacity-scaling.svg"))
fig.savefig(os.path.join(out, "capacity-scaling.png"))
