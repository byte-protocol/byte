"""Figures 09 to 18."""
from __future__ import annotations

import math

from lib import *  # noqa: F401,F403
from figs_a import badge, panel


# ---------------------------------------------------------------- 09 Phone
def f09_phone():
    W, H = 1200, 930
    s = header("Over an ordinary phone call",
             "Data travels as sound in the voice channel. Or as SMS. No internet needed.")
    s += glass(170, 270, 58, "phone", "gi") + glass(1030, 270, 58, "phone", "gi")
    s += glass(600, 270, 50, "call", "gk")
    s += arc(235, 270, 545, 270, 0, MINT, 5, 1, pulse=True) + arc(655, 270, 965, 270, 0, MINT, 5, 1, pulse=True)
    for k, x in enumerate((330, 870)):
        s += glass(x, 270, 20, "wave", "gi", shadow=False)
    s += txt("normal call", 600, 352, 19, INK, "middle", BOLD)
    s += glass(430, 350, 0.1) if False else ""
    s += pill_auto(280, 345, "tones, error-corrected", GLASS, SURFACE, 15, 30) if False else ""
    s += status("building", 600, 372)
    s += card(60, 430, 1080, 390, "#fff", r=34)
    cols = [("Robust line", "≈ 50 bit/s", "modem, simulated"),
            ("Fast line", "≈ 72 bit/s", "modem, simulated"),
            ("Data call", "9.6 kbit/s", "standard, estimate")]
    cx0 = [470, 690, 930]
    for (k, v, sub), x in zip(cols, cx0):
        s += txt(k, x, 478, 19, INK, "middle", BOLD)
        s += txt(v, x, 508, 17, SURFACE, "middle", BOLD)
        s += txt(sub, x, 530, 14, GRAY, "middle")
    rows = [("send", "A payment", "1.3 kB",
             [("3.4 min", "#F4B63C"), ("2.4 min", "#F4B63C"), ("1 s", MINT)]),
            ("chat", "A message", "100 B",
             [("16 s", MINT), ("11 s", MINT), ("0.1 s", MINT)]),
            ("page", "A simple page", "38 kB",
             [("1.7 h", "#E5574B"), ("70 min", "#E5574B"), ("32 s", MINT)])]
    for i, (n, k, size, cells) in enumerate(rows):
        y = 590 + i * 62
        s += f'<rect x="80" y="{y - 30}" width="1040" height="1.2" fill="#DDE2F7"/>'
        s += glass(110, y + 8, 22, n, "gk", shadow=False)
        s += txt(k, 148, y + 8, 20, INK, "start", BOLD) + txt(size, 148, y + 31, 14.5, GRAY)
        for (v, c), x in zip(cells, cx0):
            s += f'<circle cx="{x - 62}" cy="{y + 6}" r="8" fill="{c}"/>'
            s += txt(v, x - 44, y + 14, 24, INK, "start", TITLE)
    s += txt("SMS: 140 bytes each. A payment is about 10 SMS: emergency only.", 100, 797, 16, GRAY)
    s += txt("Payments and messages work on any line. Pages need a data call.", 60, 874, 20, SURFACE, "start", BOLD)
    s += txt("Calculated from measured sizes and the modem's simulated rates. Not yet measured on a real call.", 60, 906, 15, GRAY)
    return W, H, s, False


# ---------------------------------------------------------------- 10 Village
def f10_village():
    W, H = 1200, 1030
    s = header("A village gets online",
             "Lena has a phone plan with calls and SMS, but no internet.")
    pw, ph = 360, 390
    xs = [60, 420, 780]
    ys = [140, 550]
    P = [(a, b) for b in ys for a in xs]
    x, y = P[0]
    s += panel(x, y, pw, ph, 1, "Phone plan, no internet", "Calls and SMS are flat. Data is missing.")
    s += glass(x + 180, y + 190, 56, "phone", "gi") + glass(x + 238, y + 142, 22, "globe", "gi", shadow=False)
    s += f'<path d="M{x+216} {y+164} L{x+260} {y+120}" stroke="{GRAY}" stroke-width="4" stroke-linecap="round"/>'
    x, y = P[1]
    s += panel(x, y, pw, ph, 2, "She connects to BYTE", "By normal phone call to a BYTE device in town that has internet.")
    s += glass(x + 60, y + 190, 34, "phone", "gi") + glass(x + 180, y + 190, 34, "laptop", "gk") + glass(x + 300, y + 190, 34, "globe", "gk")
    s += arc(x + 96, y + 190, x + 144, y + 190, 0, MINT, 4, 1, pulse=True) + arc(x + 216, y + 190, x + 264, y + 190, 0, MINT, 4, 1, pulse=True)
    s += glass(x + 120, y + 130, 17, "call", "gi", shadow=False)
    s += status("building", x + 180, y + 244)
    x, y = P[2]
    s += panel(x, y, pw, ph, 3, "Internet, through BYTE", "Messages and simple pages come through, slowly. Payments just work.")
    s += glass(x + 180, y + 170, 56, "phone", "gk") + glass(x + 120, y + 120, 22, "page", "gi", shadow=False) + glass(x + 245, y + 125, 22, "chat", "gi", shadow=False)
    x, y = P[3]
    s += panel(x, y, pw, ph, 4, "In the village: direct", "Payments and messages between neighbours: direct and free.")
    hs = [(90, 170), (180, 130), (270, 170), (135, 240), (225, 240)]
    for a in range(5):
        for b in range(a + 1, 5):
            if (hs[a][0] - hs[b][0]) ** 2 + (hs[a][1] - hs[b][1]) ** 2 < 110 ** 2:
                s += arc(x + hs[a][0], y + hs[a][1], x + hs[b][0], y + hs[b][1], 0.1, MINT, 3, 1)
    for (a, b) in hs:
        s += glass(x + a, y + b, 24, "house", "gi", shadow=False)
    x, y = P[4]
    s += panel(x, y, pw, ph, 5, "Local websites, free", "The baker, the club, the school: pages on the direct route cost nothing.")
    s += glass(x + 110, y + 190, 40, "house", "gi") + glass(x + 250, y + 190, 40, "phone", "gk")
    s += arc(x + 152, y + 190, x + 208, y + 190, 0, MINT, 4, 1, pulse=True)
    s += glass(x + 110, y + 130, 18, "page", "gk", shadow=False)
    s += status("proto", x + 180, y + 262)
    x, y = P[5]
    s += panel(x, y, pw, ph, 6, "Optional: a price per visit", "A site owner may set a price per visit. Free stays the default.")
    s += glass(x + 120, y + 190, 44, "page", "gk") + glass(x + 250, y + 190, 44, "tag", "gi")
    s += txt("+", x + 185, y + 200, 38, GRAY, "middle", TITLE)
    s += status("coming", x + 180, y + 262)
    return W, H, s, False


# ---------------------------------------------------------------- 11 Websites
def f11_websites():
    W, H = 1200, 620
    s = header("Everyone can publish a website",
             "Your own pages inside the BYTE network. Free on the direct route.")
    x, y = 60, 150
    s += card(x, y, 560, 380, "#fff", r=30)
    s += f'<rect x="{x}" y="{y}" width="560" height="56" rx="30" fill="{GLASS}"/><rect x="{x}" y="{y + 30}" width="560" height="26" fill="{GLASS}"/>'
    for i, c in enumerate((MINT, ACCENT, MAIN)):
        s += f'<circle cx="{x + 34 + i * 26}" cy="{y + 28}" r="8" fill="{c}"/>'
    s += f'<rect x="{x + 140}" y="{y + 14}" width="390" height="30" rx="15" fill="#fff"/>' + txt("your-site on BYTE", x + 160, y + 35, 16, GRAY)
    s += f'<rect x="{x + 40}" y="{y + 90}" width="260" height="30" rx="10" fill="{SURFACE}"/>'
    for i, w_ in enumerate((470, 440, 380)):
        s += f'<rect x="{x + 40}" y="{y + 145 + i * 34}" width="{w_}" height="14" rx="7" fill="{GLASS}"/>'
    s += f'<rect x="{x + 40}" y="{y + 260}" width="200" height="90" rx="20" fill="url(#gk)"/><rect x="{x + 260}" y="{y + 260}" width="200" height="90" rx="20" fill="{GLASS}"/>'
    steps = [("page", "Write it", "Make a page on your device."),
             ("send", "Publish it", "Your device offers it under a name."),
             ("users", "Visitors come", "Directly, free. Optional price per visit.")]
    for i, (n, k, tx) in enumerate(steps):
        yy = 160 + i * 124
        s += card(660, yy, 480, 108, "#fff", r=30)
        s += glass(716, yy + 54, 34, n, "gk")
        s += badge(i + 1, 690, yy + 24, 15, fill=SURFACE, color="#fff")
        s += txt(k, 770, yy + 46, 22, INK, "start", BOLD)
        p, _ = para(tx, 770, yy + 74, 350, 16.5, GRAY)
        s += p
    s += status("proto", 160, 556) + txt("BYTE pages", 262, 576, 16, GRAY)
    s += status("coming", 510, 556) + txt("price per visit", 590, 576, 16, GRAY)
    return W, H, s, False


# ---------------------------------------------------------------- 12 Privacy
def f12_privacy():
    W, H = 1200, 1180
    s = header("Private by design",
             "No account. No names. A key instead of an identity.")
    s += title("Who sees what", 60, 190, 28)
    cols = [("First relay", "forward"), ("Middle relay", "forward"),
            ("Last relay", "forward"), ("Listener on the wire", "signal")]
    rows = ["The content", "Who sent it", "Who it is for", "The whole route"]
    sees = [[0, 0, 0, 0], [1, 0, 0, 0], [0, 0, 1, 0], [0, 0, 0, 0]]
    x0, y0, cw, rh = 330, 225, 200, 78
    for j, (c, n) in enumerate(cols):
        x = x0 + j * cw + cw / 2
        s += glass(x, y0 + 22, 24, n, "gk", shadow=False)
        p, _ = para(c, x, y0 + 72, cw - 20, 16.5, INK, "middle", BOLD, 1.15)
        s += p
    for i, r in enumerate(rows):
        y = y0 + 132 + i * rh
        s += f'<rect x="60" y="{y - 36}" width="1080" height="{rh - 8}" rx="24" fill="{"#fff" if i % 2 == 0 else GLASS}" fill-opacity="{1 if i % 2 == 0 else .55}"/>'
        s += txt(r, 90, y + 8, 21, INK, "start", BOLD)
        for j in range(4):
            x = x0 + j * cw + cw / 2
            if sees[i][j]:
                s += f'<circle cx="{x}" cy="{y}" r="22" fill="#FFE9B0"/>' + txt("sees", x, y + 6, 14.5, "#7A5200", "middle", BOLD)
            else:
                s += glass(x, y, 22, "eye_off", "gk", shadow=False)
    s += txt("«Sees» = only as the neighbour who handed it over or receives it next. Nobody sees both ends.", 60, 652, 16, GRAY)
    s += '<g transform="translate(0,62)">'
    # Middle: how
    s += title("How", 60, 650, 28)
    how = [("onion", "Onion layers", "One envelope per hop, each opened by one relay only."),
           ("lock", "Encrypted per link", "Neighbours set up a private link first."),
           ("user", "Key, not name", "Your identity is a public key. No phone number, no email."),
           ("wave", "Padded sizes", "Billed sizes are randomly padded, so size alone does not give you away.")]
    for i, (n, k, tx) in enumerate(how):
        x = 60 + i * 275
        s += card(x, 675, 255, 215, "#fff", r=30)
        s += glass(x + 52, 730, 30, n, "gk")
        fs = 19.5
        while width_of(k, fs, BOLD) > 212 and fs > 14:
            fs -= 0.5
        s += txt(k, x + 24, 800, fs, INK, "start", BOLD)
        p, _ = para(tx, x + 24, 826, 210, 15.5, GRAY)
        s += p
    # bottom: stays on the device / opt-in
    s += card(60, 920, 540, 200, GLASS, r=30, shadow=False)
    s += glass(112, 975, 28, "key", "gk") + txt("Never leaves your device", 156, 983, 21, SURFACE, "start", BOLD)
    p, _ = para("Your secret keys. The 12-word backup is optional and kept outside the app. A backup is encrypted and goes only to devices you choose. The network keeps no account for you.", 90, 1022, 480, 15.5, INK)
    s += p
    s += card(630, 920, 510, 200, "#fff", r=30)
    s += txt("Your choice, always off until you switch it on", 656, 960, 19, INK, "start", BOLD)
    opt = [("pin", "Show my area on the coverage map (GPS)"),
           ("user", "Create a profile"),
           ("search", "Be findable, search for people")]
    for i, (n, k) in enumerate(opt):
        y = 1000 + i * 38
        s += ico("toggle", 672, y - 5, 20, GRAY, 1.7) + txt(k, 706, y, 16.5, INK)
    s += status("coming", 1040, 1080)
    s += pill_auto(600, 1138, "Not yet independently audited", "#FFF1CF", "#7A5200", 15, 30) if False else ""
    s += '</g>'
    return W, 1250, s, False


# ---------------------------------------------------------------- 13 Devices and routes
def f13_devices():
    W, H = 1200, 1000
    s = header("Devices and paths",
             "These are only transport paths. New ones plug in without changing the protocol.")
    s += card(60, 140, 1080, 360, "#fff", r=34)
    s += pill_auto(180, 160, "works today, tested", "#D9FBEF", "#0B6B4D", 16, 32)
    dev = [("laptop", "PC"), ("laptop", "Ultrabook"), ("phone", "Android phone"), ("phone", "Phone A")]
    ways = [("wifi", "Wi-Fi / LAN"), ("bt", "Bluetooth"), ("usb", "USB"), ("lock", "Tunnel"), ("qr", "QR (as file)")]
    s += txt("Devices", 90, 245, 20, INK, "start", BOLD)
    for i, (n, k) in enumerate(dev):
        x = 150 + i * 160
        s += glass(x + 100, 300, 38, n, "gk") + txt(k, x + 100, 370, 16, INK, "middle", BOLD)
    s += txt("Paths", 90, 420, 20, INK, "start", BOLD) if False else ""
    for i, (n, k) in enumerate(ways):
        x = 150 + i * 160
        s += glass(x + 100, 432, 30, n, "gi", shadow=False) + txt(k, x + 100, 484, 15, INK, "middle")
    p, _ = para("Tested chains, same checksum at both ends:\nPC → Ultrabook → Phone D (Wi-Fi, Bluetooth): 83 ms. Via tunnel to the Phone A: 279 ms.", 800, 262, 310, 16, GRAY)
    s += p
    s += glass(960, 408, 44, "check", "gk") if False else ""
    s += card(60, 530, 1080, 400, GLASS, r=34, shadow=False)
    s += pill_auto(150, 550, "coming: just more paths", "#E6E9FB", SURFACE, 16, 32, border=ACCENT)
    nxt = [("esp", "ESP32"), ("tv", "TV"), ("bt", "BLE"), ("wave", "NFC"), ("radio", "LoRa / radio"),
           ("sat", "Satellite"), ("ultra", "Ultrasound"), ("sms", "USSD / SMS"), ("call", "Phone modem")]
    for i, (n, k) in enumerate(nxt):
        x = 150 + (i % 5) * 200
        y = 650 + (i // 5) * 140
        s += f'<circle cx="{x + 60}" cy="{y}" r="46" fill="none" stroke="{ACCENT}" stroke-width="2.5" stroke-dasharray="5 8"/>'
        s += glass(x + 60, y, 36, n, "gi", shadow=False) + txt(k, x + 60, y + 72, 17, INK, "middle", BOLD)
    s += txt("Phone modem: tested in simulation. ESP32: firmware prepared. The rest: planned.", 60, 960, 16, GRAY)
    return W, H, s, False


# ---------------------------------------------------------------- 14 Backbone
def f14_backbone():
    W, H = 1200, 860
    s = header("Ultra-fast, too",
             "Not only an emergency network. Strong links between houses and cities carry real speed.")
    C = {"A": (190, 400), "B": (520, 270), "C": (860, 380), "D": (1020, 620), "E": (470, 600)}
    links = [("A", "B", "laser"), ("B", "C", "radio"), ("C", "D", "laser"), ("A", "E", "radio"), ("E", "C", "wifi"), ("E", "D", "wifi")]
    best = [("A", "B"), ("B", "C"), ("C", "D")]
    for a, b, k in links:
        if (a, b) not in best:
            s += arc(*C[a], *C[b], 0.08, GRAY, 4, .7, dash="3 11")
    for a, b in best:
        s += arc(*C[a], *C[b], 0.08, MAIN, 10, .35)
        s += arc(*C[a], *C[b], 0.08, MINT, 7, 1, pulse=False)
        s += arc(*C[a], *C[b], 0.08, "#fff", 2.5, .9, dash="2 18")
    vill = {"A": [(90, 290), (110, 520), (60, 410)], "B": [(400, 170), (630, 170), (530, 150)], "C": [(930, 270), (990, 440), (790, 480)],
            "D": [(1110, 700), (930, 740), (1100, 540)], "E": [(360, 700), (560, 720), (330, 560)]}
    for k, vs in vill.items():
        for (x, y) in vs:
            s += arc(*C[k], x, y, 0.05, MINT, 2.5, .9)
            s += glass(x, y, 15, "house", "gi", shadow=False)
    mid = {"AB": (355, 320), "BC": (690, 300), "CD": (940, 495)}
    for (a, b), (n, lab) in zip(best, [("laser", "Laser"), ("radio", "Directional radio"), ("laser", "Laser")]):
        x, y = (C[a][0] + C[b][0]) / 2, (C[a][1] + C[b][1]) / 2 - 38
        s += glass(x, y, 22, n if n == "laser" else "mast", "gk", shadow=False)
    for k, (x, y) in C.items():
        s += glass(x, y, 44, "house", "gk")
    s += pill_auto(520, 330, "the fastest line wins", "#D9FBEF", "#0B6B4D", 16, 32)
    # Legend
    lg = [("laser", "Laser (free-space optics)"), ("mast", "Directional radio"), ("wifi", "Strong Wi-Fi")]
    for i, (n, k) in enumerate(lg):
        x = 70 + i * 380
        s += glass(x + 24, 795, 24, n, "gi", shadow=False) + txt(k, x + 62, 802, 17, INK, "start", BOLD)
    s += status("proto", 1020, 770) if False else ""
    s += txt("Route choice by price and speed: prototype. Laser and radio links: vision.", 60, 840, 15.5, GRAY)
    return W, H, s, False


# ---------------------------------------------------------------- 15 Possibilities
def f15_possibilities():
    W, H = 1200, 980
    s = header("Everything is possible on BYTE",
             "One network, many uses. Marked honestly: built, being built, coming.")
    cx, cy = 600, 520
    items = [("send", "Payments", "proto"), ("chat", "Messages", "proto"), ("page", "Web pages", "proto"),
             ("forward", "Share internet", "proto"), ("gift", "Gifts", "proto"), ("call", "Phone line", "building"),
             ("radio", "Radio paths", "coming"), ("pin", "Coverage map", "coming"), ("user", "Profiles", "coming"),
             ("search", "Find people", "coming")]
    pts = []
    for i, it in enumerate(items):
        a = -math.pi / 2 + i * 2 * math.pi / len(items)
        pts.append((cx + 410 * math.cos(a), cy + 290 * math.sin(a), it))
    for x, y, it in pts:
        s += arc(cx, cy, x, y, 0.06, ACCENT, 3, .7, pulse=(it[2] == "proto"))
    s += logo(cx, cy, 94)
    s += txt("BYTE", cx, cy + 135, 26, SURFACE, "middle", TITLE)
    for x, y, (n, k, st) in pts:
        s += glass(x, y, 44, n, "gk" if st == "proto" else "gi")
        s += txt(k, x, y + 72, 19, INK, "middle", BOLD)
        s += status(st, x, y + 84)
    return W, H, s, False


# ---------------------------------------------------------------- 16 Uses
def f16_uses():
    W, H = 1200, 500
    s = header("Where BYTE helps", "Vision: the situations BYTE is designed for.")
    it = [("mountain", "Dead zones", "Mountain huts, ferries, remote roads: devices extend each other."),
          ("storm", "Disasters", "When towers fail, phones pass messages and credit on, and sync later."),
          ("house", "Poorer regions", "Where data is costly, neighbours pool a connection and set a price."),
          ("lock", "Censorship", "Demand is real: an offline chat app had 48,781 downloads in Nepal in one day."),
          ("tent", "Festivals", "Thousands of phones, one crowded cell: the crowd carries itself.")]
    for i, (n, k, tx) in enumerate(it):
        x = 60 + i * 218
        s += card(x, 150, 204, 300, "#fff", r=32)
        s += glass(x + 102, 220, 44, n, "gk")
        s += txt(k, x + 102, 306, 21, INK, "middle", BOLD)
        p, _ = para(tx, x + 102, 340, 170, 16, GRAY, "middle")
        s += p
    return W, H, s, False


# ---------------------------------------------------------------- 17 Comparison
def f17_compare():
    W, H = 1200, 800
    s = header("BYTE compared", "Public facts, checked 10 Dec 2026. BYTE's row is the design of a prototype.")
    cols = [("forward", "Share internet"), ("offline", "Pay with no network"), ("star", "No mining or staking"),
            ("user", "No account"), ("wave", "Free and direct nearby")]
    rows = [("Internet today", "globe", [0, 0, 2, 0, 0]),
            ("Mesh chat apps", "chat", [0, 0, 2, 2, 1]),
            ("Crypto networks", "coins" if False else "tag", [1, 0, 0, 2, 0]),
            ("BYTE", "globe", [2, 2, 2, 2, 2])]
    x0, y0, cw, rh = 330, 195, 163, 100
    for j, (n, k) in enumerate(cols):
        x = x0 + j * cw + cw / 2
        s += glass(x, y0 + 24, 24, n, "gi", shadow=False)
        p, _ = para(k, x, y0 + 74, cw - 14, 15.5, INK, "middle", BOLD, 1.15)
        s += p
    for i, (name, n, cells) in enumerate(rows):
        y = y0 + 160 + i * rh
        byte = name == "BYTE"
        s += f'<rect x="60" y="{y - 42}" width="1080" height="{rh - 12}" rx="30" fill="{"url(#gm)" if False else (GLASS if byte else "#fff")}" stroke="{MINT if byte else "#DDE2F7"}" stroke-width="{3 if byte else 1.5}"{" stroke-dasharray=&quot;8 8&quot;" if False else ""}/>'
        s += (logo(110, y, 26) if byte else glass(110, y, 26, n, "gi", shadow=False))
        s += txt(name, 152, y + 8, 22, INK, "start", BOLD)
        for j, c in enumerate(cells):
            x = x0 + j * cw + cw / 2
            if c == 2:
                s += glass(x, y, 22, "check", "gk", shadow=False)
            elif c == 1:
                s += f'<circle cx="{x}" cy="{y}" r="22" fill="#fff" stroke="{MAIN}" stroke-width="3"/><path d="M{x} {y - 22} A22 22 0 0 1 {x} {y + 22} Z" fill="{MAIN}"/>'
            else:
                s += f'<circle cx="{x}" cy="{y}" r="22" fill="{GLASS}" stroke="#C9D2FF" stroke-width="2"/><path d="M{x - 8} {y} h16" stroke="{GRAY}" stroke-width="3" stroke-linecap="round"/>'
    ly = 745
    s += glass(80, ly, 12, "check", "gk", shadow=False) + txt("yes", 100, ly + 6, 16, INK)
    s += f'<circle cx="170" cy="{ly}" r="12" fill="#fff" stroke="{MAIN}" stroke-width="3"/><path d="M170 {ly - 12} A12 12 0 0 1 170 {ly + 12} Z" fill="{MAIN}"/>' + txt("partly", 192, ly + 6, 16, INK)
    s += f'<circle cx="300" cy="{ly}" r="12" fill="{GLASS}" stroke="#C9D2FF" stroke-width="2"/>' + txt("no", 322, ly + 6, 16, INK)
    s += txt("BYTE: design, not yet a shipped product.", 1140, ly + 6, 16, GRAY, "end")
    return W, H, s, False


# ---------------------------------------------------------------- 18 Security
def f18_security():
    W, H = 1200, 700
    s = header("Security, tested hard", "The core was attacked on purpose. Every gap got a proof test, a fix and a green run.")
    s += glass(230, 380, 110, "shield", "gk")
    st = [("122", "tests in the core and the account module, with fuzzing"),
          ("10", "gaps found and closed in the last round"),
          ("3", "residual risks, written down openly and pinned by tests")]
    for i, (v, k) in enumerate(st):
        y = 190 + i * 140
        s += card(430, y, 710, 122, "#fff", r=34)
        s += txt(v, 520, y + 82, 66, SURFACE, "middle", TITLE)
        p, _ = para(k, 610, y + 54, 500, 20.5, INK, "start", BOLD)
        s += p
    s += card(60, 620, 1080, 56, "#FFF8E5", "#F4D58A", r=28, shadow=False)
    s += txt("Honest: not yet independently audited. Without a chip, double spending is caught when lists meet, not before.", 600, 656, 17.5, "#7A5200", "middle", BOLD)
    return W, H, s, False


FIGS = [("09-phone", f09_phone), ("10-village", f10_village), ("11-websites", f11_websites), ("12-privacy", f12_privacy),
        ("13-devices", f13_devices), ("14-backbone", f14_backbone), ("15-possibilities", f15_possibilities),
        ("16-uses", f16_uses), ("17-compare", f17_compare), ("18-security", f18_security)]
