"""BYTE overview picture: the flow of BYTE (top) and the technical core (bottom), as SVG + PNG.

Original code, task 456d (26.12.2026). Facts from byte-mesh mesh/reward.py, units.py, lottery.py, pricing.py,
contacts.py, notary.py, privacy.py, nameprice.py, fairnet.py (branch kasse-fed9, 0.128) and byte docs.
Design rules: glass, round, 3D touch, icons before text, little text, English, readable on a phone.
"""
import html
import sys
from pathlib import Path

W = 1080
FONT = "'Segoe UI', Inter, Roboto, 'Helvetica Neue', Arial, sans-serif"
INK = "#101633"
MUTED = "#4C5577"
BLUE = "#4A63E8"
MINT = "#4FE3B0"
NAVY = "#26357F"
GOLD = "#F2B84B"
GOLD2 = "#D98B1F"
BG = "#F7F8FC"
LINE = "#DDE2F7"


def esc(s):
    return html.escape(s, quote=True)


# ----------------------------------------------------------------------------- primitives
def text(x, y, s, size=26, weight=400, fill=INK, anchor="start", italic=False, op=1.0):
    st = " font-style='italic'" if italic else ""
    o = f" opacity='{op}'" if op < 1 else ""
    return (f"<text x='{x}' y='{y}' font-family=\"{FONT}\" font-size='{size}' font-weight='{weight}' "
            f"fill='{fill}' text-anchor='{anchor}'{st}{o}>{esc(s)}</text>\n")


def glass(x, y, w, h, r=30, tint="url(#gcard)", stroke="rgba(255,255,255,0.95)", shadow="url(#sh)"):
    """A glass card: shadow, gradient body, white rim, top highlight."""
    out = f"<g filter='{shadow}'><rect x='{x}' y='{y}' width='{w}' height='{h}' rx='{r}' fill='{tint}'/></g>\n"
    out += f"<rect x='{x+1}' y='{y+1}' width='{w-2}' height='{h-2}' rx='{r-1}' fill='none' stroke='{stroke}' stroke-width='2'/>\n"
    out += (f"<path d='M{x+r} {y+2} H{x+w-r} A{r-2} {r-2} 0 0 1 {x+w-2} {y+r} V{y+h*0.42} "
            f"Q{x+w/2} {y+h*0.30} {x+2} {y+h*0.42} V{y+r} A{r-2} {r-2} 0 0 1 {x+r} {y+2} Z' fill='url(#ghl)'/>\n")
    return out


def pill(x, y, w, h, fill, label, size=30, fg="#fff", weight=700):
    out = f"<g filter='url(#sh)'><rect x='{x}' y='{y}' width='{w}' height='{h}' rx='{h/2}' fill='{fill}'/></g>\n"
    out += f"<rect x='{x+2}' y='{y+2}' width='{w-4}' height='{h/2-2}' rx='{h/2-2}' fill='url(#gpill)'/>\n"
    out += text(x + w / 2, y + h / 2 + size * 0.36, label, size, weight, fg, "middle")
    return out


def arrow(path, color=BLUE, width=6, dashed=False, marker="url(#arwb)"):
    d = " stroke-dasharray='14 12'" if dashed else ""
    return (f"<path d='{path}' fill='none' stroke='{color}' stroke-width='{width}' stroke-linecap='round' "
            f"stroke-linejoin='round'{d} marker-end='{marker}'/>\n")


def badge(x, y, s, size=34, fill=BLUE, r=34):
    out = f"<g filter='url(#shb)'><circle cx='{x}' cy='{y}' r='{r}' fill='{fill}'/></g>\n"
    out += f"<ellipse cx='{x}' cy='{y-r*0.38}' rx='{r*0.62}' ry='{r*0.36}' fill='#fff' opacity='0.28'/>\n"
    out += text(x, y + size * 0.36, s, size, 800, "#fff", "middle")
    return out


# ----------------------------------------------------------------------------- icons (each drawn in a 100x100 box, origin top-left)
def icon(name, x, y, s=100):
    k = s / 100.0
    body = ICONS[name]()
    return f"<g transform='translate({x} {y}) scale({k})'>{body}</g>\n"


def i_coin():
    return ("<g filter='url(#sh)'><circle cx='50' cy='52' r='42' fill='url(#ggold)'/></g>"
            "<circle cx='50' cy='52' r='33' fill='none' stroke='#fff' stroke-opacity='0.55' stroke-width='3'/>"
            "<ellipse cx='40' cy='32' rx='20' ry='10' fill='#fff' opacity='0.35'/>"
            f"<text x='50' y='67' font-family=\"{FONT}\" font-size='42' font-weight='800' fill='#7A4A05' text-anchor='middle'>B</text>")


def i_chip():
    pins = "".join(f"<rect x='{18+i*14}' y='4' width='6' height='12' rx='3' fill='{NAVY}'/>"
                   f"<rect x='{18+i*14}' y='84' width='6' height='12' rx='3' fill='{NAVY}'/>"
                   f"<rect x='4' y='{18+i*14}' width='12' height='6' rx='3' fill='{NAVY}'/>"
                   f"<rect x='84' y='{18+i*14}' width='12' height='6' rx='3' fill='{NAVY}'/>" for i in range(5))
    return (pins + "<g filter='url(#sh)'><rect x='14' y='14' width='72' height='72' rx='16' fill='url(#gblue)'/></g>"
            "<rect x='30' y='30' width='40' height='40' rx='9' fill='none' stroke='#fff' stroke-width='4' stroke-opacity='0.9'/>"
            "<path d='M40 50h20M50 40v20' stroke='#fff' stroke-width='4' stroke-linecap='round'/>"
            "<path d='M24 24h52a0 0 0 0 1 0 0' stroke='#fff' stroke-opacity='0.5' stroke-width='3'/>")


def i_lock():
    return ("<path d='M30 46V34a20 20 0 0 1 40 0v12' fill='none' stroke='#26357F' stroke-width='9' stroke-linecap='round'/>"
            "<g filter='url(#sh)'><rect x='18' y='44' width='64' height='50' rx='14' fill='url(#gmint)'/></g>"
            "<rect x='22' y='47' width='56' height='18' rx='9' fill='#fff' opacity='0.3'/>"
            "<circle cx='50' cy='68' r='7' fill='#0E3A2B'/><rect x='47' y='70' width='6' height='13' rx='3' fill='#0E3A2B'/>")


def i_tag():
    return ("<g filter='url(#sh)'><path d='M12 18a8 8 0 0 1 8-8h30l40 40-40 40-40-40z' transform='translate(6 2)' fill='url(#gblue)'/></g>"
            "<circle cx='32' cy='28' r='7' fill='#fff'/>"
            "<path d='M22 16h22l34 34' stroke='#fff' stroke-opacity='0.45' stroke-width='3' fill='none'/>")


def i_person():
    return ("<g filter='url(#sh)'><circle cx='50' cy='32' r='20' fill='url(#gblue)'/>"
            "<path d='M14 92c0-22 16-34 36-34s36 12 36 34z' fill='url(#gblue)'/></g>"
            "<ellipse cx='44' cy='24' rx='9' ry='5' fill='#fff' opacity='0.4'/>")


def i_slider():
    return ("<rect x='8' y='44' width='84' height='14' rx='7' fill='#C9D0F2'/>"
            "<rect x='8' y='44' width='54' height='14' rx='7' fill='url(#gmintblue)'/>"
            "<g filter='url(#sh)'><circle cx='62' cy='51' r='18' fill='#fff'/></g>"
            "<circle cx='62' cy='51' r='8' fill='#4A63E8'/>"
            f"<text x='12' y='30' font-family=\"{FONT}\" font-size='17' font-weight='700' fill='#26357F'>0</text>"
            f"<text x='92' y='30' font-family=\"{FONT}\" font-size='17' font-weight='700' fill='#26357F' text-anchor='end'>500 %</text>")


def i_free():
    return ("<g filter='url(#sh)'><circle cx='50' cy='50' r='42' fill='url(#gmint)'/></g>"
            "<ellipse cx='40' cy='30' rx='20' ry='10' fill='#fff' opacity='0.35'/>"
            f"<text x='50' y='60' font-family=\"{FONT}\" font-size='26' font-weight='800' fill='#0E3A2B' text-anchor='middle'>FREE</text>")


def i_shield():
    return ("<g filter='url(#sh)'><path d='M50 6l36 14v28c0 22-16 38-36 46C30 86 14 70 14 48V20z' fill='url(#gblue)'/></g>"
            "<path d='M32 50l12 12 24-26' fill='none' stroke='#fff' stroke-width='8' stroke-linecap='round' stroke-linejoin='round'/>"
            "<path d='M50 12l28 11v6' stroke='#fff' stroke-opacity='0.45' stroke-width='3' fill='none'/>")


def i_key():
    return ("<g filter='url(#sh)'><circle cx='32' cy='36' r='24' fill='url(#ggold)'/></g>"
            "<circle cx='32' cy='36' r='9' fill='#7A4A05' opacity='0.85'/>"
            "<path d='M50 50l38 38M74 74l10-10M64 64l10-10' stroke='url(#ggold)' stroke-width='12' stroke-linecap='round' fill='none'/>"
            "<path d='M50 50l38 38M74 74l10-10M64 64l10-10' stroke='#D98B1F' stroke-width='12' stroke-linecap='round' fill='none'/>"
            "<ellipse cx='26' cy='26' rx='9' ry='5' fill='#fff' opacity='0.45'/>")


def i_link():
    return ("<g filter='url(#sh)'><rect x='6' y='36' width='50' height='28' rx='14' fill='none' stroke='url(#gblue)' stroke-width='11'/>"
            "<rect x='44' y='36' width='50' height='28' rx='14' fill='none' stroke='url(#gmint)' stroke-width='11'/></g>"
            "<path d='M20 40h22' stroke='#fff' stroke-opacity='0.5' stroke-width='3'/>")


def i_onion():
    return ("<g filter='url(#sh)'><circle cx='50' cy='52' r='42' fill='url(#gblue)'/></g>"
            "<circle cx='50' cy='52' r='29' fill='none' stroke='#fff' stroke-width='5' stroke-opacity='0.85'/>"
            "<circle cx='50' cy='52' r='16' fill='none' stroke='#fff' stroke-width='5' stroke-opacity='0.85'/>"
            "<circle cx='50' cy='52' r='5' fill='#fff'/>"
            "<ellipse cx='38' cy='30' rx='16' ry='8' fill='#fff' opacity='0.3'/>")


def i_ledger():
    return ("<g filter='url(#sh)'><rect x='16' y='8' width='68' height='84' rx='12' fill='url(#gnavy)'/></g>"
            "<rect x='16' y='8' width='14' height='84' rx='7' fill='#000' opacity='0.18'/>"
            "<path d='M40 30h32M40 46h32M40 62h22' stroke='#fff' stroke-width='5' stroke-linecap='round' stroke-opacity='0.9'/>"
            "<circle cx='68' cy='74' r='9' fill='url(#gmint)'/>"
            "<path d='M63 74l4 4 7-8' fill='none' stroke='#0E3A2B' stroke-width='3' stroke-linecap='round'/>")


def i_dice():
    return ("<g filter='url(#sh)'><rect x='12' y='12' width='76' height='76' rx='18' fill='#fff'/></g>"
            "<rect x='12' y='12' width='76' height='76' rx='18' fill='none' stroke='#C9D0F2' stroke-width='2'/>"
            "".join(f"<circle cx='{cx}' cy='{cy}' r='8' fill='{NAVY}'/>" for cx, cy in ((32, 32), (68, 32), (50, 50), (32, 68), (68, 68))))


def i_cert():
    return ("<g filter='url(#sh)'><rect x='18' y='8' width='64' height='84' rx='10' fill='#fff'/></g>"
            "<rect x='18' y='8' width='64' height='84' rx='10' fill='none' stroke='#C9D0F2' stroke-width='2'/>"
            "<path d='M30 28h40M30 42h40M30 56h24' stroke='#9AA3C7' stroke-width='5' stroke-linecap='round'/>"
            "<circle cx='64' cy='72' r='15' fill='url(#gmint)'/>"
            "<path d='M56 72l6 6 11-12' fill='none' stroke='#0E3A2B' stroke-width='4' stroke-linecap='round'/>")


def i_flag():
    return ("<path d='M24 94V10' stroke='#26357F' stroke-width='8' stroke-linecap='round'/>"
            "<g filter='url(#sh)'><path d='M28 14h50l-12 20 12 20H28z' fill='url(#ggold)'/></g>"
            "<path d='M34 20h36' stroke='#fff' stroke-opacity='0.5' stroke-width='3'/>")


def i_clock():
    return ("<g filter='url(#sh)'><circle cx='50' cy='50' r='44' fill='#fff'/></g>"
            "<circle cx='50' cy='50' r='44' fill='none' stroke='#C9D0F2' stroke-width='2'/>"
            "<circle cx='50' cy='50' r='36' fill='none' stroke='url(#gmintblue)' stroke-width='6' stroke-dasharray='38 188' "
            "transform='rotate(-90 50 50)' stroke-linecap='round'/>"
            "<path d='M50 50V26M50 50l17 10' stroke='#26357F' stroke-width='6' stroke-linecap='round'/>"
            "<circle cx='50' cy='50' r='5' fill='#26357F'/>")


def i_phone():
    return ("<g filter='url(#sh)'><rect x='26' y='4' width='48' height='92' rx='12' fill='url(#gnavy)'/></g>"
            "<rect x='31' y='14' width='38' height='68' rx='6' fill='url(#gscreen)'/>"
            "<rect x='42' y='7' width='16' height='4' rx='2' fill='#fff' opacity='0.5'/>")


def i_laptop():
    return ("<g filter='url(#sh)'><rect x='14' y='14' width='72' height='50' rx='8' fill='url(#gnavy)'/></g>"
            "<rect x='20' y='20' width='60' height='38' rx='4' fill='url(#gscreen)'/>"
            "<path d='M4 72h92a6 6 0 0 1-6 10H10a6 6 0 0 1-6-10z' fill='#9AA3C7'/>")


def i_pc():
    return ("<g filter='url(#sh)'><rect x='8' y='10' width='84' height='56' rx='8' fill='url(#gnavy)'/></g>"
            "<rect x='14' y='16' width='72' height='44' rx='4' fill='url(#gscreen)'/>"
            "<rect x='44' y='66' width='12' height='14' fill='#9AA3C7'/><rect x='28' y='80' width='44' height='8' rx='4' fill='#9AA3C7'/>")


def i_wifi():
    return ("<path d='M14 42a52 52 0 0 1 72 0' fill='none' stroke='#4A63E8' stroke-width='8' stroke-linecap='round'/>"
            "<path d='M27 58a34 34 0 0 1 46 0' fill='none' stroke='#4A63E8' stroke-width='8' stroke-linecap='round'/>"
            "<path d='M40 73a16 16 0 0 1 20 0' fill='none' stroke='#4A63E8' stroke-width='8' stroke-linecap='round'/>"
            "<circle cx='50' cy='86' r='7' fill='#4A63E8'/>")


def i_hotspot():
    return ("<path d='M20 30a40 40 0 0 1 60 0' fill='none' stroke='#4FE3B0' stroke-width='8' stroke-linecap='round'/>"
            "<path d='M32 44a22 22 0 0 1 36 0' fill='none' stroke='#4FE3B0' stroke-width='8' stroke-linecap='round'/>"
            "<circle cx='50' cy='58' r='9' fill='#26357F'/><path d='M50 66v28' stroke='#26357F' stroke-width='8' stroke-linecap='round'/>")


def i_bluetooth():
    return ("<path d='M30 30l40 36-20 18V16l20 18-40 36' fill='none' stroke='#4A63E8' stroke-width='8' stroke-linecap='round' stroke-linejoin='round'/>")


def i_internet():
    return ("<g filter='url(#sh)'><circle cx='50' cy='50' r='40' fill='url(#gblue)'/></g>"
            "<ellipse cx='50' cy='50' rx='18' ry='40' fill='none' stroke='#fff' stroke-width='3' stroke-opacity='0.8'/>"
            "<path d='M10 50h80M16 30h68M16 70h68' stroke='#fff' stroke-width='3' stroke-opacity='0.8'/>"
            "<ellipse cx='38' cy='26' rx='14' ry='7' fill='#fff' opacity='0.3'/>")


def i_tower():
    return ("<path d='M50 94V40' stroke='#26357F' stroke-width='8' stroke-linecap='round'/>"
            "<path d='M30 94h40' stroke='#26357F' stroke-width='8' stroke-linecap='round'/>"
            "<circle cx='50' cy='34' r='9' fill='#4FE3B0'/>"
            "<path d='M26 22a34 34 0 0 1 48 0M18 10a46 46 0 0 1 64 0' fill='none' stroke='#4A63E8' stroke-width='7' stroke-linecap='round'/>")


def i_sound():
    return ("<path d='M18 40h16l20-16v52L34 60H18z' fill='#26357F'/>"
            "<path d='M66 36a20 20 0 0 1 0 28M76 26a34 34 0 0 1 0 48' fill='none' stroke='#4FE3B0' stroke-width='7' stroke-linecap='round'/>")


def i_cable():
    return ("<path d='M14 50h24M62 50h24' stroke='#26357F' stroke-width='8' stroke-linecap='round'/>"
            "<rect x='34' y='34' width='32' height='32' rx='8' fill='url(#gblue)'/>")


def i_chat():
    return ("<g filter='url(#sh)'><path d='M12 20a12 12 0 0 1 12-12h52a12 12 0 0 1 12 12v34a12 12 0 0 1-12 12H40L20 84V66h-8z' fill='url(#gblue)'/></g>"
            "<circle cx='34' cy='37' r='5' fill='#fff'/><circle cx='50' cy='37' r='5' fill='#fff'/><circle cx='66' cy='37' r='5' fill='#fff'/>")


def i_name():
    return ("<g filter='url(#sh)'><rect x='8' y='24' width='84' height='52' rx='26' fill='url(#gmint)'/></g>"
            f"<text x='50' y='61' font-family=\"{FONT}\" font-size='34' font-weight='800' fill='#0E3A2B' text-anchor='middle'>@</text>")


def i_files():
    return ("<g filter='url(#sh)'><path d='M22 10h36l20 20v60H22z' fill='#fff'/></g>"
            "<path d='M22 10h36l20 20v60H22z' fill='none' stroke='#C9D0F2' stroke-width='2'/>"
            "<path d='M58 10v20h20' fill='none' stroke='#C9D0F2' stroke-width='2'/>"
            "<path d='M32 48h36M32 60h36M32 72h24' stroke='#4A63E8' stroke-width='5' stroke-linecap='round'/>")


def i_search():
    return ("<g filter='url(#sh)'><circle cx='42' cy='42' r='28' fill='#fff'/></g>"
            "<circle cx='42' cy='42' r='28' fill='none' stroke='#4A63E8' stroke-width='9'/>"
            "<path d='M64 64l24 24' stroke='#26357F' stroke-width='11' stroke-linecap='round'/>")


def i_live():
    return ("<g filter='url(#sh)'><circle cx='50' cy='50' r='40' fill='url(#gnavy)'/></g>"
            "<path d='M40 32l28 18-28 18z' fill='#fff'/>"
            "<circle cx='76' cy='24' r='9' fill='#FF5A6E'/>")


def i_program():
    return ("<g filter='url(#sh)'><rect x='10' y='14' width='80' height='72' rx='14' fill='url(#gnavy)'/></g>"
            "<path d='M34 38l-12 12 12 12M66 38l12 12-12 12M56 32l-12 36' fill='none' stroke='#4FE3B0' stroke-width='6' stroke-linecap='round' stroke-linejoin='round'/>")


ICONS = {n[2:]: f for n, f in list(globals().items()) if n.startswith("i_") and callable(f)}


# ----------------------------------------------------------------------------- defs
def defs():
    return f"""<defs>
<linearGradient id='gcard' x1='0' y1='0' x2='0.4' y2='1'><stop offset='0' stop-color='#fff' stop-opacity='0.96'/><stop offset='1' stop-color='#EEF1FF' stop-opacity='0.92'/></linearGradient>
<linearGradient id='ghl' x1='0' y1='0' x2='0' y2='1'><stop offset='0' stop-color='#fff' stop-opacity='0.9'/><stop offset='1' stop-color='#fff' stop-opacity='0'/></linearGradient>
<linearGradient id='gpill' x1='0' y1='0' x2='0' y2='1'><stop offset='0' stop-color='#fff' stop-opacity='0.45'/><stop offset='1' stop-color='#fff' stop-opacity='0'/></linearGradient>
<linearGradient id='gblue' x1='0' y1='0' x2='1' y2='1'><stop offset='0' stop-color='#6B86FF'/><stop offset='1' stop-color='#3448C9'/></linearGradient>
<linearGradient id='gnavy' x1='0' y1='0' x2='1' y2='1'><stop offset='0' stop-color='#3C4FA8'/><stop offset='1' stop-color='#171F4A'/></linearGradient>
<linearGradient id='gmint' x1='0' y1='0' x2='1' y2='1'><stop offset='0' stop-color='#8DF0CC'/><stop offset='1' stop-color='#2BBF8E'/></linearGradient>
<linearGradient id='ggold' x1='0' y1='0' x2='1' y2='1'><stop offset='0' stop-color='#FFD56E'/><stop offset='1' stop-color='#E08E12'/></linearGradient>
<linearGradient id='gmintblue' x1='0' y1='0' x2='1' y2='0'><stop offset='0' stop-color='#4A63E8'/><stop offset='1' stop-color='#4FE3B0'/></linearGradient>
<linearGradient id='gscreen' x1='0' y1='0' x2='1' y2='1'><stop offset='0' stop-color='#7FD9FF'/><stop offset='1' stop-color='#4A63E8'/></linearGradient>
<linearGradient id='gbg' x1='0' y1='0' x2='1' y2='1'><stop offset='0' stop-color='#F7F8FC'/><stop offset='0.5' stop-color='#EEF2FF'/><stop offset='1' stop-color='#E9FBF4'/></linearGradient>
<radialGradient id='gorb1' cx='0.5' cy='0.5' r='0.5'><stop offset='0' stop-color='#4A63E8' stop-opacity='0.22'/><stop offset='1' stop-color='#4A63E8' stop-opacity='0'/></radialGradient>
<radialGradient id='gorb2' cx='0.5' cy='0.5' r='0.5'><stop offset='0' stop-color='#4FE3B0' stop-opacity='0.26'/><stop offset='1' stop-color='#4FE3B0' stop-opacity='0'/></radialGradient>
<filter id='sh' x='-20%' y='-20%' width='140%' height='150%'><feDropShadow dx='0' dy='6' stdDeviation='7' flood-color='#101633' flood-opacity='0.18'/></filter>
<filter id='shb' x='-80%' y='-80%' width='260%' height='260%'><feDropShadow dx='0' dy='3' stdDeviation='3' flood-color='#101633' flood-opacity='0.16'/></filter>
<filter id='shs' x='-20%' y='-20%' width='140%' height='150%'><feDropShadow dx='0' dy='3' stdDeviation='4' flood-color='#101633' flood-opacity='0.14'/></filter>
<marker id='arw' viewBox='0 0 10 10' refX='8' refY='5' markerWidth='4' markerHeight='4' orient='auto-start-reverse'><path d='M0 0L10 5 0 10z' fill='context-stroke'/></marker>
<marker id='arwb' viewBox='0 0 10 10' refX='8' refY='5' markerWidth='4' markerHeight='4' orient='auto-start-reverse'><path d='M0 0L10 5 0 10z' fill='{BLUE}'/></marker>
<marker id='arwg' viewBox='0 0 10 10' refX='8' refY='5' markerWidth='4' markerHeight='4' orient='auto-start-reverse'><path d='M0 0L10 5 0 10z' fill='{GOLD2}'/></marker>
<marker id='arwm' viewBox='0 0 10 10' refX='8' refY='5' markerWidth='4' markerHeight='4' orient='auto-start-reverse'><path d='M0 0L10 5 0 10z' fill='#2BBF8E'/></marker>
</defs>
"""


def background(h):
    out = f"<rect width='{W}' height='{h}' rx='44' fill='url(#gbg)'/>\n"
    out += f"<circle cx='140' cy='{h*0.22}' r='260' fill='url(#gorb1)'/><circle cx='{W-120}' cy='{h*0.78}' r='300' fill='url(#gorb2)'/>\n"
    out += f"<rect x='1' y='1' width='{W-2}' height='{h-2}' rx='43' fill='none' stroke='{LINE}' stroke-width='2'/>\n"
    return out


def card(x, y, w, h, icon_name, title, lines, title_size=32, line_size=24, icon_size=96, accent=None):
    out = glass(x, y, w, h)
    ix, iy = x + 26, y + (h - icon_size) / 2
    out += icon(icon_name, ix, iy, icon_size)
    tx = x + 26 + icon_size + 22
    n = len(lines)
    block = title_size + 10 + n * (line_size + 8)
    ty = y + (h - block) / 2 + title_size * 0.85
    out += text(tx, ty, title, title_size, 700, INK)
    yy = ty + 14
    for ln in lines:
        yy += line_size + 8
        bold = ln.startswith("*")
        s = ln[1:] if bold else ln
        out += text(tx, yy, s, line_size, 700 if bold else 400, accent if (bold and accent) else (INK if bold else MUTED))
    return out


def card_top(x, y, w, h, icon_name, title, lines, title_size=32, line_size=22, icon_size=84, accent=NAVY):
    """Icon centred on top, centred text below: for the narrow two-column cards."""
    out = glass(x, y, w, h)
    cx = x + w / 2
    out += icon(icon_name, cx - icon_size / 2, y + 22, icon_size)
    ty = y + 22 + icon_size + 40
    out += text(cx, ty, title, title_size, 800, INK, "middle")
    yy = ty + 10
    for ln in lines:
        yy += line_size + 9
        bold = ln.startswith("*")
        s = ln[1:] if bold else ln
        out += text(cx, yy, s, line_size, 700 if bold else 400, accent if bold else MUTED, "middle")
    return out


# ----------------------------------------------------------------------------- panel A: how BYTE flows
def panel_flow(oy=0, standalone=True):
    o = ""
    y = oy
    o += text(W / 2, y + 78, "BYTE · how it flows", 46, 800, INK, "middle")
    o += text(W / 2, y + 120, "issued like Bitcoin, spent like data · the same rule on every device, nobody holds a key to it", 22, 400, MUTED, "middle")

    # fees card (left) -> round reward (right)
    fx, fy, fw, fh = 40, y + 160, 330, 320
    o += glass(fx, fy, fw, fh)
    o += icon("tag", fx + fw / 2 - 42, fy + 22, 84)
    o += text(fx + fw / 2, fy + 150, "Fees", 32, 800, INK, "middle")
    for i, s_ in enumerate(["chosen name · network fees", "a random name is free", "→ join the next round's reward", "cap untouched: no new coins"]):
        o += text(fx + fw / 2, fy + 190 + i * 31, s_, 21, 700 if i == 2 else 400, NAVY if i == 2 else MUTED, "middle")

    mx, my, mw, mh = 400, y + 160, 640, 320
    o += glass(mx, my, mw, mh)
    o += icon("coin", mx + 30, my + 44, 124)
    sx, sy = mx + 40, my + 296
    path = f"M{sx} {sy-100*0.9} H{sx+30} V{sy-50*0.9} H{sx+60} V{sy-25*0.9} H{sx+76} V{sy-3*0.9} H{sx+124}"   # halving 32/16/8 EB then 1 EB for ever (tasks 2b49 + 8990)
    o += f"<path d='M{sx} {sy} H{sx+124}' stroke='{LINE}' stroke-width='2'/>\n"
    o += f"<path d='{path}' fill='none' stroke='url(#gmintblue)' stroke-width='5' stroke-linejoin='round'/>\n"
    o += text(sx + 62, sy + 22, "halving", 16, 600, MUTED, "middle")
    tx = mx + 186
    o += text(tx, my + 60, "Round reward", 36, 800, INK)
    o += text(tx, my + 90, "the only way new BYTE come to be", 20, 400, MUTED)
    rows = [("32 EB", "a round, then 16, 8, then 1"),
            ("17 months", "to exactly 1 YB, rounds of 1000 s"),
            ("1 EB", "a round for ever, no cap"),
            ("from 0", "circulation starts at zero"),
            ("1 BYTE", "= 10⁸ units, 8 decimals")]
    for i, (a, b) in enumerate(rows):
        yy = my + 134 + i * 36
        o += text(tx, yy, a, 24, 800, NAVY)
        o += text(tx + 152, yy, b, 21, 400, MUTED)
    o += arrow(f"M{fx+fw} {fy+fh/2} H{mx-10}", GOLD2, 7, marker="url(#arwg)")

    # split 80 / 20
    rx, ry, rw, rh = 40, y + 600, 490, 300
    sx2, sy2, sw, sh2 = 550, y + 600, 490, 300
    xa, xe, ym = mx + 90, rx + rw / 2, my + mh + 62
    o += arrow(f"M{xa} {my+mh} V{ym-22} Q{xa} {ym} {xa-22} {ym} H{xe+22} Q{xe} {ym} {xe} {ym+22} V{ry-8}", BLUE, 8, marker="url(#arwb)")
    xb = sx2 + sw / 2
    o += arrow(f"M{xb} {my+mh} V{ry-8}", "#2BBF8E", 8, marker="url(#arwm)")
    o += pill((xa + xe) / 2 - 70, ym - 27, 140, 54, "url(#gblue)", "80 %", 32)
    o += pill(xb - 70, ym - 27, 140, 54, "url(#gmint)", "20 %", 32, "#0E3A2B")

    o += card_top(rx, ry, rw, rh, "chip", "Relays", [
        "*verified chip = one place, one lot",
        "every place: one free lot a round",
        "drawn paid traffic counts on top",
        "no chip: relay fees only, no reward"])
    o += card_top(sx2, sy2, sw, sh2, "lock", "Stakers", [
        "*share by stake · stake 0 allowed",
        "confirmers certify payments + rounds",
        "unlock after 21 days",
        "a double vote loses the stake"])

    # row 3
    ux, uy, uw, uh = 40, y + 960, 490, 300
    cx, cy, cw, ch = 550, y + 960, 490, 300
    o += card_top(ux, uy, uw, uh, "slider", "You pay relays per byte", [
        "*browsing · files · chat · calls",
        "0 % free · 100 % = 1 BYTE per byte",
        "each relay sets its wage, up to 500 %",
        "direct link free · gateway never free"], icon_size=96)
    o += card_top(cx, cy, cw, ch, "free", "Free control channel", [
        "*payments · receipts · ledger sync",
        "offers · round certificates · names",
        "always free, never counted per byte",
        "relays earn it back via the round reward"])
    o += arrow(f"M{ux+uw*0.5} {uy} V{ry+rh+12}", GOLD2, 7, marker="url(#arwg)")
    o += text(ux + uw * 0.5 + 14, uy - 24, "relay fees", 20, 700, GOLD2)
    o += arrow(f"M{cx+cw-40} {cy} C{cx+cw+40} {cy-60} {W-16} {sy2+120} {W-16} {my+mh+140} S{mx+mw+10} {my+mh+30} {mx+mw-40} {my+mh+12}",
               "#2BBF8E", 6, dashed=True, marker="url(#arwm)")
    o += text(cx + cw - 70, cy - 24, "paid indirectly: the round reward ↑", 19, 700, "#1E9C70", "end")

    # row 4
    px, py, pw, ph = 40, y + 1320, 490, 270
    nx, ny, nw, nh = 550, y + 1320, 490, 270
    o += card_top(px, py, pw, ph, "person", "Contact request", [
        "*a stranger pays the person asked",
        "receiver sets the price · default 10 MB",
        "kept even if declined · friends free"])
    o += card_top(nx, ny, nw, nh, "shield", "No special cases", [
        "*no premine · no founder share",
        "no sale · no airdrop · no faucet",
        "no caps · no special accounts · no keys"])
    return o, y + 1320 + 270 + 50


# ----------------------------------------------------------------------------- panel B: the core
def panel_core(oy=0):
    o = ""
    y = oy
    o += text(W / 2, y + 78, "BYTE · how the network works", 46, 800, INK, "middle")
    o += text(W / 2, y + 120, "a node on every device · four core layers · services above · rounds signed by chip places", 23, 400, MUTED, "middle")

    # services bar
    sx, sy, sw, sh = 40, y + 160, 1000, 170
    o += glass(sx, sy, sw, sh)
    o += text(sx + sw / 2, sy + 34, "Services above the core · never needed to pay", 21, 700, MUTED, "middle")
    svc = [("chat", "Chat & calls"), ("name", "Names .byte / @name"), ("files", "Hosting & files"),
           ("search", "ByteSearch"), ("live", "Live channels"), ("program", "Programs")]
    gap = sw / len(svc)
    for i, (ic, lab) in enumerate(svc):
        cx = sx + gap * i + gap / 2
        o += icon(ic, cx - 36, sy + 48, 72)
        o += text(cx, sy + 150, lab, 19, 600, INK, "middle")

    # layers stack (left) 4 -> 1
    lx, ly, lw, lh, gap_y = 40, y + 370, 590, 150, 16
    layers = [
        ("4", "ledger", "Ledger · the BYTE", ["signed numbered receipts are the money",
                                                 "coverage · fraud proofs · stake · rounds"], "url(#gnavy)"),
        ("3", "onion", "Relay + price", ["onion over 3 relays, drawn at random",
                                           "one rule: bytes × wage per hop"], "url(#gblue)"),
        ("2", "link", "Link", ["encrypted neighbour connection",
                                "free control channel · ways are drivers"], "url(#gmintblue)"),
        ("1", "key", "Keys", ["24 words = account = identity",
                              "device key = certificate · anonymous name"], "url(#ggold)"),
    ]
    for i, (num, ic, title, lines, grad) in enumerate(layers):
        yy = ly + i * (lh + gap_y)
        o += glass(lx, yy, lw, lh, r=34)
        o += f"<rect x='{lx+6}' y='{yy+6}' width='12' height='{lh-12}' rx='6' fill='{grad}'/>\n"
        o += badge(lx + 58, yy + lh / 2, num, 30, NAVY if num != "1" else GOLD2, 28)
        o += icon(ic, lx + 100, yy + lh / 2 - 40, 80)
        o += text(lx + 196, yy + 58, title, 30, 800, INK)
        o += text(lx + 196, yy + 92, lines[0], 19, 400, MUTED)
        o += text(lx + 196, yy + 120, lines[1], 19, 400, MUTED)
    stack_bottom = ly + 4 * (lh + gap_y) - gap_y
    o += text(lx + lw / 2, stack_bottom + 36, "the core: one spec, one wire format · a layer uses only layers below it", 19, 600, MUTED, "middle")

    # rounds card (right)
    rx, ry, rw, rh = 660, y + 370, 380, stack_bottom - ly
    o += glass(rx, ry, rw, rh)
    o += text(rx + rw / 2, ry + 46, "Every 1000 seconds", 30, 800, INK, "middle")
    o += text(rx + rw / 2, ry + 76, "one round, one block", 20, 400, MUTED, "middle")
    ccx, ccy, cr = rx + rw / 2, ry + 232, 104
    o += f"<circle cx='{ccx}' cy='{ccy}' r='{cr}' fill='none' stroke='url(#gmintblue)' stroke-width='10' stroke-dasharray='140 23' stroke-linecap='round' opacity='0.9'/>\n"
    o += icon("clock", ccx - 40, ccy - 40, 80)
    steps = [("dice", (ccx, ccy - cr)), ("onion", (ccx + cr, ccy)), ("cert", (ccx, ccy + cr)), ("flag", (ccx - cr, ccy))]
    for n, (ic, (px, py)) in enumerate(steps, 1):
        o += f"<g filter='url(#sh)'><circle cx='{px}' cy='{py}' r='32' fill='#fff'/></g>\n"
        o += icon(ic, px - 22, py - 22, 44)
        o += badge(px + 24, py - 24, str(n), 16, NAVY, 14)
    legend = ["chip places commit + reveal", "the seed draws the lots", "certified by ⅔ of the chip places", "checkpoint · new devices start here"]
    for n, s_ in enumerate(legend, 1):
        yy = ccy + cr + 84 + (n - 1) * 36
        o += badge(rx + 44, yy - 7, str(n), 16, NAVY, 14)
        o += text(rx + 70, yy, s_, 19, 600, INK)
    o += text(rx + rw / 2, ry + rh - 54, "nothing is minted without the certificate", 17, 400, MUTED, "middle")
    o += text(rx + rw / 2, ry + rh - 28, "every device derives the same receipts", 17, 400, MUTED, "middle")

    # devices and ways (bottom)
    dx, dy, dw, dh = 40, stack_bottom + 70, 1000, 330
    o += glass(dx, dy, dw, dh)
    o += text(dx + 30, dy + 46, "A node on every device", 30, 800, INK)
    o += text(dx + 30, dy + 78, "devices find each other over whatever way is there; a hotspot device is a relay too", 19, 400, MUTED)
    devs = [("phone", 110), ("laptop", 300), ("pc", 490), ("phone", 680)]
    for ic, px in devs:
        o += icon(ic, dx + px - 44, dy + 110, 88)
    # way icons between devices
    ways = [("wifi", 205, "Wi-Fi"), ("hotspot", 395, "hotspot"), ("bluetooth", 585, "Bluetooth")]
    for ic, px, lab in ways:
        o += f"<path d='M{dx+px-70} {dy+154} H{dx+px+70}' stroke='{LINE}' stroke-width='6' stroke-linecap='round'/>\n"
        o += f"<circle cx='{dx+px}' cy='{dy+154}' r='34' fill='#fff' filter='url(#shs)'/>\n"
        o += icon(ic, dx + px - 22, dy + 132, 44)
        o += text(dx + px, dy + 220, lab, 18, 600, INK, "middle")
    # internet / dial-in point and gateway
    o += f"<path d='M{dx+724} {dy+154} H{dx+800}' stroke='{LINE}' stroke-width='6' stroke-linecap='round'/>\n"
    o += f"<circle cx='{dx+800}' cy='{dy+154}' r='34' fill='#fff' filter='url(#shs)'/>\n"
    o += icon("tower", dx + 778, dy + 132, 44)
    o += text(dx + 800, dy + 220, "internet · dial-in point", 18, 600, INK, "middle")
    o += arrow(f"M{dx+840} {dy+154} H{dx+900}", BLUE, 6, marker="url(#arwb)")
    o += icon("internet", dx + 904, dy + 110, 88)
    o += text(dx + 948, dy + 220, "Gateway", 18, 700, INK, "middle")
    o += text(dx + 948, dy + 242, "exit to the internet", 16, 400, MUTED, "middle")
    # more ways
    o += text(dx + 30, dy + 290, "more ways: sound · cable · USB stick · phone call · SMS · ESP32   ·   relays and gateways are the same price rule",
              17, 400, MUTED)
    return o, dy + dh + 50


def svg(body, h):
    return (f"<svg xmlns='http://www.w3.org/2000/svg' width='{W}' height='{h}' viewBox='0 0 {W} {h}' role='img' "
            f"aria-label='BYTE overview: how BYTE flows and how the network works'>\n{defs()}{background(h)}{body}</svg>\n")


def build(outdir: Path):
    outdir.mkdir(parents=True, exist_ok=True)
    a, ha = panel_flow(0)
    b, hb = panel_core(0)
    (outdir / "byte-overview-flow.svg").write_text(svg(a, ha), encoding="utf-8")
    (outdir / "byte-overview-core.svg").write_text(svg(b, hb), encoding="utf-8")
    a2, ha2 = panel_flow(0)
    b2, hb2 = panel_core(ha2 - 20)
    sep = f"<path d='M120 {ha2-10} H{W-120}' stroke='{LINE}' stroke-width='3' stroke-linecap='round'/>\n"
    (outdir / "byte-overview.svg").write_text(svg(a2 + sep + b2, hb2), encoding="utf-8")
    return [outdir / n for n in ("byte-overview.svg", "byte-overview-flow.svg", "byte-overview-core.svg")]


def to_png(paths, scale=2):
    import re
    from playwright.sync_api import sync_playwright
    with sync_playwright() as pw:
        br = pw.chromium.launch(headless=True, args=["--mute-audio"])
        for p in paths:
            s = p.read_text(encoding="utf-8")
            w = int(re.search(r"width='(\d+)'", s).group(1)); h = int(re.search(r"height='(\d+)'", s).group(1))
            page = br.new_page(viewport={"width": w, "height": h}, device_scale_factor=scale)
            page.goto(p.resolve().as_uri())
            page.wait_for_timeout(500)
            page.screenshot(path=str(p.with_suffix(".png")))
            page.close()
        br.close()


if __name__ == "__main__":
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(".")
    files = build(out)
    to_png(files)
    for f in files:
        print(f, f.stat().st_size, f.with_suffix(".png").stat().st_size)
