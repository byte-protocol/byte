"""Sound-link throughput for BYTE receipts, measured offline (no speaker, no microphone).

Encodes a receipt-sized payload with the acoustic modem (byte-routes), decodes it again in memory
(clean and with white noise) and reports airtime and effective bit rate per band and modem step.
Usage: python tools/sound_capacity.py OUT.json   (needs numpy, scipy; byte-routes next to this repo)
"""
import json
import os
import sys
import time

import numpy as np

sys.path.insert(0, os.environ.get("BYTE_ROUTES", os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "byte-routes")))
from routes.phone import acoustics, modem  # noqa: E402

SIZES = {"receipt_no_chip_216B": 216, "receipt_chip_344B": 344}
CASES = [("u19", "robust"), ("u19", "fast"), ("u17", "robust"), ("low", "robust")]
SNRS = [None, 20, 10]  # dB, None = clean


def noisy(x, snr, rng):
    if snr is None:
        return x
    p = np.mean(x ** 2)
    return x + rng.normal(0, np.sqrt(p / 10 ** (snr / 10)), len(x))


def main():
    rng = np.random.default_rng(1)
    out = []
    for size_name, n in SIZES.items():
        data = bytes(rng.integers(0, 256, n, dtype=np.uint8))
        for band, step in CASES:
            audio = acoustics.encode(data, band, step)
            secs = len(audio) / acoustics.RATE_A
            row = {"payload": size_name, "bytes": n, "band": band, "step": step,
                   "airtime_s": round(secs, 2), "receipts_per_min": round(60 / secs, 1),
                   "effective_bit_per_s": round(n * 8 / secs, 1), "decode": {}}
            for snr in SNRS:
                ok = 0
                tries = 5
                for _ in range(tries):
                    try:
                        ok += acoustics.decode(noisy(audio, snr, rng), band, step) == data
                    except Exception:
                        pass
                row["decode"]["clean" if snr is None else f"snr_{snr}dB"] = f"{ok}/{tries}"
            out.append(row)
            print(row, flush=True)
    json.dump({"note": "in-memory loopback, no air path; airtime includes preamble, pauses and frame overhead",
               "date": time.strftime("%Y-%m-%d"), "results": out}, open(sys.argv[1], "w"), indent=1)


main()
