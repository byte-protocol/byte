"""Three alternatives to the "Network" logomark (b-network): same colors and glass disc, but without the three-point triangle (too close to SHAREit).
Usage: python build_alternatives.py  -> writes SVG + PNG into this folder. Never overwrites b-network."""
import re
from pathlib import Path

HERE = Path(__file__).parent
HEAD = '''<svg xmlns="http://www.w3.org/2000/svg" width="132" height="136" viewBox="0 0 132 136"><defs>
  <linearGradient id="mkoerper" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#4A63E8"/><stop offset="1" stop-color="#4FE3B0"/></linearGradient>
  <radialGradient id="mglanz" cx="0.32" cy="0.18" r="0.75"><stop offset="0" stop-color="#fff" stop-opacity="0.55"/><stop offset="0.55" stop-color="#fff" stop-opacity="0.08"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient>
  <linearGradient id="mrand" x1="0" y1="0" x2="0.6" y2="1"><stop offset="0" stop-color="#fff" stop-opacity="0.85"/><stop offset="1" stop-color="#fff" stop-opacity="0.08"/></linearGradient>
  <filter id="mschatten" x="-30%" y="-30%" width="160%" height="170%"><feDropShadow dx="0" dy="5" stdDeviation="5" flood-color="#101633" flood-opacity="0.35"/></filter>
  <clipPath id="mclip"><circle cx="60" cy="60" r="50"/></clipPath></defs><g transform="translate(6,6)"><g>
  <circle cx="60" cy="60" r="50" fill="url(#mkoerper)" filter="url(#mschatten)"/>
  <g clip-path="url(#mclip)">
'''
FOOT = '''  </g>
  <circle cx="60" cy="60" r="50" fill="url(#mglanz)"/>
  <circle cx="60" cy="60" r="49.2" fill="none" stroke="url(#mrand)" stroke-width="1.6"/>
</g></g></svg>'''

def dot(x, y, inner="#5B7CFA", r=8):
    return f'<circle cx="{x}" cy="{y}" r="{r}" fill="#fff"/><circle cx="{x}" cy="{y}" r="{r*0.4:.1f}" fill="{inner}"/>'

# N1 "Open ring": a ring with a gap, two device dots at the ends, a mint pulse jumping across the gap.
N1 = '''    <path d="M84 36 A 30 30 0 1 0 84 84" fill="none" stroke="#fff" stroke-opacity="0.8" stroke-width="5" stroke-linecap="round"/>
    <path d="M84 36 A 30 30 0 0 1 90 60" fill="none" stroke="#4FE3B0" stroke-width="4.5" stroke-linecap="round" stroke-dasharray="2 9"/>
    <path d="M90 60 A 30 30 0 0 1 84 84" fill="none" stroke="#4FE3B0" stroke-width="4.5" stroke-linecap="round" stroke-dasharray="2 9"/>
    ''' + dot(84, 36) + dot(84, 84, "#4FE3B0")

# N2 "Bridge": two device circles left/right, an arched bridge between them and a central byte square (offline handover).
N2 = '''    <path d="M30 70 Q 60 30 90 70" fill="none" stroke="#fff" stroke-opacity="0.85" stroke-width="5" stroke-linecap="round"/>
    <path d="M30 70 Q 60 30 90 70" fill="none" stroke="#4FE3B0" stroke-width="4.5" stroke-linecap="round" stroke-dasharray="2 12"/>
    <rect x="49" y="41" width="22" height="22" rx="6" fill="#fff" transform="rotate(45 60 52)"/>
    <rect x="55" y="47" width="10" height="10" rx="3" fill="#5B7CFA" transform="rotate(45 60 52)"/>
    ''' + dot(30, 72) + dot(90, 72, "#4FE3B0")

# N3 "Four-mesh": four devices in a diamond around a mint core, cross links -> network, no triangle.
N3 = '''    <path d="M60 28 L92 60 L60 92 L28 60 Z" fill="none" stroke="#fff" stroke-opacity="0.55" stroke-width="3.5" stroke-linejoin="round"/>
    <path d="M60 28 L60 92 M28 60 L92 60" fill="none" stroke="#fff" stroke-opacity="0.85" stroke-width="3.5" stroke-linecap="round" stroke-dasharray="1 7"/>
    <circle cx="60" cy="60" r="9" fill="#4FE3B0" stroke="#fff" stroke-width="3"/>
    ''' + dot(60, 28, r=7) + dot(92, 60, "#4FE3B0", 7) + dot(60, 92, r=7) + dot(28, 60, "#4FE3B0", 7)

ALTS = {"network-alt1-open-ring": N1, "network-alt2-bridge": N2, "network-alt3-four-mesh": N3}
files = []
for name, content in ALTS.items():
    p = HERE / f"{name}.svg"
    p.write_text(HEAD + content + "\n" + FOOT, encoding="utf-8")
    files.append(p)

# Side-by-side: originalinal + 3 alternatives
original = (HERE.parent / "b-network" / "logo" / "logomark.svg").read_text(encoding="utf-8")
cells = [("Network (default)", original)] + [(n, p.read_text(encoding="utf-8")) for n, p in zip(ALTS, files)]
html = "".join(f'<div style="display:inline-block;text-align:center;margin:12px;font:14px sans-serif;color:#222">{s}<br>{n}</div>' for n, s in cells)
(HERE / "_comparison.html").write_text(f'<html><body style="margin:0;background:#fff;padding:10px">{html}</body></html>', encoding="utf-8")

from playwright.sync_api import sync_playwright
with sync_playwright() as pw:
    br = pw.chromium.launch(headless=True, args=["--mute-audio"])
    for p in files:
        s = br.new_page(viewport={"width": 132, "height": 136}, device_scale_factor=3)
        s.set_content(f'<html><body style="margin:0;background:transparent">{p.read_text(encoding="utf-8")}</body></html>')
        s.screenshot(path=str(p.with_suffix(".png")), omit_background=True); s.close()
    s = br.new_page(viewport={"width": 760, "height": 220})
    s.set_content((HERE / "_comparison.html").read_text(encoding="utf-8"))
    s.screenshot(path=str(HERE / "comparison.png")); s.close()
    br.close()
(HERE / "_comparison.html").unlink()
print("done", [d.name for d in files])
