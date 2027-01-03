"""BYTE corporate identity: generates all logos, icons and mockups for the three variants.

Everything is original code (SVG). Text is converted to paths (fontTools) so the files
look the same without any installed font. PNGs are rendered by Playwright, headless and muted.

    python ci_build.py          # rebuild SVG + PNG
    python ci_build.py --svg-only
"""
from __future__ import annotations

import math
import sys
from pathlib import Path

from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

CI = Path(__file__).resolve().parent.parent
FONTS = CI / "fonts"
OUTPUT = CI / "variants"

# ---------------------------------------------------------------- Variants
VARIANTS = {
    "a-current": {
        "name": "Current",
        "idea": "Three data streams flow through a glass disc, and two points are connected.",
        "title": ("Manrope", "Manrope[wght].ttf", {"wght": 700}),
        "text": ("Inter", "Inter[opsz,wght].ttf", {"wght": 400, "opsz": 14}),
        "tracking": 0.06,
        "colors": {
            "deep": "#0B1E2D", "surface": "#14324A", "main": "#1FA8C0",
            "light": "#5BE0D0", "accent": "#8FD3FF", "glass": "#E8F4F6",
            "paper": "#F5F9FA", "ink": "#0F2230",
        },
        "gradient": ("#1FA8C0", "#5BE0D0"),
        "icon_style": "line",
    },
    "b-network": {
        "name": "Network",
        "idea": "Three devices as points, joined by flowing arcs: relaying across the network.",
        "title": ("Space Grotesk", "SpaceGrotesk[wght].ttf", {"wght": 600}),
        "text": ("IBM Plex Sans", "IBMPlexSans[wdth,wght].ttf", {"wght": 400, "wdth": 100}),
        "tracking": 0.04,
        "colors": {
            "deep": "#101633", "surface": "#26357F", "main": "#5B7CFA",
            "light": "#4FE3B0", "accent": "#A9B8FF", "glass": "#EEF1FF",
            "paper": "#F7F8FC", "ink": "#141A33",
        },
        "gradient": ("#4A63E8", "#4FE3B0"),
        "icon_style": "line",  # Icons in the "Current" style, in Network colors (old duo icons: archive-icons-duo/)
    },
    "c-handover": {
        "name": "Handover",
        "idea": "A stream passes from hand to hand and is signed in the chip: the receipt.",
        "title": ("Sora", "Sora[wght].ttf", {"wght": 600}),
        "text": ("DM Sans", "DMSans[opsz,wght].ttf", {"wght": 400, "opsz": 14}),
        "tracking": 0.05,
        "colors": {
            "deep": "#18302E", "surface": "#1F6F66", "main": "#2FA596",
            "light": "#7FDCCB", "accent": "#F2A65A", "glass": "#F1EADC",
            "paper": "#FBF7F0", "ink": "#1E2626",
        },
        "gradient": ("#1F8A7E", "#7FDCCB"),
        "icon_style": "surface",
    },
}

COLOR_NAMES = {
    "deep": "Deep (dark background)", "surface": "Panel", "main": "Main color",
    "light": "Stream light", "accent": "Accent", "glass": "Glass", "paper": "Paper (light background)",
    "ink": "Ink (text)",
}

# ---------------------------------------------------------------- Text as path
_FONT_CACHE: dict = {}


def _font(file: str, axes: dict) -> TTFont:
    key = (file, tuple(sorted(axes.items())))
    if key not in _FONT_CACHE:
        f = TTFont(FONTS / file)
        all_axes = {a.axisTag: a.defaultValue for a in f["fvar"].axes}
        all_axes.update(axes)
        _FONT_CACHE[key] = instancer.instantiateVariableFont(f, all_axes)
    return _FONT_CACHE[key]


def text_path(spec, text: str, size: float, x: float, y: float, tracking: float = 0.0):
    """Returns (d, width); y = baseline."""
    _, file, axes = spec
    f = _font(file, axes)
    upm = f["head"].unitsPerEm
    s = size / upm
    cmap = f.getBestCmap()
    gs = f.getGlyphSet()
    parts, cx = [], 0.0
    for i, ch in enumerate(text):
        glyph_name = cmap.get(ord(ch))
        if glyph_name is None:
            continue
        pen = SVGPathPen(gs)
        gs[glyph_name].draw(TransformPen(pen, (s, 0, 0, -s, x + cx, y)))
        parts.append(pen.getCommands())
        cx += f["hmtx"][glyph_name][0] * s
        if i < len(text) - 1:
            cx += tracking * size
    return " ".join(parts), cx


def cap_height(spec) -> float:
    f = _font(spec[1], spec[2])
    os2 = f["OS/2"]
    return getattr(os2, "sCapHeight", 0) / f["head"].unitsPerEm or 0.7


# ---------------------------------------------------------------- Logomark
def _defs(v, p):
    c = v["colors"]
    a, b = v["gradient"]
    return f"""
  <linearGradient id="{p}body" x1="0" y1="0" x2="1" y2="1">
    <stop offset="0" stop-color="{a}"/><stop offset="1" stop-color="{b}"/>
  </linearGradient>
  <radialGradient id="{p}gloss" cx="0.32" cy="0.18" r="0.75">
    <stop offset="0" stop-color="#fff" stop-opacity="0.55"/>
    <stop offset="0.55" stop-color="#fff" stop-opacity="0.08"/>
    <stop offset="1" stop-color="#fff" stop-opacity="0"/>
  </radialGradient>
  <linearGradient id="{p}edge" x1="0" y1="0" x2="0.6" y2="1">
    <stop offset="0" stop-color="#fff" stop-opacity="0.85"/>
    <stop offset="1" stop-color="#fff" stop-opacity="0.08"/>
  </linearGradient>
  <filter id="{p}shadow" x="-30%" y="-30%" width="160%" height="170%">
    <feDropShadow dx="0" dy="5" stdDeviation="5" flood-color="{c['deep']}" flood-opacity="0.35"/>
  </filter>
  <clipPath id="{p}clip"><circle cx="60" cy="60" r="50"/></clipPath>"""


def _flow(v, p):
    c = v["colors"]
    if v is VARIANTS["a-current"]:
        return f"""
    <path d="M-4 84 C 26 84, 40 62, 62 66 S 96 82, 124 62" fill="none" stroke="#fff" stroke-opacity="0.32" stroke-width="2.5" stroke-linecap="round"/>
    <path d="M-4 40 C 24 40, 44 30, 64 38 S 98 50, 124 32" fill="none" stroke="#fff" stroke-opacity="0.42" stroke-width="3" stroke-linecap="round"/>
    <path d="M24 70 C 42 70, 46 50, 62 52 S 84 56, 96 46" fill="none" stroke="#fff" stroke-width="5.5" stroke-linecap="round"/>
    <circle cx="24" cy="70" r="7" fill="#fff"/><circle cx="96" cy="46" r="7" fill="#fff"/>
    <circle cx="96" cy="46" r="3" fill="{c['main']}"/>"""
    if v is VARIANTS["b-network"]:
        return f"""
    <path d="M34 46 Q 60 26 88 42" fill="none" stroke="#fff" stroke-opacity="0.9" stroke-width="4.5" stroke-linecap="round"/>
    <path d="M88 42 Q 90 72 62 88" fill="none" stroke="#fff" stroke-opacity="0.65" stroke-width="4" stroke-linecap="round"/>
    <path d="M62 88 Q 34 76 34 46" fill="none" stroke="#fff" stroke-opacity="0.45" stroke-width="3.5" stroke-linecap="round"/>
    <path d="M34 46 Q 60 26 88 42" fill="none" stroke="{c['light']}" stroke-width="4.5" stroke-linecap="round" stroke-dasharray="2 12"/>
    <circle cx="34" cy="46" r="8" fill="#fff"/><circle cx="88" cy="42" r="8" fill="#fff"/><circle cx="62" cy="88" r="8" fill="#fff"/>
    <circle cx="34" cy="46" r="3.2" fill="{c['main']}"/><circle cx="88" cy="42" r="3.2" fill="{c['light']}"/><circle cx="62" cy="88" r="3.2" fill="{c['main']}"/>"""
    return f"""
    <path d="M-4 92 C 18 92, 28 60, 46 60" fill="none" stroke="#fff" stroke-opacity="0.35" stroke-width="2.5" stroke-linecap="round"/>
    <path d="M27 80 C 38 80, 38 60, 48 60" fill="none" stroke="#fff" stroke-width="5.5" stroke-linecap="round"/>
    <path d="M72 60 C 82 60, 82 40, 93 40" fill="none" stroke="#fff" stroke-width="5.5" stroke-linecap="round"/>
    <rect x="45" y="45" width="30" height="30" rx="10" fill="#fff"/>
    <circle cx="60" cy="60" r="5.5" fill="{c['accent']}"/>
    <circle cx="27" cy="80" r="7" fill="#fff"/><circle cx="93" cy="40" r="7" fill="#fff"/>"""


def logomark_group(v, p: str) -> str:
    """Glass disc with the stream on a 0..120 grid (circle r=50)."""
    return f"""<g>
  <circle cx="60" cy="60" r="50" fill="url(#{p}body)" filter="url(#{p}shadow)"/>
  <g clip-path="url(#{p}clip)">{_flow(v, p)}
  </g>
  <circle cx="60" cy="60" r="50" fill="url(#{p}gloss)"/>
  <circle cx="60" cy="60" r="49.2" fill="none" stroke="url(#{p}edge)" stroke-width="1.6"/>
</g>"""


def svg(w, h, content, defs="", bg=None):
    backdrop = f'<rect width="{w}" height="{h}" fill="{bg}"/>' if bg else ""
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">'
            f"<defs>{defs}</defs>{backdrop}{content}</svg>\n")


def wordmark(v, size, x, y, color):
    d, b = text_path(v["title"], "BYTE", size, x, y, v["tracking"])
    return f'<path d="{d}" fill="{color}"/>', b


def lockup(v, mode: str):
    c = v["colors"]
    color = c["ink"] if mode == "light" else "#FFFFFF"
    gr = 64
    cap = cap_height(v["title"]) * gr
    wm, b = wordmark(v, gr, 0, 0, color)
    w = 120 + 26 + b + 12
    h = 136
    y = 68 + cap / 2
    wm, _ = wordmark(v, gr, 146, y, color)
    return svg(round(w), h, f'<g transform="translate(0,6)">{logomark_group(v, "m")}</g>' + wm, _defs(v, "m"))


def logomark(v):
    return svg(132, 136, f'<g transform="translate(6,6)">{logomark_group(v, "m")}</g>', _defs(v, "m"))


def app_icon(v, size=1024):
    c = v["colors"]
    s = size / 120
    defs = _defs(v, "m") + f"""
  <radialGradient id="ibg" cx="0.5" cy="0.35" r="0.75">
    <stop offset="0" stop-color="{c['surface']}"/><stop offset="1" stop-color="{c['deep']}"/>
  </radialGradient>"""
    content = (f'<g transform="scale({s})"><circle cx="60" cy="60" r="60" fill="url(#ibg)"/>'
              f'<g transform="translate(60,60) scale(0.82) translate(-60,-58)">{logomark_group(v, "m")}</g></g>')
    return svg(size, size, content, defs)


# ---------------------------------------------------------------- Icons
ICONS = {
    "pay": '<path d="M7 17 17 7M9.5 7H17v7.5"/>',
    "receive": '<path d="M17 7 7 17M7 9.5V17h7.5"/>',
    "relay": '<circle cx="5" cy="12" r="2"/><circle cx="19" cy="12" r="2"/><path d="M7 12c3-6 7 6 10 0"/>',
    "device": '<rect x="4" y="13" width="16" height="6" rx="3"/><path d="M8 13V7M16 13V7"/><circle cx="8.5" cy="16" r=".6"/>',
    "offline": '<path d="M5 10.5a10 10 0 0 1 14 0M8.2 14a5.5 5.5 0 0 1 7.6 0"/><circle cx="12" cy="17.5" r=".9"/><path d="M4 4l16 16"/>',
    "chip": '<rect x="7" y="7" width="10" height="10" rx="2.5"/><path d="M10 4v3M14 4v3M10 17v3M14 17v3M4 10h3M4 14h3M17 10h3M17 14h3"/>',
    "receipt": '<path d="M7 4h10v16l-2.5-1.5L12 20l-2.5-1.5L7 20Z"/><path d="M10 9h4M10 13h4"/>',
    "history": '<path d="M4 16c3 0 3-8 6-8s3 8 6 8 2-4 4-4"/>',
}
ICON_NAMES = {
    "pay": "Pay", "receive": "Receive", "relay": "Relay",
    "device": "Device", "offline": "Offline", "chip": "Secure chip", "receipt": "Receipt",
    "history": "History",
}


def icon_tile(v, name, cx, cy, r=28, p="k"):
    """Round glass tile with an icon; three styles, one per variant."""
    c = v["colors"]
    style = v["icon_style"]
    s = r * 1.0 / 24 * 1.05
    tx, ty = cx - 12 * s, cy - 12 * s
    if style == "line":
        tile = (f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="url(#{p}body)"/>'
                  f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="url(#{p}gloss)"/>'
                  f'<circle cx="{cx}" cy="{cy}" r="{r - .6}" fill="none" stroke="url(#{p}edge)" stroke-width="1.2"/>')
        stroke_color, fill_color, stroke_width = "#fff", "none", 1.8
    elif style == "duo":
        tile = (f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="#fff" fill-opacity="0.78" stroke="{c["accent"]}" stroke-opacity=".7" stroke-width="1.2"/>'
                  f'<circle cx="{cx + r * .45}" cy="{cy - r * .45}" r="{r * .13}" fill="{c["light"]}"/>')
        stroke_color, fill_color, stroke_width = c["surface"], "none", 1.9
    else:
        tile = (f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="{c["glass"]}" stroke="#fff" stroke-width="1.5"/>'
                  f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="url(#{p}gloss)"/>')
        stroke_color, fill_color, stroke_width = c["surface"], "none", 2.1
    return (tile + f'<g transform="translate({tx:.2f},{ty:.2f}) scale({s:.3f})" fill="{fill_color}" stroke="{stroke_color}" '
            f'stroke-width="{stroke_width}" stroke-linecap="round" stroke-linejoin="round">{ICONS[name]}</g>')


def icon_sheet(v):
    names = list(ICONS)
    w, h = 80 * len(names) + 16, 96
    content = "".join(icon_tile(v, n, 48 + i * 80, 48, 28, "m") for i, n in enumerate(names))
    return svg(w, h, content, _defs(v, "m"))


# ---------------------------------------------------------------- Mockups
def flow_background(w, h, color, opacity=0.18, n=5, seed=0):
    parts = []
    for i in range(n):
        y0 = h * (0.2 + 0.6 * i / max(n - 1, 1))
        amp = h * (0.06 + 0.03 * ((i + seed) % 3))
        phase = (i + seed) * 0.9
        pts = []
        for k in range(0, 41):
            x = w * k / 40
            y = y0 + amp * math.sin(2 * math.pi * k / 40 * 1.3 + phase)
            pts.append(f"{x:.1f} {y:.1f}")
        parts.append(f'<path d="M{" L".join(pts)}" fill="none" stroke="{color}" stroke-opacity="{opacity * (0.5 + 0.5 * ((i + 1) % 2))}" '
                     f'stroke-width="{1.2 + (i % 3) * 0.8}" stroke-linecap="round"/>')
    return "".join(parts)


def app_start(v):
    c = v["colors"]
    w, h = 390, 844
    dark = v is not VARIANTS["c-handover"]
    if v is VARIANTS["b-network"]:
        dark = False
    bg1, bg2 = (c["surface"], c["deep"]) if dark else (c["paper"], c["glass"])
    fg = "#FFFFFF" if dark else c["ink"]
    defs = _defs(v, "m") + f"""
  <linearGradient id="hg" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{bg1}"/><stop offset="1" stop-color="{bg2}"/></linearGradient>
  <linearGradient id="card" x1="0" y1="0" x2="1" y2="1">
    <stop offset="0" stop-color="#fff" stop-opacity="{.16 if dark else .85}"/><stop offset="1" stop-color="#fff" stop-opacity="{.06 if dark else .55}"/>
  </linearGradient>
  <filter id="soft" x="-20%" y="-20%" width="140%" height="160%"><feDropShadow dx="0" dy="10" stdDeviation="14" flood-color="{c['deep']}" flood-opacity="{.35 if dark else .14}"/></filter>"""
    parts = [f'<rect width="{w}" height="{h}" rx="48" fill="url(#hg)"/>',
             flow_background(w, h, c["light"] if dark else c["main"], 0.22, 6, 1)]
    # Status: offline-ready (icon + dot)
    parts.append(f'<rect x="{w / 2 - 34}" y="58" width="68" height="30" rx="15" fill="url(#card)" stroke="#fff" stroke-opacity=".35"/>'
                 f'<g transform="translate({w / 2 - 22},61) scale(1)" fill="none" stroke="{fg}" stroke-width="1.8" stroke-linecap="round">{ICONS["offline"]}</g>'
                 f'<circle cx="{w / 2 + 18}" cy="73" r="5" fill="{c["light"]}"/>')
    parts.append(f'<g transform="translate({w / 2 - 75},150) scale(1.25)">{logomark_group(v, "m")}</g>')
    wm, b = wordmark(v, 40, 0, 0, fg)
    wm, _ = wordmark(v, 40, w / 2 - b / 2, 350, fg)
    parts.append(wm)
    tagline_path, tagline_w = text_path(v["text"], "Not online. On BYTE.", 20, 0, 0)
    tagline_path, _ = text_path(v["text"], "Not online. On BYTE.", 20, w / 2 - tagline_w / 2, 392)
    parts.append(f'<path d="{tagline_path}" fill="{fg}" fill-opacity=".8"/>')
    # Balance card
    parts.append(f'<rect x="28" y="420" width="{w - 56}" height="150" rx="34" fill="url(#card)" stroke="#fff" stroke-opacity=".45" filter="url(#soft)"/>')
    number, line_w = text_path(v["title"], "1 250", 52, 0, 0)
    number, _ = text_path(v["title"], "1 250", 52, w / 2 - line_w / 2, 508)
    parts.append(f'<path d="{number}" fill="{fg}"/>')
    unit_path, eb = text_path(v["text"], "BYTE · valid offline", 15, 0, 0)
    unit_path, _ = text_path(v["text"], "BYTE · valid offline", 15, w / 2 - eb / 2, 540)
    parts.append(f'<path d="{unit_path}" fill="{fg}" fill-opacity=".65"/>')
    # Buttons
    for i, (n, x) in enumerate((("pay", 110), ("relay", w / 2), ("receive", w - 110))):
        r = 40 if n != "relay" else 30
        parts.append(f'<g filter="url(#soft)">{icon_tile(v, n, x, 640, r, "m")}</g>')
    parts.append(f'<rect x="{w / 2 - 60}" y="800" width="120" height="5" rx="2.5" fill="{fg}" fill-opacity=".35"/>')
    return svg(w, h, "".join(parts), defs)


def readme_banner(v):
    c = v["colors"]
    w, h = 1280, 320
    defs = _defs(v, "m") + f"""
  <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="{c['deep']}"/><stop offset="1" stop-color="{c['surface']}"/></linearGradient>"""
    parts = [f'<rect width="{w}" height="{h}" rx="24" fill="url(#bg)"/>', flow_background(w, h, c["light"], 0.28, 7, 2)]
    parts.append(f'<g transform="translate(90,85) scale(1.25)">{logomark_group(v, "m")}</g>')
    cap = cap_height(v["title"]) * 96
    wm, b = wordmark(v, 96, 270, 160 + cap / 2, "#FFFFFF")
    parts.append(wm)
    line_text, line_w = text_path(v["text"], "Not online. On BYTE.", 30, 0, 0)
    x = max(270 + b + 70, w - 90 - line_w)
    line_text, _ = text_path(v["text"], "Not online. On BYTE.", 30, x, 172)
    parts.append(f'<path d="{line_text}" fill="#fff" fill-opacity=".85"/>')
    return svg(w, h, "".join(parts), defs)


def business_card(v):
    c = v["colors"]
    kw, kh, gap = 1020, 660, 60
    w, h = kw * 2 + gap, kh
    defs = _defs(v, "m") + f"""
  <linearGradient id="vbg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="{c['deep']}"/><stop offset="1" stop-color="{c['surface']}"/></linearGradient>
  <clipPath id="vk"><rect width="{kw}" height="{kh}" rx="36"/></clipPath>"""
    front = [f'<rect width="{kw}" height="{kh}" rx="36" fill="url(#vbg)"/>',
             f'<g clip-path="url(#vk)">{flow_background(kw, kh, c["light"], 0.25, 6, 3)}</g>',
             f'<g transform="translate({kw / 2 - 90},150) scale(1.5)">{logomark_group(v, "m")}</g>']
    wm, b = wordmark(v, 72, 0, 0, "#fff")
    wm, _ = wordmark(v, 72, kw / 2 - b / 2, 470, "#fff")
    front.append(wm)
    back = [f'<rect width="{kw}" height="{kh}" rx="36" fill="{c["paper"]}" stroke="{c["glass"]}" stroke-width="3"/>',
              f'<g clip-path="url(#vk)">{flow_background(kw, kh, c["main"], 0.16, 4, 4)}</g>',
              f'<g transform="translate(80,80) scale(.8)">{logomark_group(v, "m")}</g>']
    lines = [("Balance that flows.", 40, c["ink"], 1), ("Offline like cash · every device relays", 24, c["ink"], .7),
              ("Device to device, no internet", 24, c["main"], 1)]
    y = 360
    for t, g, f, o in lines:
        d, _ = text_path(v["text"] if g < 40 else v["title"], t, g, 80, y)
        back.append(f'<path d="{d}" fill="{f}" fill-opacity="{o}"/>')
        y += g + 34
    for i, n in enumerate(("pay", "relay", "chip")):
        back.append(icon_tile(v, n, kw - 230 + i * 70, 560, 26, "m"))
    content = (f'<g>{"".join(front)}</g><g transform="translate({kw + gap},0)">{"".join(back)}</g>')
    return svg(w, h, content, defs)


def avatar(v):
    c = v["colors"]
    w = 800
    defs = _defs(v, "m") + f"""
  <radialGradient id="abg" cx="0.5" cy="0.4" r="0.8"><stop offset="0" stop-color="{c['surface']}"/><stop offset="1" stop-color="{c['deep']}"/></radialGradient>"""
    content = (f'<rect width="{w}" height="{w}" fill="url(#abg)"/>{flow_background(w, w, c["light"], 0.2, 5, 5)}'
              f'<g transform="translate(400,400) scale(4.4) translate(-60,-58)">{logomark_group(v, "m")}</g>')
    return svg(w, w, content, defs)


# ---------------------------------------------------------------- Build
def build() -> list[Path]:
    files = []
    for vid, v in VARIANTS.items():
        d = OUTPUT / vid
        (d / "logo").mkdir(parents=True, exist_ok=True)
        (d / "application").mkdir(parents=True, exist_ok=True)
        pieces = {
            "logo/logomark.svg": logomark(v),
            "logo/logo-light.svg": lockup(v, "light"),
            "logo/logo-dark.svg": lockup(v, "dark"),
            "logo/app-icon-round.svg": app_icon(v),
            "logo/icons.svg": icon_sheet(v),
            "application/app-start.svg": app_start(v),
            "application/readme-banner.svg": readme_banner(v),
            "application/business-card.svg": business_card(v),
            "application/social-avatar.svg": avatar(v),
        }
        for rel, content in pieces.items():
            p = d / rel
            p.write_text(content, encoding="utf-8")
            files.append(p)
    return files


def render_png(files: list[Path]) -> None:
    from playwright.sync_api import sync_playwright
    import re

    with sync_playwright() as pw:
        br = pw.chromium.launch(headless=True, args=["--mute-audio"])
        for p in files:
            text = p.read_text(encoding="utf-8")
            m = re.search(r'width="(\d+)" height="(\d+)"', text)
            w, h = int(m.group(1)), int(m.group(2))
            scale_factor = 1 if w >= 800 else 2
            page = br.new_page(viewport={"width": w, "height": h}, device_scale_factor=scale_factor)
            page.add_init_script("Element.prototype.requestPointerLock=function(){return Promise.resolve()};")
            page.set_content(f'<html><body style="margin:0;background:transparent">{text}</body></html>')
            page.screenshot(path=str(p.with_suffix(".png")), omit_background=True)
            page.close()
        br.close()


if __name__ == "__main__":
    done = build()
    print(f"{len(done)} SVG built")
    if "--svg-only" not in sys.argv:
        render_png(done)
        print(f"{len(done)} PNG rendered")
