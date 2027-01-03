"""Figures 01 to 08. Each function returns (width, height, content, dark)."""
from __future__ import annotations

import math

from lib import *  # noqa: F401,F403
import lib  # noqa: F401


def badge(n, cx, cy, r=22, fill="#fff", color=SURFACE):
    return (f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="{fill}"/>'
            + txt(str(n), cx, cy + r * 0.38, r * 1.05, color, "middle", TITLE))


def caption(x, y, w, head, text, size=19, color=INK, anchor="middle", headsize=23):
    s = txt(head, x, y, headsize, color, anchor, BOLD)
    p, y2 = para(text, x, y + headsize * 1.35, w, size, GRAY if color == INK else "#C9D2FF", anchor)
    return s + p, y2


# ---------------------------------------------------------------- 01 Join
def f01_join():
    W, H = 1200, 640
    s = ""
    s += pill_auto(600, 44, "Not online. On BYTE.", "#1B2A6B", MINT, 20, 38)
    s += title("Join with the phone you already have.", 600, 140, 46, "#fff", "middle")
    s += txt("No purchase. No mining device. No stake.", 600, 186, 25, "#C9D2FF", "middle")
    xs = [220, 600, 980]
    ic = ["phone", "toggle_on", "check"]
    for i, x in enumerate(xs):
        s += glass(x, 330, 82, ic[i], "gk")
        s += badge(i + 1, x - 66, 262)
    for a, b in [(0, 1), (1, 2)]:
        s += arc(xs[a] + 92, 330, xs[b] - 92, 330, -0.0, "#fff", 4, 0.5, pulse=True)
    caps = [
        ("Open the app", "Install it, once."),
        ("Switch it on", "Wait a moment."),
        ("You are on BYTE", "Relay at once. Receive BYTE."),
    ]
    for x, (k, tx) in zip(xs, caps):
        s += txt(k, x, 460, 29, "#fff", "middle", TITLE)
        s += txt(tx, x, 496, 21, "#C9D2FF", "middle")
    s += f'<rect x="60" y="535" width="1080" height="1.5" fill="#fff" fill-opacity=".18"/>'
    s += txt("Install the app. Be on BYTE. The new online – decentralized.", 600, 584, 26, MINT, "middle", BOLD)
    s += txt("Vision: the app is in development. Today BYTE is a private prototype.", 600, 616, 17, "#9FB0F2", "middle")
    return W, H, s, True


# ---------------------------------------------------------------- 02 What is BYTE
def f02_what():
    W, H = 1200, 900
    s = header("A new internet. On every device.",
             "One network that can wrap around the whole world, built by the devices themselves.")
    cx, cy = 600, 360
    ring = [("phone", -1), ("laptop", -1), ("router", -1), ("tv", -1), ("esp", -1), ("phone", -1), ("house", -1), ("sat", -1)]
    pts = []
    for i, (n, _) in enumerate(ring):
        a = -math.pi / 2 + i * 2 * math.pi / len(ring)
        pts.append((cx + 430 * math.cos(a), cy + 175 * math.sin(a), n))
    for i, (x, y, n) in enumerate(pts):
        x2, y2, _ = pts[(i + 1) % len(pts)]
        s += arc(x, y, x2, y2, 0.12 if i % 2 else -0.12, MAIN, 3.5, 0.55, pulse=(i % 2 == 0))
        s += arc(x, y, cx, cy, 0.10, ACCENT, 2.5, 0.6)
    for x, y, n in pts:
        s += glass(x, y, 44, n, "gi" if n not in ("router", "sat") else "gk")
    s += logo(cx, cy, 88)
    s += txt("BYTE", cx, cy + 118, 24, SURFACE, "middle", TITLE)
    items = [
        ("forward", "Share internet", "Relay for others, set your own price"),
        ("offline", "Pay with no network", "Even offline, even off BYTE"),
        ("lock", "Private by design", "No account, no names, nobody reads along"),
        ("star", "No mining. No staking.", "Fixed amount, no token sale"),
        ("wave", "Free where it is close", "Neighbours talk directly, at no cost"),
        ("globe", "Works anywhere", "Dead zones, disasters, shutdowns"),
    ]
    for i, (n, k, tx) in enumerate(items):
        x = 60 + (i % 3) * 365
        y = 600 + (i // 3) * 140
        s += card(x, y, 345, 120, "#fff", r=34)
        s += glass(x + 62, y + 60, 36, n, "gk")
        fs = 21
        while width_of(k, fs, BOLD) > 222 and fs > 15:
            fs -= 0.5
        s += txt(k, x + 114, y + 50, fs, INK, "start", BOLD)
        p, _ = para(tx, x + 114, y + 78, 215, 16.5, GRAY)
        s += p
    return W, H, s, False


# ---------------------------------------------------------------- 03 Spread
def f03_spread():
    W, H = 1200, 1200
    s = header("How BYTE spreads",
             "One device with any connection is enough. It passes the connection on, directly and free.")
    cx, cy = 600, 450
    rings = [(120, "Village"), (215, "Region"), (305, "World")]
    for r, name in reversed(rings):
        s += f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="{MINT}" fill-opacity="0.07" stroke="{MINT}" stroke-opacity=".8" stroke-width="3" stroke-dasharray="3 12" stroke-linecap="round"/>'
    for r, name in rings:
        s += pill_auto(cx + r * 0.707 + 8, cy - r * 0.707 - 14, name, "#fff", SURFACE, 17, 32, border="#DDE2F7")
    import random
    rnd = random.Random(7)
    nodes = []
    for r, n in [(120, 6), (215, 9), (305, 12)]:
        for i in range(n):
            a = 2 * math.pi * (i + rnd.random() * .4) / n + r
            if abs(((a + math.pi / 4) % (2 * math.pi)) - math.pi) < 0.0 and False:
                continue
            nodes.append((cx + (r - 8) * math.cos(a), cy + (r - 8) * math.sin(a) * 0.98, r))
    for (x, y, r) in nodes:
        near = min(nodes, key=lambda q: (q[0] - x) ** 2 + (q[1] - y) ** 2 if (q[0], q[1]) != (x, y) and q[2] <= r else 1e12)
        s += arc(x, y, near[0], near[1], 0.1, MAIN, 2, 0.35)
    for (x, y, r) in nodes:
        s += glass(x, y, 15, None, "gi", shadow=False)
    s += glass(cx, cy, 62, "signal", "gk")
    s += glass(100, 200, 30, "signal", "gk", shadow=False)
    p, _ = para("The start: one device with any connection (phone signal, satellite, Wi-Fi)", 146, 196, 230, 17, SURFACE, "start", BOLD)
    s += p
    # three phases
    s += title("It works from day one", 60, 840, 30)
    s += txt("Small or patchy network? The ordinary internet is the bridge. The denser BYTE gets, the more runs directly and free.",
             60, 874, 19, GRAY)
    nodes_rel = [(55, 160), (125, 135), (200, 170), (280, 140), (80, 225), (160, 240), (240, 225), (300, 205)]
    direct = [[(0, 1)], [(0, 1), (1, 2), (2, 3), (4, 5), (5, 6), (6, 7)],
              [(0, 1), (1, 2), (2, 3), (0, 4), (1, 4), (2, 5), (4, 5), (5, 6), (2, 6), (3, 6), (6, 7), (3, 7), (1, 5)]]
    bridge = [list(range(8)), [0, 3, 5, 7], [3]]
    names = [("Day 1", "over the internet"),
             ("Growing", "mixed"),
             ("Dense network", "almost all direct")]
    share = [0.08, 0.55, 0.92]
    for k in range(3):
        x0, y0 = 60 + k * 370, 915
        s += card(x0, y0, 340, 245, "#fff", r=30)
        s += txt(names[k][0], x0 + 24, y0 + 36, 22, INK, "start", BOLD)
        s += txt(names[k][1], x0 + 316, y0 + 36, 17, GRAY, "end")
        cxl, cyl = x0 + 170, y0 + 78
        for i in bridge[k]:
            nx, ny = x0 + nodes_rel[i][0] + 5, y0 + nodes_rel[i][1] - 60
            s += f'<path d="M{cxl} {cyl} L{nx} {ny}" stroke="{GRAY}" stroke-width="1.6" stroke-dasharray="5 6" stroke-opacity=".7"/>'
        for a, b in direct[k]:
            s += arc(x0 + nodes_rel[a][0] + 5, y0 + nodes_rel[a][1] - 60, x0 + nodes_rel[b][0] + 5, y0 + nodes_rel[b][1] - 60, 0, MINT, 3.5, 1)
        for (nx, ny) in nodes_rel:
            s += glass(x0 + nx + 5, y0 + ny - 60, 11, None, "gi", shadow=False)
        s += glass(cxl, cyl - 4, 17, "globe", "gi", shadow=False)
        by = y0 + 213
        s += f'<rect x="{x0 + 24}" y="{by}" width="292" height="12" rx="6" fill="{GLASS}"/>'
        s += f'<rect x="{x0 + 24}" y="{by}" width="{max(12, 292 * share[k]):.0f}" height="12" rx="6" fill="url(#gm)"/>'
    s += txt("Illustration. Mint = direct and free. Dashed = via the internet.",
             60, 1186, 16, GRAY)
    return W, 1200, s, False


# ---------------------------------------------------------------- 04 The note in the stairwell
def panel(x, y, w, h, nr, head, text):
    s = card(x, y, w, h, "#fff", r=30)
    s += badge(nr, x + 38, y + 38, 20, fill=SURFACE, color="#fff")
    s += txt(head, x + 70, y + 46, 22, INK, "start", BOLD)
    p, _ = para(text, x + 28, y + h - 76, w - 56, 17.5, GRAY)
    return s + p


def f04_note():
    W, H = 1200, 1010
    s = header("The note in the stairwell",
             "How one shared connection becomes a neighbourhood network.")
    pw, ph = 360, 400
    xs = [60, 420, 780]
    ys = [140, 570]
    P = [(xs[0], ys[0]), (xs[1], ys[0]), (xs[2], ys[0]), (xs[0], ys[1]), (xs[1], ys[1]), (xs[2], ys[1])]
    # 1 Note
    x, y = P[0]
    s += panel(x, y, pw, ph, 1, "A note goes up", "Someone hangs a note: «Get the app, join my Wi-Fi».")
    s += f'<rect x="{x+90}" y="{y+90}" width="180" height="170" rx="22" fill="{GLASS}" stroke="{ACCENT}" stroke-width="2"/>'
    s += txt("BYTE", x + 180, y + 140, 30, SURFACE, "middle", TITLE)
    s += txt("Get the app", x + 180, y + 180, 20, INK, "middle", BOLD)
    s += txt("Join my Wi-Fi", x + 180, y + 208, 18, GRAY, "middle")
    s += glass(x + 180, y + 242, 22, "wifi", "gk", shadow=False)
    # 2 Neighbours
    x, y = P[1]
    s += panel(x, y, pw, ph, 2, "10, 20, 30 neighbours", "They connect over BYTE. The owner earns with it, or shares for free.")
    cx_, cy_ = x + 180, y + 170
    s += glass(cx_, cy_, 36, "router", "gk")
    import random
    r = random.Random(3)
    for i in range(18):
        a = i * 2 * math.pi / 18 + .3
        rr = 82 + (i % 3) * 22
        nx, ny = cx_ + rr * math.cos(a), cy_ + rr * math.sin(a) * .85
        s += arc(cx_, cy_, nx, ny, 0.0, MINT, 1.8, 0.7)
        s += glass(nx, ny, 9, None, "gi", shadow=False)
    # 3 Next block
    x, y = P[2]
    s += panel(x, y, pw, ph, 3, "It spills over", "Wi-Fi reaches far. The next block joins, then the next.")
    s += glass(x + 95, y + 190, 46, "house", "gi") + glass(x + 265, y + 190, 46, "house", "gi")
    s += arc(x + 140, y + 175, x + 220, y + 175, -0.35, MINT, 5, 1)
    s += arc(x + 140, y + 205, x + 220, y + 205, 0.35, MINT, 3, .6)
    s += status("proto", x + 180, y + 262) if False else ""
    # 4 Bridge / ESP32
    x, y = P[3]
    s += panel(x, y, pw, ph, 4, "A bridge, small nodes", "Someone builds a bridge or spreads cheap ESP32 nodes between the blocks.")
    chain = [(70, 190), (135, 150), (180, 190), (225, 150), (290, 190)]
    for a, b in zip(chain, chain[1:]):
        s += arc(x + a[0], y + a[1], x + b[0], y + b[1], 0, MINT, 3, 1)
    for (px, py) in chain[1:4]:
        s += glass(x + px, y + py, 20, "esp", "gk", shadow=False)
    s += glass(x + 70, y + 190, 38, "house", "gi") + glass(x + 290, y + 190, 38, "house", "gi")
    s += status("coming", x + 180, y + 262)
    # 5 Quarter
    x, y = P[4]
    s += panel(x, y, pw, ph, 5, "The whole quarter", "Many blocks form one network. Most traffic stays local, direct and free.")
    hs = [(95, 140), (180, 120), (265, 145), (120, 215), (225, 220), (170, 175)]
    for a in range(len(hs)):
        for b in range(a + 1, len(hs)):
            if (hs[a][0] - hs[b][0]) ** 2 + (hs[a][1] - hs[b][1]) ** 2 < 100 ** 2:
                s += arc(x + hs[a][0], y + hs[a][1], x + hs[b][0], y + hs[b][1], 0.1, MINT, 2.5, .9)
    for (a, b) in hs:
        s += glass(x + a, y + b, 20, "house", "gi", shadow=False)
    # 6 Village and beyond
    x, y = P[5]
    s += panel(x, y, pw, ph, 6, "Village, then beyond", "Quarter to village to region: the same step, again and again.")
    for r_ in (40, 78, 116):
        s += f'<circle cx="{x+180}" cy="{y+190}" r="{r_}" fill="{MINT}" fill-opacity=".07" stroke="{MINT}" stroke-width="2.6" stroke-dasharray="3 10" stroke-linecap="round"/>'
    s += glass(x + 180, y + 190, 26, "wifi", "gk", shadow=False)
    return W, H, s, False


# ---------------------------------------------------------------- 05 Growth from incentive
def f05_growth():
    W, H = 1200, 910
    s = header("Why the network grows by itself",
             "Whoever closes a gap gets the traffic, and can earn on it.")
    labels = [("A gap or a slow route", "x"),
              ("Someone closes it with a link or bridge", "bridge"),
              ("Traffic flows through them", "forward"),
              ("Faster for everybody, more join", "users")]
    xs = [165, 455, 745, 1035]
    y = 320
    for i in range(3):
        s += arrow(xs[i] + 70, y, xs[i + 1] - 70, y, MINT if i % 2 else MAIN, 5, 0)
    # Return path: from 4 back to 1 (above the circles)
    s += f'<path d="M{xs[3]} {y - 62} C {xs[3]} {y - 175}, {xs[0]} {y - 175}, {xs[0]} {y - 64}" fill="none" stroke="{MINT}" stroke-width="5" stroke-linecap="round" stroke-dasharray="2 12"/>'
    s += f'<path d="M{xs[0] - 12} {y - 84} L{xs[0]} {y - 64} L{xs[0] + 12} {y - 84}" fill="none" stroke="{MINT}" stroke-width="5" stroke-linecap="round" stroke-linejoin="round"/>'
    s += pill_auto(600, y - 182, "repeat: the network improves itself", "#D9FBEF", "#0B6B4D", 19, 38)
    for i, (x, (lab, n)) in enumerate(zip(xs, labels)):
        s += glass(x, y, 56, n, "gk" if i else "gi")
        s += badge(i + 1, x - 46, y - 46, 18, fill=SURFACE, color="#fff")
        p, _ = para(lab, x, y - 80, 230, 18.5, INK, "middle", BOLD, 1.2) if False else ("", 0)
        p, _ = para(lab, x, y + 100, 230, 18.5, INK, "middle", BOLD, 1.2)
        s += p
    pts3 = [("star", "Join without investment", "The phone you have is enough."),
            ("forward", "Share internet, earn", "You set the price, free up to 1:1."),
            ("bolt", "Every new link speeds up all", "Good links win traffic.")]
    for i, (n, k, tx) in enumerate(pts3):
        x = 60 + i * 365
        s += card(x, 575, 345, 104, "#fff", r=30)
        s += glass(x + 54, 627, 32, n, "gk")
        fs = 18.5
        while width_of(k, fs, BOLD) > 225 and fs > 14:
            fs -= 0.5
        s += txt(k, x + 102, 619, fs, INK, "start", BOLD)
        p, _ = para(tx, x + 102, 645, 225, 16, GRAY)
        s += p
    s += card(60, 715, 1080, 160, GLASS, r=30, shadow=False)
    s += txt("What the code does today", 90, 755, 20, SURFACE, "start", BOLD)
    p, y2 = para("Each relay sets a price per byte (free is allowed), bills the device before it, and is paid with ordinary receipts. Route choice looks at price and speed.",
                 90, 787, 800, 17, INK)
    s += p
    s += status("proto", 1010, 748)
    s += txt("Extra reward for gap closers: vision", 90, 851, 15, GRAY)
    return W, H, s, False


# ---------------------------------------------------------------- 06 Send and receive
def f06_send():
    W, H = 1200, 770
    s = header("Send and receive", "Two kinds of phones, one simple rule.")
    lanes = [
        (150, "chip", "With a security chip", "Valid at once. Even with no connection at all.", "check", "gk"),
        (400, "phone", "Without a chip", "Valid as soon as the receiver is on BYTE, like a cheque.", "clock", "gi"),
    ]
    for y, n, k, tx, res, g in lanes:
        s += card(60, y, 1080, 220, "#fff", r=36)
        s += txt(k, 100, y + 48, 25, INK, "start", BOLD)
        s += glass(210, y + 140, 50, "phone", "gi")
        if n == "chip":
            s += glass(256, y + 100, 20, "chip", "gk", shadow=False)
        s += glass(560, y + 140, 50, "phone", "gi")
        s += arrow(272, y + 140, 498, y + 140, MINT, 6, -0.12)
        s += txt("send", 385, y + 100, 17, GRAY, "middle")
        s += glass(820, y + 140, 44, res, "gk" if res == "check" else "gi")
        p, _ = para(tx, 884, y + 126, 230, 20, INK, "start", BOLD, 1.25)
        s += p
    s += arrow(590, 440, 590, 440, MINT) if False else ""
    items = [("tag", "Network cost", "You see the price before you send."),
             ("gift", "Standard: free", "Neighbours relay at no cost."),
             ("send", "Every send can be a gift", "Any number of hops, no limit.")]
    for i, (n, k, tx) in enumerate(items):
        x = 60 + i * 365
        s += glass(x + 34, 695, 32, n, "gk")
        s += txt(k, x + 84, 688, 19, INK, "start", BOLD)
        p, _ = para(tx, x + 84, 714, 255, 16, GRAY)
        s += p
    return W, H, s, False


# ---------------------------------------------------------------- 07 Offline
def f07_offline():
    W, H = 1200, 1060
    s = header("Even offline. Even off BYTE.",
             "A phone with a security chip pays another phone directly: no internet, no BYTE link.")
    # Scene
    s += glass(230, 330, 70, "phone", "gi") + glass(230, 280, 24, "chip", "gk", shadow=False)
    s += glass(970, 330, 70, "phone", "gi")
    s += arrow(318, 330, 880, 330, MINT, 7, -0.0)
    s += txt("payment, signed by the chip", 600, 300, 21, SURFACE, "middle", BOLD)
    ways = [("bt", "Bluetooth"), ("wifi", "Wi-Fi Direct"), ("qr", "QR"), ("radio", "Radio")]
    for i, (n, k) in enumerate(ways):
        x = 440 + i * 108
        s += glass(x, 400, 28, n, "gk", shadow=False)
        s += txt(k, x, 452, 14.5, GRAY, "middle")
    s += glass(130, 470, 24, "offline", "gi", shadow=False) + txt("no internet", 130, 520, 15, GRAY, "middle")
    s += glass(300, 470, 24, "forward", "gi", shadow=False)
    s += f'<path d="M278 492 L322 448" stroke="{GRAY}" stroke-width="3" stroke-linecap="round"/>'
    s += txt("no BYTE link", 300, 520, 15, GRAY, "middle")
    # Steps
    steps = [("key", "One-use key", "The chip makes one key per coin. A key can sign only once."),
             ("send", "Pay", "The signed coin is handed over, face to face."),
             ("shield", "Check", "The receiver checks the coin's chain back to the start, offline."),
             ("wave", "Compare", "At every contact, devices swap lists of spent coins.")]
    for i, (n, k, tx) in enumerate(steps):
        x = 60 + i * 275
        s += card(x, 570, 255, 225, "#fff", r=30)
        s += glass(x + 52, 625, 30, n, "gk")
        s += badge(i + 1, x + 218, 612, 17, fill=GLASS)
        s += txt(k, x + 24, 693, 21, INK, "start", BOLD)
        p, _ = para(tx, x + 24, 722, 210, 16, GRAY)
        s += p
    # Without a chip + examples
    s += txt("Without a chip: the payment travels along and counts once the receiver is on BYTE.", 60, 840, 20, INK, "start", BOLD)
    ex = [("house", "Village market"), ("mountain", "Dead zone"), ("storm", "Blackout")]
    for i, (n, k) in enumerate(ex):
        x = 60 + i * 235
        s += glass(x + 28, 900, 26, n, "gi", shadow=False) + txt(k, x + 66, 906, 18, INK)
    # honest device check
    gx = 830
    s += txt("Honest device check", gx, 872, 19, SURFACE, "start", BOLD)
    rows = [("Phone D, measured", "#F4B63C", "no one-use key: cheque mode"),
            ("Phone A (Android 10)", "#E5574B", "too old, derived"),
            ("iPhone, Windows PC", "#E5574B", "cannot, per research")]
    for i, (a, c, b) in enumerate(rows):
        y = 903 + i * 40
        s += f'<circle cx="{gx + 9}" cy="{y - 6}" r="9" fill="{c}"/>'
        s += txt(a, gx + 28, y, 16, INK, "start", BOLD) + txt(b, gx + 28, y + 19, 14, GRAY)
    s += txt("Chip phones needed for instant offline pay: Android with hardware one-use keys. Most phones still pay in cheque mode.", 60, 1030, 15.5, GRAY)
    return W, H, s, False


# ---------------------------------------------------------------- 08 Relay
def f08_relay():
    W, H = 1200, 800
    s = header("Share internet. Earn by relaying.",
             "You set the price. Nobody on the way reads along.")
    xs = [140, 400, 660, 920]
    n = ["phone", "laptop", "router", "globe"]
    for a, b in zip(xs, xs[1:]):
        s += arc(a + 62, 270, b - 62, 270, -0.0, MAIN, 5, .8, pulse=True)
    for i, x in enumerate(xs):
        s += glass(x, 270, 56, n[i], "gi" if i == 0 else "gk")
    for x in (270, 530, 790):
        s += glass(x, 270, 17, "lock", "gk", shadow=False)
    s += txt("You", xs[0], 360, 19, INK, "middle", BOLD)
    s += txt("Relay", xs[1], 360, 19, INK, "middle", BOLD)
    s += txt("Relay", xs[2], 360, 19, INK, "middle", BOLD)
    s += txt("Internet exit", xs[3], 360, 19, INK, "middle", BOLD)
    s += pill_auto(xs[1], 385, "free", "#D9FBEF", "#0B6B4D", 17, 32)
    s += pill_auto(xs[2], 385, "price you see first", GLASS, SURFACE, 17, 32)
    # Price slider
    s += card(60, 470, 560, 280, "#fff", r=34)
    s += txt("Your price as a relay", 90, 514, 23, INK, "start", BOLD)
    s += f'<rect x="100" y="590" width="480" height="14" rx="7" fill="url(#gm)"/>'
    s += glass(340, 597, 20, None, "gi")
    s += txt("free", 100, 640, 20, SURFACE, "start", BOLD) + txt("1:1", 580, 640, 20, SURFACE, "end", BOLD)
    s += txt("anything cheaper in between", 340, 640, 16, GRAY, "middle")
    p, _ = para("1:1 means credit for traffic, nothing more. You choose per device.", 90, 688, 480, 17, GRAY)
    s += p
    # direct only
    s += card(650, 470, 490, 135, "#fff", r=34)
    s += glass(715, 538, 34, "toggle_on", "gk")
    s += txt("«Direct only» option", 770, 530, 21, INK, "start", BOLD)
    p, _ = para("Serve only devices next to you. No strangers' traffic.", 770, 558, 340, 16.5, GRAY)
    s += p
    # Onion
    s += card(650, 625, 490, 125, GLASS, r=34, shadow=False)
    for r_, o in ((46, .3), (32, .5), (18, .9)):
        s += f'<circle cx="715" cy="688" r="{r_}" fill="{MAIN}" fill-opacity="{o}"/>'
    s += txt("Onion layers", 770, 678, 21, SURFACE, "start", BOLD)
    p, _ = para("Each relay opens one layer and sees only the next step.", 770, 704, 350, 16.5, GRAY)
    s += p
    return W, H, s, False
