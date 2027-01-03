"""Builds the round BYTE symbol (ring with the mesh inside, like the app icon: docs/ci/variants/b-network/logo/logomark.svg)
as a 40x40 1-bit image for the OLED. Usage: python build_logo.py ../src/logo.bin [preview.png]"""
import sys
from PIL import Image, ImageDraw

S = 16                       # oversampling
N = 40                       # image size in pixels (blue area is 47 rows high)
K = N / 100.0 * S            # SVG units (circle r=50 around 60,60) -> oversampled pixels
CX = CY = 60

def bez(p0, c, p1, n=80):
    return [((1-t)**2*p0[0] + 2*(1-t)*t*c[0] + t*t*p1[0], (1-t)**2*p0[1] + 2*(1-t)*t*c[1] + t*t*p1[1])
            for t in (i / n for i in range(n + 1))]

def px(p): return ((p[0] - (CX - 50)) * K, (p[1] - (CY - 50)) * K)

A, B, C = (34, 46), (88, 42), (62, 88)
arcs = [(A, (60, 26), B, 6.5), (B, (90, 72), C, 6.0), (C, (34, 76), A, 5.0)]

img = Image.new("L", (N * S, N * S), 0)
d = ImageDraw.Draw(img)
# ring, 2 px wide
d.ellipse((0, 0, N * S - 1, N * S - 1), outline=255, width=int(1.6 * S))
for p0, c, p1, w in arcs:
    pts = [px(q) for q in bez(p0, c, p1)]
    d.line(pts, fill=255, width=int(w * K), joint="curve")
    for q in (pts[0], pts[-1]):
        r = w * K / 2
        d.ellipse((q[0]-r, q[1]-r, q[0]+r, q[1]+r), fill=255)
for p in (A, B, C):
    x, y = px(p); r = 9.5 * K; r2 = 3.6 * K
    d.ellipse((x-r, y-r, x+r, y+r), fill=255)
    d.ellipse((x-r2, y-r2, x+r2, y+r2), fill=0)

img = img.resize((N, N), Image.LANCZOS).point(lambda v: 255 if v >= 120 else 0, mode="1")
raw = bytearray()
for y in range(N):
    for xb in range(N // 8):
        b = 0
        for k in range(8):
            if img.getpixel((xb * 8 + k, y)): b |= 0x80 >> k
        raw.append(b)
open(sys.argv[1], "wb").write(bytes(raw))
print(f"{N}x{N} px, {len(raw)} bytes")
if len(sys.argv) > 2:
    img.convert("L").resize((N * 8, N * 8), Image.NEAREST).save(sys.argv[2])
