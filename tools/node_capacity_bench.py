"""BYTE capacity micro-bench (task 6d03): the REAL Python node code (byte-mesh mesh/balance.py, notary.py, crypto.py)
as it runs on the devices. Single thread unless noted. Usage: python tools/node_capacity_bench.py BYTE_MESH_DIR [seconds] > out.json"""
import json
import os
import platform
import sys
import time

sys.path.insert(0, sys.argv[1])
SECS = float(sys.argv[2]) if len(sys.argv) > 2 else 2.0

from mesh import balance, notary  # noqa: E402
from mesh.balance import Ledger, create_genesis, receipt_id, commitment, sign_receipt, receipt_text  # noqa: E402
from mesh.crypto import SigningKey, verify  # noqa: E402

B = 100
out = {"python": sys.version.split()[0], "machine": platform.machine(), "system": platform.system(),
       "cpus": os.cpu_count(), "secs": SECS}


def rate(fn, n_max=10 ** 7):
    """calls per second over SECS (median of 3 slices)."""
    rs = []
    for _ in range(3):
        n, t0 = 0, time.perf_counter()
        while time.perf_counter() - t0 < SECS / 3 and n < n_max:
            fn(n)
            n += 1
        rs.append(n / (time.perf_counter() - t0))
    rs.sort()
    return round(rs[1], 1)



def _w(k):
    ks = [SigningKey() for _ in range(20)]
    pool = [sign_receipt(ks[i % 20], "n", "00" * 32, 100, i) for i in range(400)]
    n, t0 = 0, time.perf_counter()
    while time.perf_counter() - t0 < SECS:
        q = pool[n % 400]
        verify(q["from"], receipt_text(q), q["sig"])
        n += 1
    return n / (time.perf_counter() - t0)


def main():
    payers = [SigningKey() for _ in range(200)]
    notaries = [SigningKey() for _ in range(30)]
    recipient = SigningKey()
    g = create_genesis("BYTE-bench-6d03", [[k.id, 10 ** 12] for k in payers + notaries])
    net = g["network"]
    ep = notary.epoch_of(time.time())

    # 1) sign a receipt (payer side, what Ledger.pay does after the coverage check)
    def f_sign(i):
        sign_receipt(payers[i % 200], net, recipient.id, 100 * B, i)
    out["sign_receipt_per_s"] = rate(f_sign)

    # pre-signed receipts for the check benches
    POOL = [sign_receipt(payers[i % 200], net, recipient.id, 100 * B, i // 200) for i in range(4000)]
    out["receipt_json_bytes"] = len(json.dumps(POOL[0]))

    # 2) verify a receipt signature
    def f_verify(i):
        q = POOL[i % 4000]
        verify(q["from"], receipt_text(q), q["sig"])
    out["verify_receipt_per_s"] = rate(f_verify)

    # 3) full Ledger.pay (coverage + sign + record) on a payer ledger
    lp = Ledger(g, payers[0], bindings={})
    def f_pay(i):
        lp.pay(recipient.id, 1 * B)
    out["ledger_pay_per_s"] = rate(f_pay, 200000)

    # 4) confirmer vote: Ledger.vote_for = format+signature check, blocked, slot, coverage, record, sign the vote
    def committee_of(n):
        return notary.Committee(net, ep, {k.id: 1000 for k in notaries[:n]})

    ln = Ledger(g, notaries[0], bindings={})
    c1 = committee_of(1)
    ln.committee = lambda epoch=None: c1
    FRESH = [sign_receipt(payers[i % 200], net, recipient.id, 1 * B, i // 200) for i in range(60000)]
    def f_vote(i):
        if ln.vote_for(FRESH[i], notaries[0]) is None:
            raise RuntimeError("no vote")
    out["confirmer_vote_per_s"] = rate(f_vote, 60000)
    out["confirmer_ledger_receipts_after"] = len(ln.redeemed)

    # 5) recipient checks a certificate with n votes (n of n confirmers voted; threshold > 2/3)
    for n in (1, 3, 10, 30):
        com = committee_of(n)
        need = com.threshold
        certs = []
        for j in range(200):
            q = POOL[j]
            rid, cm = receipt_id(q), commitment(q)
            votes, w = [], 0
            for k in notaries[:n]:
                votes.append(notary.sign_vote(k, net, ep, rid, cm))
                w += 1000
                if w >= need:
                    break
            certs.append(notary.make_cert(q, "receipt", votes, com))
        assert all(certs)
        out[f"cert_votes_n{n}"] = len(certs[0]["votes"])
        out[f"cert_bytes_n{n}"] = len(json.dumps(certs[0]))
        out[f"check_cert_n{n}_per_s"] = rate(lambda i, c=certs, com=com: notary.check_cert(c[i % 200], com))

    # 6) recipient accepts a payment with a 3-vote certificate (format, signature, cert, record)
    com3 = committee_of(3)
    lr = Ledger(g, recipient, bindings={})
    lr.committee = lambda epoch=None: com3
    ACC = []
    for i in range(20000):
        q = FRESH[i]
        rid, cm = receipt_id(q), commitment(q)
        ACC.append((q, notary.make_cert(q, "receipt", [notary.sign_vote(k, net, ep, rid, cm) for k in notaries[:3]], com3)))
    def f_accept(i):
        q, c = ACC[i]
        lr.accept(q, False, cert=c)
    out["accept_with_cert3_per_s"] = rate(f_accept, 20000)

    # 7) save_ledger cost: the node writes the WHOLE ledger state as JSON after every payment (node.save_ledger)
    for n in (1000, 10000, 50000):
        lx = Ledger(g, notaries[1], bindings={})
        for q in FRESH[:n]:
            lx._record(q)
        t0 = time.perf_counter()
        s = json.dumps(lx.state())
        dt = time.perf_counter() - t0
        out[f"state_dump_ms_{n}"] = round(dt * 1000, 1)
        out[f"state_bytes_{n}"] = len(s)

    # 8) all cores: receipt verification in parallel processes (where multiprocessing works)
    try:
        import multiprocessing as mp
        cores = os.cpu_count() or 1
        with mp.Pool(cores) as p:
            out["verify_all_cores_per_s"] = round(sum(p.map(_w, range(cores))), 1)
    except Exception as e:  # noqa: BLE001
        out["verify_all_cores_per_s"] = f"n/a: {type(e).__name__}: {e}"[:120]
    print(json.dumps(out, indent=1))


if __name__ == "__main__":
    main()
