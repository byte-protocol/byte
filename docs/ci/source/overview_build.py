"""Builds docs/ci/overview.html: the three CI variants side by side (light and dark)."""
from __future__ import annotations

from ci_build import CI, COLOR_NAMES, VARIANTS

RATIONALE = {
    "a-current": "Cyan to aqua, like light in a glass fiber and flowing water: data in motion, calm rather than glaring. "
                 "The deep blue carries trust, and the light aqua marks \"valid/arrived\".",
    "b-network": "Indigo stands for technology and reliability, mint for the pulse that travels through the network. "
                  "The gradient from blue to mint shows relaying from device to device.",
    "c-handover": "Petrol green like an oasis, sand like paper and desert (offline), apricot as a warm dot for the chip "
                   "that signs. Closest to the feel of cash in the hand.",
}


def _font_face(spec, fam):
    return (f"@font-face{{font-family:'{fam}';src:url('fonts/{spec[1].replace('[', '%5B').replace(']', '%5D')}') "
            f"format('truetype');font-weight:100 1000;font-display:block}}")


def column(vid, v):
    c = v["colors"]
    base = f"variants/{vid}"
    colors = "".join(
        f'<li><span class="sw" style="background:{hx}"></span><b>{COLOR_NAMES[k]}</b><code>{hx}</code></li>'
        for k, hx in c.items())
    t, b = v["title"][0], v["text"][0]
    return f"""
<section class="var" style="--h:{c['main']};--t:{c['deep']};--g:{c['glass']}">
  <header><h2>{v['name']}</h2><p>{v['idea']}</p></header>
  <div class="pair">
    <div class="panel light"><img src="{base}/logo/logo-light.svg" alt="Logo, light"></div>
    <div class="panel dark"><img src="{base}/logo/logo-dark.svg" alt="Logo, dark"></div>
  </div>
  <div class="row">
    <img class="icon-app" src="{base}/logo/app-icon-round.svg" alt="Round app icon">
    <img class="avatar" src="{base}/application/social-avatar.svg" alt="Social avatar">
  </div>
  <h3>Colors</h3><ul class="colors">{colors}</ul>
  <p class="why">{RATIONALE[vid]}</p>
  <h3>Typeface</h3>
  <div class="typeface">
    <p style="font-family:'{t}';font-weight:{v['title'][2]['wght']};font-size:30px;margin:0">{t}</p>
    <p style="font-family:'{b}';font-size:16px;margin:.3em 0 0">{b}: Balance that flows. Even offline, from device to device.</p>
    <small>Both under the SIL Open Font License 1.1 (Google Fonts)</small>
  </div>
  <h3>Icons</h3><img class="icons" src="{base}/logo/icons.svg" alt="Icons">
  <h3>Applications</h3>
  <div class="apps">
    <img class="phone" src="{base}/application/app-start.svg" alt="App start screen">
    <div class="app-right">
      <img src="{base}/application/readme-banner.svg" alt="README banner">
      <img src="{base}/application/business-card.svg" alt="Business card, front and back">
    </div>
  </div>
</section>"""


def build():
    faces = set()
    for v in VARIANTS.values():
        for spec in (v["title"], v["text"]):
            faces.add(_font_face(spec, spec[0]))
    spalten = "".join(column(vid, v) for vid, v in VARIANTS.items())
    html = f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>BYTE · Corporate Identity · 3 variants</title>
<style>
{''.join(sorted(faces))}
:root{{--bg:#F4F7F9;--fg:#132230;--card:rgba(255,255,255,.72);--line:rgba(19,34,48,.10);--muted:#5b6b78}}
@media (prefers-color-scheme:dark){{:root{{--bg:#0A141D;--fg:#E7EEF3;--card:rgba(255,255,255,.06);--line:rgba(255,255,255,.10);--muted:#93a4b1}}}}
*{{box-sizing:border-box}}
body{{margin:0;background:var(--bg);color:var(--fg);font:15px/1.5 'Inter',system-ui,sans-serif}}
.head{{padding:36px 40px 8px;display:flex;gap:28px;align-items:flex-end;flex-wrap:wrap}}
.head h1{{font:700 34px 'Manrope';margin:0}}
.head p{{margin:0;color:var(--muted);max-width:820px}}
.notice{{margin:18px 40px 0;padding:14px 18px;border-radius:18px;background:var(--card);border:1px solid var(--line);
  backdrop-filter:blur(12px);color:var(--fg);font-size:14px}}
.notice b{{color:#E0913A}}
.grid{{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:24px;padding:24px 40px 48px}}
@media (max-width:1300px){{.grid{{grid-template-columns:1fr}}}}
.var{{background:var(--card);border:1px solid var(--line);border-radius:32px;padding:26px;backdrop-filter:blur(16px);
  box-shadow:0 20px 50px -30px rgba(0,0,0,.35)}}
.var header h2{{margin:0;font:700 24px 'Manrope';display:flex;align-items:center;gap:10px}}
.var header h2::before{{content:"";width:14px;height:14px;border-radius:50%;background:var(--h)}}
.var header p{{margin:.3em 0 1em;color:var(--muted)}}
h3{{font:600 12px 'Inter';letter-spacing:.12em;text-transform:uppercase;color:var(--muted);margin:22px 0 10px}}
.pair{{display:grid;grid-template-columns:1fr 1fr;gap:10px}}
.panel{{border-radius:20px;padding:18px;display:flex;align-items:center;justify-content:center;height:110px}}
.panel img{{max-width:100%;max-height:70px}}
.panel.light{{background:#fff;border:1px solid var(--line)}}.panel.dark{{background:var(--t);border:1px solid rgba(255,255,255,.14)}}
.row{{display:flex;gap:14px;margin-top:12px;align-items:center}}
.icon-app{{width:96px;height:96px}}.avatar{{width:96px;height:96px;border-radius:50%}}
.colors{{list-style:none;padding:0;margin:0;display:grid;grid-template-columns:1fr 1fr;gap:6px 14px}}
.colors li{{display:flex;align-items:center;gap:8px;font-size:13px}}
.colors b{{font-weight:500;flex:1}}
.colors code{{font:12px ui-monospace,monospace;color:var(--muted)}}
.sw{{width:24px;height:24px;border-radius:50%;border:1px solid var(--line);flex:none}}
.why{{font-size:13px;color:var(--muted);margin:12px 0 0}}
.typeface small{{color:var(--muted)}}
.icons{{width:100%;background:var(--g);border-radius:20px;padding:8px}}
.apps{{display:grid;grid-template-columns:150px 1fr;gap:12px;align-items:start}}
.phone{{width:150px;filter:drop-shadow(0 12px 20px rgba(0,0,0,.25))}}
.app-right{{display:flex;flex-direction:column;gap:12px}}.app-right img{{width:100%}}
.foot{{padding:0 40px 40px;color:var(--muted);font-size:13px}}
</style></head><body>
<div class="head"><h1>BYTE · Corporate Identity</h1>
<p>Three gradations of the same direction: glassy, round, calm, with the motif of flowing data streams between points.
All graphics are original code (SVG); the typefaces are free for commercial use (SIL OFL 1.1).</p></div>
<div class="notice"><b>Trademark check (brief, not legal advice):</b> "BYTE" is a very common term.
The closest is Byte Federal (USA: bitcoin ATMs, BYTEWALLET, BYTECONNECT as a payment mark in class 36).
The word alone is therefore weakly protectable and prone to collisions in payments. The logomarks here
avoid familiar shapes (no "B" in a circle like Bitcoin, no note bars like ByteDance, no coin).
Before any public launch: search the trademark registers (EUIPO, WIPO, USPTO) and preferably file a word-and-figure mark or add a qualifier (e.g. "BYTE Network").</div>
<main class="grid">{spalten}</main>
<div class="foot">Source: docs/ci/source/ci_build.py · Style guide: docs/ci/STYLE-GUIDE.md</div>
</body></html>
"""
    ziel = CI / "overview.html"
    ziel.write_text(html, encoding="utf-8")
    return ziel


if __name__ == "__main__":
    print(build())
