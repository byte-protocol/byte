"""State dump with certificates (task 6d03): what node.save_ledger writes after every new gossiped receipt. Usage: python tools/ledger_save_bench.py BYTE_MESH_DIR"""
import json, sys, time
sys.path.insert(0, sys.argv[1])
from mesh import notary
from mesh.balance import Ledger, create_genesis, receipt_id, commitment, sign_receipt
from mesh.crypto import SigningKey
payers = [SigningKey() for _ in range(50)]
nots = [SigningKey() for _ in range(3)]
g = create_genesis("BYTE-dump-6d03", [[k.id, 10 ** 12] for k in payers])
ep = notary.epoch_of(time.time())
com = notary.Committee(g["network"], ep, {k.id: 1000 for k in nots})
out = {}
L = Ledger(g, SigningKey(), bindings={})
done = 0
for n in (1000, 5000, 10000):
    while done < n:
        q = sign_receipt(payers[done % 50], g["network"], payers[(done + 1) % 50].id, 100, done // 50)
        rid, cm = receipt_id(q), commitment(q)
        L._record(q)
        L._keep_cert(notary.make_cert(q, "receipt", [notary.sign_vote(k, g["network"], ep, rid, cm) for k in nots], com))
        done += 1
    t0 = time.perf_counter(); s = json.dumps(L.state()); dt = time.perf_counter() - t0
    out[f"dump_ms_{n}_with_certs"] = round(dt * 1000, 1); out[f"bytes_{n}_with_certs"] = len(s)
print(json.dumps(out))
