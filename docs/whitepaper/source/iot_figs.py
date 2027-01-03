"""Builds the two IoT figures (SVG + PNG) into docs/whitepaper/img.

    python iot_figs.py            # SVG + PNG
    python iot_figs.py --svg-only
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import lib  # noqa: E402
from lib import txt, para, glass, card, arrow, pill_auto, header, SURFACE, GRAY, INK, MINT, MAIN, BOLD  # noqa: E402

IMG = Path(__file__).resolve().parents[1] / "img"

STAGE = {
    "working": ("working", "#D9FBEF", "#0B6B4D"),
    "dev": ("in development", "#FFF1CF", "#7A5200"),
    "planned": ("planned", "#E6E9FB", SURFACE),
}


def stage(kind, cx, y):
    label, fill, color = STAGE[kind]
    return pill_auto(cx, y, label, fill, color, 15, 28, BOLD, pad=13)


def note(text, x, y, w, size=16, color=GRAY, anchor="middle"):
    p, _ = para(text, x, y, w, size, color, anchor)
    return p


def f_chip_flow():
    W, H = 1200, 640
    s = header("Chips spend, small devices report",
               "Sensor or ESP32 -> phone with security chip -> BYTE network")
    # three actors
    s += glass(190, 300, 70, "esp", "gi") + txt("Sensor / ESP32", 190, 405, 22, INK, "middle", BOLD)
    s += note("no security chip: can collect, show and forward, cannot sign", 190, 436, 250)
    s += glass(600, 300, 70, "phone", "gi") + glass(600, 250, 24, "chip", "gk", shadow=False)
    s += txt("Phone with a chip", 600, 405, 22, INK, "middle", BOLD)
    s += note("the chip debits and signs in one step and never lets the key out", 600, 436, 270)
    s += glass(1010, 300, 70, "globe", "gi") + txt("BYTE network", 1010, 405, 22, INK, "middle", BOLD)
    s += note("LAN / Wi-Fi, sound, relays; receipts are checked on arrival", 1010, 436, 250)
    # arrows
    s += arrow(280, 300, 500, 300, MAIN, 6)
    s += txt("reading + payment request", 390, 270, 17, SURFACE, "middle", BOLD)
    s += arrow(700, 300, 920, 300, MINT, 6)
    s += txt("signed receipt", 810, 270, 17, SURFACE, "middle", BOLD)
    # status of each part
    s += stage("dev", 390, 320) + txt("USB serial only", 390, 372, 15, GRAY, "middle")
    s += stage("working", 810, 320) + txt("LAN: PC to Ultrabook", 810, 372, 15, GRAY, "middle")
    s += stage("working", 190, 520)
    s += txt("collector firmware: 15 of 15 checks on the board", 190, 566, 14.5, GRAY, "middle")
    s += stage("planned", 600, 520)
    s += txt("real chip: today the vault is software", 600, 566, 14.5, GRAY, "middle")
    s += stage("working", 1010, 520)
    s += txt("receipt checks in the simulation", 1010, 566, 14.5, GRAY, "middle")
    return W, H, s, False


def f_collect_later():
    W, H = 1200, 720
    s = header("Collect offline now, hand in later",
               "The collector keeps receipts safe for its owner. Only the owner's vault turns them into balance.")
    # lane 1
    s += txt("1  Offline: someone pays at the device", 60, 190, 22, INK, "start", BOLD)
    s += glass(170, 300, 56, "phone", "gi") + glass(170, 262, 20, "chip", "gk", shadow=False)
    s += txt("Customer phone", 170, 385, 19, INK, "middle", BOLD)
    s += glass(600, 300, 62, "router", "gi") + txt("Collector", 600, 395, 21, INK, "middle", BOLD)
    s += note("checks signature, network, owner, repeats; stores up to 8 receipts", 600, 424, 300)
    s += arrow(240, 300, 520, 300, MINT, 6)
    s += txt("signed receipt", 380, 276, 17, SURFACE, "middle", BOLD)
    s += glass(1000, 300, 56, "x", "gi") + txt("Spend", 1000, 385, 19, INK, "middle", BOLD)
    s += note("a collector cannot spend: the call is refused", 1000, 414, 220)
    s += stage("dev", 380, 330) + txt("USB serial only today", 380, 378, 15, GRAY, "middle") + stage("working", 600, 470) + stage("working", 1000, 460)
    # divider
    s += '<path d="M60 560 L1140 560" stroke="#DDE2F7" stroke-width="2" stroke-dasharray="6 10"/>'
    s += txt("2  Later: the owner collects", 60, 596, 22, INK, "start", BOLD)
    s += glass(280, 640, 34, "router", "gi", shadow=False) + txt("Collector", 280, 702, 16, GRAY, "middle")
    s += arrow(320, 640, 520, 640, MAIN, 5)
    s += txt("hand in", 420, 624, 16, SURFACE, "middle", BOLD)
    s += glass(580, 640, 34, "phone", "gi", shadow=False) + glass(580, 618, 12, "chip", "gk", shadow=False)
    s += txt("Owner's vault", 580, 702, 16, GRAY, "middle")
    s += arrow(620, 640, 820, 640, MINT, 5)
    s += txt("credited, once", 720, 624, 16, SURFACE, "middle", BOLD)
    s += stage("working", 940, 626) + txt("vault is software today", 940, 676, 14.5, GRAY, "middle")
    return W, H + 40, s, False


FIGS = [("iot-1-chip-flow", f_chip_flow), ("iot-2-collect-later", f_collect_later)]


def main():
    IMG.mkdir(parents=True, exist_ok=True)
    files = []
    for name, fn in FIGS:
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
