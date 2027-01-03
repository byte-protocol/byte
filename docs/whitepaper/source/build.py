"""Builds all whitepaper figures (SVG + PNG preview) into docs/whitepaper/img.

    python build.py            # everything
    python build.py 03 07      # only these figure numbers
    python build.py --svg-only
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import lib  # noqa: E402
import figs_a  # noqa: E402
import figs_b  # noqa: E402

IMG = Path(__file__).resolve().parents[1] / "img"

FIGS = [
    ("01-join", figs_a.f01_join), ("02-what-is-byte", figs_a.f02_what), ("03-spread", figs_a.f03_spread),
    ("04-stairwell", figs_a.f04_note), ("05-growth", figs_a.f05_growth), ("06-send-receive", figs_a.f06_send),
    ("07-offline", figs_a.f07_offline), ("08-relay", figs_a.f08_relay),
]
FIGS += figs_b.FIGS


def main():
    only = [a for a in sys.argv[1:] if a[0].isdigit()]
    files = []
    IMG.mkdir(parents=True, exist_ok=True)
    for name, fn in FIGS:
        if only and name[:2] not in only:
            continue
        w, h, content, dark = fn()
        p = IMG / f"{name}.svg"
        p.write_text(lib.svg(w, h, content, dark), encoding="utf-8")
        files.append(p)
    print(f"{len(files)} SVG built")
    if "--svg-only" in sys.argv:
        return
    from playwright.sync_api import sync_playwright

    with sync_playwright() as pw:
        br = pw.chromium.launch(headless=True, args=["--mute-audio"])
        for p in files:
            text = p.read_text(encoding="utf-8")
            m = re.search(r'width="(\d+)" height="(\d+)"', text)
            w, h = int(m.group(1)), int(m.group(2))
            page = br.new_page(viewport={"width": w, "height": h}, device_scale_factor=1)
            page.add_init_script("Element.prototype.requestPointerLock=function(){return Promise.resolve()};")
            page.set_content(f'<html><body style="margin:0;background:#fff">{text}</body></html>')
            page.screenshot(path=str(p.with_suffix(".png")))
            page.close()
        br.close()
    print(f"{len(files)} PNG rendered")


if __name__ == "__main__":
    main()
