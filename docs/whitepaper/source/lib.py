"""Building blocks for the whitepaper figures (CI "Network"): text as paths, glass circles, icons, arcs.

All original code. Text is converted to paths (no font problems on GitHub).
"""
from __future__ import annotations

import math
import sys
from pathlib import Path

CI_SOURCE = Path(__file__).resolve().parents[2] / "ci" / "source"
sys.path.insert(0, str(CI_SOURCE))
from ci_build import text_path  # noqa: E402

# CI "Network"
DEEP, SURFACE, MAIN, MINT = "#101633", "#26357F", "#5B7CFA", "#4FE3B0"
ACCENT, GLASS, PAPER, INK = "#A9B8FF", "#EEF1FF", "#F7F8FC", "#141A33"
GRAY = "#6F78A6"
INDIGO = "#4A63E8"

TITLE = ("Space Grotesk", "SpaceGrotesk[wght].ttf", {"wght": 600})
TEXT = ("IBM Plex Sans", "IBMPlexSans[wdth,wght].ttf", {"wght": 400, "wdth": 100})
BOLD = ("IBM Plex Sans", "IBMPlexSans[wdth,wght].ttf", {"wght": 600, "wdth": 100})


def width_of(text, size, spec=TEXT):
    return text_path(spec, text, size, 0, 0)[1]


def txt(text, x, y, size=22, color=INK, anchor="start", spec=TEXT, op=1.0):
    """One line of text as a path; y = baseline."""
    b = text_path(spec, text, size, 0, 0)[1]
    dx = {"start": 0, "middle": -b / 2, "end": -b}[anchor]
    d, _ = text_path(spec, text, size, x + dx, y)
    o = f' fill-opacity="{op}"' if op != 1 else ""
    return f'<path d="{d}" fill="{color}"{o}/>'


def title(text, x, y, size=34, color=INK, anchor="start"):
    return txt(text, x, y, size, color, anchor, TITLE)


def wrap(text, maxw, size, spec=TEXT):
    out, cur = [], ""
    for w in text.split(" "):
        probe = (cur + " " + w).strip()
        if cur and width_of(probe, size, spec) > maxw:
            out.append(cur)
            cur = w
        else:
            cur = probe
    if cur:
        out.append(cur)
    return out


def para(text, x, y, maxw, size=22, color=INK, anchor="start", spec=TEXT, lh=1.32, op=1.0):
    """Umbrochener Absatz (\\n = harter Umbruch); gibt (svg, next_y) zurueck."""
    s = []
    for z in text.split("\n"):
        for zz in wrap(z, maxw, size, spec):
            s.append(txt(zz, x, y, size, color, anchor, spec, op))
            y += size * lh
    return "".join(s), y


def DEFS():
    return f"""
<linearGradient id="gk" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="{INDIGO}"/><stop offset="1" stop-color="{MINT}"/></linearGradient>
<linearGradient id="gi" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="{MAIN}"/><stop offset="1" stop-color="{SURFACE}"/></linearGradient>
<linearGradient id="gd" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="{SURFACE}"/><stop offset="1" stop-color="{DEEP}"/></linearGradient>
<linearGradient id="gm" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="{INDIGO}"/><stop offset="1" stop-color="{MINT}"/></linearGradient>
<radialGradient id="gl" cx="0.32" cy="0.18" r="0.75"><stop offset="0" stop-color="#fff" stop-opacity="0.55"/><stop offset="0.55" stop-color="#fff" stop-opacity="0.08"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient>
<linearGradient id="gr" x1="0" y1="0" x2="0.6" y2="1"><stop offset="0" stop-color="#fff" stop-opacity="0.85"/><stop offset="1" stop-color="#fff" stop-opacity="0.08"/></linearGradient>
<linearGradient id="gc" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fff"/><stop offset="1" stop-color="{GLASS}"/></linearGradient>
<filter id="sh" x="-30%" y="-30%" width="160%" height="170%"><feDropShadow dx="0" dy="5" stdDeviation="6" flood-color="{DEEP}" flood-opacity="0.28"/></filter>
<filter id="shk" x="-10%" y="-10%" width="120%" height="125%"><feDropShadow dx="0" dy="4" stdDeviation="8" flood-color="{DEEP}" flood-opacity="0.12"/></filter>
"""


def logo(cx, cy, r):
    """Network logomark from the CI (variant B): three connected dots on a glass disc."""
    k = r / 50
    return (f'<g transform="translate({cx - 60 * k:.2f},{cy - 60 * k:.2f}) scale({k:.4f})">'
            f'<circle cx="60" cy="60" r="50" fill="url(#gk)" filter="url(#sh)"/>'
            '<path d="M34 46 Q 60 26 88 42" fill="none" stroke="#fff" stroke-opacity="0.9" stroke-width="4.5" stroke-linecap="round"/>'
            '<path d="M88 42 Q 90 72 62 88" fill="none" stroke="#fff" stroke-opacity="0.65" stroke-width="4" stroke-linecap="round"/>'
            '<path d="M62 88 Q 34 76 34 46" fill="none" stroke="#fff" stroke-opacity="0.45" stroke-width="3.5" stroke-linecap="round"/>'
            f'<path d="M34 46 Q 60 26 88 42" fill="none" stroke="{MINT}" stroke-width="4.5" stroke-linecap="round" stroke-dasharray="2 12"/>'
            '<circle cx="34" cy="46" r="8" fill="#fff"/><circle cx="88" cy="42" r="8" fill="#fff"/><circle cx="62" cy="88" r="8" fill="#fff"/>'
            f'<circle cx="34" cy="46" r="3.2" fill="{MAIN}"/><circle cx="88" cy="42" r="3.2" fill="{MINT}"/><circle cx="62" cy="88" r="3.2" fill="{MAIN}"/>'
            '<circle cx="60" cy="60" r="50" fill="url(#gl)"/><circle cx="60" cy="60" r="49.2" fill="none" stroke="url(#gr)" stroke-width="1.6"/></g>')


def svg(w, h, content, dark=False, corner_logo=True):
    if dark:
        bg = f'<rect width="{w}" height="{h}" rx="40" fill="url(#gd)"/>'
    else:
        bg = (f'<rect width="{w}" height="{h}" rx="40" fill="{PAPER}"/>'
              f'<rect x=".75" y=".75" width="{w-1.5}" height="{h-1.5}" rx="39.5" fill="none" stroke="#DDE2F7" stroke-width="1.5"/>')
    corner = logo(w - 78, 70, 30) if corner_logo else ""
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">'
            f"<defs>{DEFS()}</defs>{bg}{content}{corner}</svg>\n")


# ------------------------------------------------------------ Icons (24-unit grid, line style)
IC = {
    "phone": '<rect x="7" y="3" width="10" height="18" rx="2.6"/><path d="M11 18h2"/>',
    "laptop": '<rect x="5" y="6" width="14" height="9.5" rx="1.8"/><path d="M3 19h18"/>',
    "router": '<rect x="4" y="14" width="16" height="6" rx="3"/><path d="M8 14V8M16 14V8"/><circle cx="8.5" cy="17" r=".7"/>',
    "tv": '<rect x="3" y="5" width="18" height="12" rx="2.5"/><path d="M9 20h6"/>',
    "esp": '<rect x="7" y="7" width="10" height="10" rx="2"/><path d="M10 4v3M14 4v3M10 17v3M14 17v3M4 10h3M4 14h3M17 10h3M17 14h3"/>',
    "globe": '<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c3.2 3 3.2 15 0 18M12 3c-3.2 3-3.2 15 0 18"/>',
    "lock": '<rect x="6" y="11" width="12" height="9" rx="2.5"/><path d="M9 11V8a3 3 0 0 1 6 0v3"/>',
    "shield": '<path d="M12 3l7 3v5c0 5-3 8-7 10-4-2-7-5-7-10V6z"/><path d="M9 12l2 2 4-4"/>',
    "check": '<path d="M5 12.5l4.5 4.5L19 7.5"/>',
    "x": '<path d="M6 6l12 12M18 6L6 18"/>',
    "gift": '<rect x="4" y="10" width="16" height="10" rx="2"/><path d="M12 10v10M4 14h16M12 10c-4 0-4-5-1-5 2 0 1 5 1 5zM12 10c4 0 4-5 1-5-2 0-1 5-1 5z"/>',
    "chat": '<path d="M5 5h14v10H10l-4 4v-4H5z"/>',
    "page": '<rect x="5" y="3" width="14" height="18" rx="2.2"/><path d="M8 8h8M8 12h8M8 16h5"/>',
    "pin": '<path d="M12 21s-6-6-6-11a6 6 0 0 1 12 0c0 5-6 11-6 11z"/><circle cx="12" cy="10" r="2.2"/>',
    "user": '<circle cx="12" cy="8" r="3.6"/><path d="M5 20c0-4 3-6 7-6s7 2 7 6"/>',
    "users": '<circle cx="9" cy="9" r="3"/><circle cx="17" cy="10" r="2.4"/><path d="M3 19c0-3.5 2.5-5 6-5s6 1.5 6 5M15.5 14.4c3 0 5.5 1 5.5 4.6"/>',
    "search": '<circle cx="11" cy="11" r="6"/><path d="M16 16l4.5 4.5"/>',
    "signal": '<path d="M12 12v8"/><circle cx="12" cy="10" r="1.3"/><path d="M7.6 5.6a6.2 6.2 0 0 0 0 8.8M16.4 5.6a6.2 6.2 0 0 1 0 8.8M4.8 3a10 10 0 0 0 0 14M19.2 3a10 10 0 0 1 0 14"/>',
    "sat": '<path d="M12 9.5l2.5 2.5-2.5 2.5L9.5 12zM6 6l3.5 3.5M14.5 14.5L18 18M4 11a8 8 0 0 0 9 9M4 7a12 12 0 0 0 13 13"/>',
    "wifi": '<path d="M4.5 9.5a11 11 0 0 1 15 0M7.5 13a6.6 6.6 0 0 1 9 0"/><circle cx="12" cy="17" r="1"/>',
    "call": '<path d="M6 4h3l1.5 4-2 1.5a11 11 0 0 0 5 5l1.5-2 4 1.5v3a2 2 0 0 1-2 2A13 13 0 0 1 4 6a2 2 0 0 1 2-2z"/>',
    "sms": '<path d="M4 5h16v11H11l-4 4v-4H4z"/><path d="M8 10.5h.1M12 10.5h.1M16 10.5h.1"/>',
    "tent": '<path d="M3 20L12 5l9 15zM12 20v-6"/>',
    "storm": '<path d="M7 15.5a4 4 0 0 1 .5-8 5 5 0 0 1 9.5 1 3.4 3.4 0 0 1 .5 7"/><path d="M12.5 12l-2.2 4h3l-2.3 4.5"/>',
    "mountain": '<path d="M3 19l6.5-11 4 6.5L16 11l5 8z"/>',
    "house": '<path d="M4 11l8-7 8 7M6.5 10v10h11V10"/><path d="M10 20v-5h4v5"/>',
    "tag": '<path d="M3 12.5V4h8.5L21 13.5 13.5 21z"/><circle cx="8" cy="8.5" r="1.3"/>',
    "clock": '<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>',
    "onion": '<circle cx="12" cy="12" r="9"/><circle cx="12" cy="12" r="5.5"/><circle cx="12" cy="12" r="2"/>',
    "key": '<circle cx="8" cy="12" r="3.5"/><path d="M11.5 12H21M18 12v3.5M15 12v2.5"/>',
    "toggle": '<rect x="3" y="8" width="18" height="8" rx="4"/><circle cx="8" cy="12" r="2.4"/>',
    "toggle_on": '<rect x="3" y="8" width="18" height="8" rx="4"/><circle cx="16" cy="12" r="2.4"/>',
    "eye_off": '<path d="M3 12c3-5 15-5 18 0-3 5-15 5-18 0z"/><circle cx="12" cy="12" r="2.6"/><path d="M4 4l16 16"/>',
    "bolt": '<path d="M13 3L6 13.5h5L10 21l8-11h-5.5z"/>',
    "laser": '<path d="M3 12h13"/><path d="M17 8l4 4-4 4"/><circle cx="3.5" cy="12" r="1.4"/>',
    "mast": '<path d="M12 21V9M8 21l4-12 4 12M9.5 15h5"/><path d="M7.6 5.6a6.2 6.2 0 0 0 0 4M16.4 5.6a6.2 6.2 0 0 1 0 4"/>',
    "bridge": '<path d="M3 17h18M5 17V9M19 17V9M5 9c4 7 10 7 14 0"/>',
    "paper": '<path d="M6 3h12v18l-2-1.5L14 21l-2-1.5L10 21l-2-1.5L6 21z"/><path d="M9 8h6M9 12h6"/>',
    "bars": '<path d="M5 20V12M10 20V6M15 20V10M20 20V4"/>',
    "send": '<path d="M7 17 17 7M9.5 7H17v7.5"/>',
    "receive": '<path d="M17 7 7 17M7 9.5V17h7.5"/>',
    "chip": '<rect x="7" y="7" width="10" height="10" rx="2.5"/><path d="M10 4v3M14 4v3M10 17v3M14 17v3M4 10h3M4 14h3M17 10h3M17 14h3"/>',
    "offline": '<path d="M5 10.5a10 10 0 0 1 14 0M8.2 14a5.5 5.5 0 0 1 7.6 0"/><circle cx="12" cy="17.5" r=".9"/><path d="M4 4l16 16"/>',
    "forward": '<circle cx="5" cy="12" r="2"/><circle cx="19" cy="12" r="2"/><path d="M7 12c3-6 7 6 10 0"/>',
    "qr": '<rect x="4" y="4" width="6" height="6" rx="1"/><rect x="14" y="4" width="6" height="6" rx="1"/><rect x="4" y="14" width="6" height="6" rx="1"/><path d="M14 14h2v2h-2zM18 14h2M14 18h2v2M18 18h2v2"/>',
    "bt": '<path d="M7 7l10 10-5 4V3l5 4L7 17"/>',
    "star": '<path d="M12 3l2.7 5.6 6.1.9-4.4 4.3 1 6.1-5.4-2.9-5.4 2.9 1-6.1-4.4-4.3 6.1-.9z"/>',
    "plus": '<path d="M12 5v14M5 12h14"/>',
    "usb": '<path d="M12 3v14M9 6l3-3 3 3M7 12v2.5a2 2 0 0 0 2 2h1M17 11v3a2 2 0 0 1-2 2h-3"/><circle cx="7" cy="10.5" r="1.4"/><rect x="15.5" y="8" width="3" height="3"/><circle cx="12" cy="19" r="1.6"/>',
    "wave": '<path d="M3 12c2-6 4-6 6 0s4 6 6 0 4-6 6 0"/>',
    "ultra": '<path d="M4 9v6M8 6v12M12 4v16M16 7v10M20 10v4"/>',
    "radio": '<rect x="4" y="9" width="16" height="11" rx="2.5"/><path d="M8 9L17 4M8 14.5h4"/><circle cx="16" cy="14.5" r="2"/>',
}


def ico(name, cx, cy, r=26, color="#fff", sw=1.9, fill_="none"):
    s = r / 12 * 0.92
    return (f'<g transform="translate({cx - 12 * s:.2f},{cy - 12 * s:.2f}) scale({s:.3f})" fill="{fill_}" stroke="{color}" '
            f'stroke-width="{sw}" stroke-linecap="round" stroke-linejoin="round">{IC[name]}</g>')


def glass(cx, cy, r, name=None, grad="gk", color="#fff", sw=1.9, shadow=True):
    """Round glass tile with an icon."""
    f = ' filter="url(#sh)"' if shadow else ""
    s = (f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="url(#{grad})"{f}/>'
         f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="url(#gl)"/>'
         f'<circle cx="{cx}" cy="{cy}" r="{r - .8}" fill="none" stroke="url(#gr)" stroke-width="1.5"/>')
    if name:
        s += ico(name, cx, cy, r * 0.56, color, sw)
    return s


def light(cx, cy, r, name, color=MAIN, sw=2.0):
    """Light glass tile (for dark surfaces and "no" states)."""
    return (f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="url(#gc)" filter="url(#shk)"/>'
            f'<circle cx="{cx}" cy="{cy}" r="{r - .8}" fill="none" stroke="#fff" stroke-width="1.5"/>'
            + ico(name, cx, cy, r * 0.56, color, sw))


def card(x, y, w, h, fill="#fff", border="#DDE2F7", r=30, shadow=True):
    f = ' filter="url(#shk)"' if shadow else ""
    return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="{fill}" stroke="{border}" stroke-width="1.5"{f}/>'


def arc(x1, y1, x2, y2, bend=0.25, color=MAIN, w=4, op=0.9, dash=None, pulse=False):
    mx, my = (x1 + x2) / 2, (y1 + y2) / 2
    dx, dy = x2 - x1, y2 - y1
    cx, cy = mx - dy * bend, my + dx * bend
    d = f"M{x1:.1f} {y1:.1f} Q {cx:.1f} {cy:.1f} {x2:.1f} {y2:.1f}"
    da = f' stroke-dasharray="{dash}"' if dash else ""
    s = f'<path d="{d}" fill="none" stroke="{color}" stroke-opacity="{op}" stroke-width="{w}" stroke-linecap="round"{da}/>'
    if pulse:
        s += f'<path d="{d}" fill="none" stroke="{MINT}" stroke-width="{w}" stroke-linecap="round" stroke-dasharray="2 14"/>'
    return s


def arrow(x1, y1, x2, y2, color=MAIN, w=5, bend=0.0):
    """Arc with an arrowhead at the end."""
    mx, my = (x1 + x2) / 2, (y1 + y2) / 2
    dx, dy = x2 - x1, y2 - y1
    cx, cy = mx - dy * bend, my + dx * bend
    ang = math.atan2(y2 - cy, x2 - cx)
    a1, a2 = ang + math.radians(150), ang - math.radians(150)
    L = 14
    return (arc(x1, y1, x2, y2, bend, color, w, 1) +
            f'<path d="M{x2 + L * math.cos(a1):.1f} {y2 + L * math.sin(a1):.1f} L{x2} {y2} L{x2 + L * math.cos(a2):.1f} {y2 + L * math.sin(a2):.1f}" '
            f'fill="none" stroke="{color}" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round"/>')


def pill(x, y, w, h, text, fill=GLASS, color=SURFACE, size=18, spec=BOLD, border=None):
    st = f' stroke="{border}" stroke-width="1.5"' if border else ""
    return (f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{h / 2}" fill="{fill}"{st}/>'
            + txt(text, x + w / 2, y + h / 2 + size * 0.35, size, color, "middle", spec))


def pill_auto(cx, y, text, fill=GLASS, color=SURFACE, size=18, h=34, spec=BOLD, border=None, pad=18):
    w = width_of(text, size, spec) + 2 * pad
    return pill(cx - w / 2, y, w, h, text, fill, color, size, spec, border)


def status(kind, cx, y):
    """Status badge: 'proto' (runs in the prototype) | 'building' (being built) | 'coming' (vision/plan)."""
    label, fill, color = {
        "proto": ("works in prototype", "#D9FBEF", "#0B6B4D"),
        "building": ("being built", "#FFF1CF", "#7A5200"),
        "coming": ("coming", "#E6E9FB", SURFACE),
    }[kind]
    return pill_auto(cx, y, label, fill, color, 15, 28, BOLD, pad=13)


def header(title_text, sub=None, dark=False, y=74):
    f = "#fff" if dark else INK
    s = title(title_text, 60, y, 40, f)
    if sub:
        s += txt(sub, 60, y + 40, 23, "#C9D2FF" if dark else GRAY)
    return s
