"""BYTE confirmer throughput in a local test network (task 6d03). Real byte-mesh nodes on 127.0.0.1, ONE PROCESS PER NODE,
free ports (the fixed test ports 1847x are used by other agents' test_mesh/test_shares), every node with
hotspot.json enabled:false + nearby on:false (memory byte-testknoten-hotspot), relays 0, contacts_only off.

Star: hub H in the middle; confirmers N1..Nk, payers P1..Pm and recipient R link to H. Every payment P -> H -> R:
P signs, collects the certificate (vote_ask floods, votes come back), sends the onion over H (1 relay = 1 BYTE invoice,
which H's debtor P pays with a second certified receipt), R accepts with the certificate.

python tools/confirmer_lab.py BYTE_MESH_DIR OUT.json [--mode pay|cert] --confirmers 3 --payers 4 --threads 4 --secs 20
Role mode (internal): python tools/confirmer_lab.py MESH_DIR --node LABDIR NAME
"""
import argparse
import json
import os
import shutil
import socket
import subprocess
import sys
import tempfile
import threading
import time

B = 100


def free_port():
    s = socket.socket()
    s.bind(("127.0.0.1", 0))
    p = s.getsockname()[1]
    s.close()
    return p


def jload(p, default=None):
    try:
        with open(p) as f:
            return json.load(f)
    except (OSError, ValueError):
        return default


def jsave(p, d):
    tmp = p + ".tmp"
    with open(tmp, "w") as f:
        json.dump(d, f)
    for _ in range(50):
        try:
            os.replace(tmp, p)
            return
        except PermissionError:
            time.sleep(0.02)


# ---------------- one node (child process) ----------------
def run_node(mesh, lab, name):
    sys.path.insert(0, mesh)
    from mesh import node as nodemod
    from mesh.node import Node
    nodemod.CP_GRACE_S = 10 ** 9          # no checkpoint rounds during the measurement
    plan = jload(os.path.join(lab, "plan.json"))
    off = [0.0]

    def clock():
        return time.time() + off[0]
    k = Node(os.path.join(lab, name + ".json"))
    k.set_genesis(plan["genesis"])
    k.ledger.clock = clock
    k.start()
    me = {"name": name, "id": k.signing_key.id, "account": k.account.id}
    staked = False
    res_path = os.path.join(lab, name + ".result.json")
    while True:
        o = jload(os.path.join(lab, "offset.json"), {"off": 0})["off"]
        if o != off[0]:
            off[0] = o
            k.ledger._committees.clear()
        if name.startswith("N") and not staked and len(k.links) >= 1:
            time.sleep(1)
            try:
                k.stake_set(500 * B)
                staked = True
            except Exception:   # noqa: BLE001  (probe genesis: no money yet)
                staked = True
        ids = {x["name"]: x for x in (jload(os.path.join(lab, n + ".status.json"), {}) for n in plan["names"]) if x}
        rid = ids.get("R", {}).get("id")
        route_ok = False
        if name.startswith("P") and rid:
            try:
                route_ok = bool(k.routes_for("send", {"type": "payment", "node": rid}, 3000).get("chosen"))
            except Exception:   # noqa: BLE001
                pass
        com = k.ledger.committee()
        jsave(os.path.join(lab, name + ".status.json"), dict(me, links=len(k.links), stakes=len(k.ledger.stakes),
                                                            committee=com.state()["n"], route=route_ok,
                                                            certs=len(k.ledger.certs), redeemed=len(k.ledger.redeemed),
                                                            balance=k.ledger.available()))
        go = jload(os.path.join(lab, "go.json"))
        if go and name.startswith("P") and not os.path.exists(res_path):
            out = {"ok": 0, "offline": 0, "failed": 0, "errors": [], "lat": [], "cert_ms": [], "votes": []}
            lock = threading.Lock()
            stop = time.time() + go["secs"]

            def worker():
                while time.time() < stop:
                    t0 = time.perf_counter()
                    try:
                        if go.get("mode") == "cert":   # only the confirmers: sign + collect the certificate, no onion
                            q = k.ledger.pay(ids["R"]["account"], 1 * B)
                            t1 = time.perf_counter()
                            c = k.collect_cert(q)
                            st = {"state": "secure" if c else "offline", "cert_ms": round((time.perf_counter() - t1) * 1000),
                                  "cert": len(c["votes"]) if c else 0}
                        else:
                            r = k.pay(rid, 1 * B)
                            st = r["stat"]
                        with lock:
                            out["ok" if st["state"] == "secure" else "offline" if st["state"] == "offline" else "failed"] += 1
                            out["lat"].append(round((time.perf_counter() - t0) * 1000, 1))
                            out.setdefault("t_done", []).append(round(time.time() - t_start, 2))
                            out["cert_ms"].append(st.get("cert_ms"))
                            out["votes"].append(st.get("cert"))
                            out.setdefault("stages", []).append([st.get("signature_ms"), st.get("cert_ms"), st.get("duration_ms"),
                                                                 round((time.perf_counter() - t0) * 1000, 1), st.get("with_history")])
                    except Exception as e:   # noqa: BLE001
                        with lock:
                            out["failed"] += 1
                            if len(out["errors"]) < 5:
                                out["errors"].append(str(e)[:160])
            t_start = time.time()
            th = [threading.Thread(target=worker) for _ in range(go["threads"])]
            for t in th:
                t.start()
            for t in th:
                t.join()
            out["wall_s"] = round(time.time() - t_start, 2)
            jsave(res_path, out)
        if jload(os.path.join(lab, "stop.json")):
            k.running = False
            for l in list(k.links.values()):
                l.close()
            return
        time.sleep(0.3)


# ---------------- orchestrator ----------------
def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("mesh")
    ap.add_argument("out", nargs="?")
    ap.add_argument("--node", nargs=2)
    ap.add_argument("--confirmers", type=int, default=3)
    ap.add_argument("--payers", type=int, default=4)
    ap.add_argument("--threads", type=int, default=4)
    ap.add_argument("--secs", type=float, default=20)
    ap.add_argument("--mode", default="pay")
    a = ap.parse_args()
    if a.node:
        return run_node(a.mesh, *a.node)
    sys.path.insert(0, a.mesh)
    from mesh.balance import create_genesis
    from mesh.crypto import SigningKey  # noqa: F401
    from mesh import notary
    lab = tempfile.mkdtemp(prefix="byte-6d03-")
    names = ["H"] + [f"N{i+1}" for i in range(a.confirmers)] + [f"P{i+1}" for i in range(a.payers)] + ["R"]
    hub_ports = {}
    for n in names:
        d = os.path.join(lab, n)
        os.makedirs(d)
        jsave(os.path.join(d, "hotspot.json"), {"enabled": False, "share": False, "offers": []})
        c = {"name": n, "data_dir": d, "join_key": "6d" * 32, "privacy": {"relays": 0}, "token": "t", "pause_relay": False,
             "markup": 0, "app_port": free_port(), "listen": [], "connect": [],
             "nearby": {"interval": 1, "allowed": [], "on": False}, "contacts_only": False, "lab_loopback": True,
             "witnesses": 3, "keys_at_rest": "plain", "settings": {"profile": "cheapest"}, "crawler": {"first_s": 3600}}
        if n != "H":
            hub_ports[n] = free_port()
            c["connect"].append({"host": "127.0.0.1", "port": hub_ports[n], "kind": "wifi"})
        jsave(os.path.join(lab, n + ".json"), c)
    h = jload(os.path.join(lab, "H.json"))
    h["listen"] = [{"host": "127.0.0.1", "port": p, "kind": "wifi"} for p in hub_ports.values()]
    jsave(os.path.join(lab, "H.json"), h)
    # accounts: the node derives its account key from its data dir on first start; start the nodes once without a
    # genesis is not possible, so the genesis gives money to keys we create and hand over as the nodes' account keys
    # -> simpler: a provisional genesis, then read the accounts from the status files and restart with the real one.
    jsave(os.path.join(lab, "plan.json"), {"genesis": create_genesis("BYTE-6d03-probe", [["00" * 32, 1]]), "names": names})
    jsave(os.path.join(lab, "offset.json"), {"off": 0})
    py = sys.executable
    me = os.path.abspath(__file__)
    flags = 0x08000000 if os.name == "nt" else 0   # CREATE_NO_WINDOW

    def launch():
        return [subprocess.Popen([py, "-s", me, a.mesh, "--node", lab, n], cwd=lab, creationflags=flags,
                                 stdout=open(os.path.join(lab, n + ".log"), "w"), stderr=subprocess.STDOUT) for n in names]

    def statuses():
        return {n: jload(os.path.join(lab, n + ".status.json"), {}) for n in names}

    def wait(cond, secs):
        t = time.time() + secs
        while time.time() < t:
            if cond():
                return True
            time.sleep(0.5)
        return False
    report = {"mode": a.mode, "confirmers": a.confirmers, "payers": a.payers, "threads": a.threads, "secs": a.secs, "lab": lab}
    procs = launch()
    try:
        assert wait(lambda: all(statuses()[n].get("account") for n in names), 60), "nodes did not start"
        accts = {n: statuses()[n]["account"] for n in names}
        jsave(os.path.join(lab, "stop.json"), {"stop": True})
        for p in procs:
            p.wait(30)
        os.remove(os.path.join(lab, "stop.json"))
        for n in names:
            for f in (n + ".status.json", n + ".result.json"):
                if os.path.exists(os.path.join(lab, f)):
                    os.remove(os.path.join(lab, f))
        alloc = [[accts[n], 1000 * B] for n in names if n.startswith("N")] + \
                [[accts[n], 10 ** 7 * B] for n in names if n.startswith("P")]
        g = create_genesis("BYTE-6d03-lab", alloc)
        jsave(os.path.join(lab, "plan.json"), {"genesis": g, "names": names})
        procs = launch()
        ok = wait(lambda: all(s.get("links", 0) >= (len(names) - 1 if n == "H" else 1) for n, s in statuses().items()), 90)
        report["linked"] = ok
        ok = wait(lambda: all(s.get("stakes") == a.confirmers for s in statuses().values()), 60)
        report["stakes_everywhere"] = ok
        jsave(os.path.join(lab, "offset.json"), {"off": notary.EPOCH_S})   # one epoch on: the committee is active
        ok = wait(lambda: all(s.get("committee") == a.confirmers for s in statuses().values()), 30)
        report["committee_active"] = ok
        ok = wait(lambda: all(statuses()[n].get("route") for n in names if n.startswith("P")), 90)
        report["routes"] = ok
        before = statuses()
        jsave(os.path.join(lab, "go.json"), {"secs": a.secs, "threads": a.threads, "mode": a.mode})
        t0 = time.time()
        assert wait(lambda: all(os.path.exists(os.path.join(lab, n + ".result.json")) for n in names if n.startswith("P")),
                    a.secs + 120), "payers did not finish"
        wall = time.time() - t0
        time.sleep(3)   # certificates of the last invoices spread
        after = statuses()
        res = {n: jload(os.path.join(lab, n + ".result.json")) for n in names if n.startswith("P")}
        lat = sorted(x for r in res.values() for x in r["lat"])
        cms = sorted(x for r in res.values() for x in r["cert_ms"] if x is not None)
        tot = {k: sum(r[k] for r in res.values()) for k in ("ok", "offline", "failed")}
        span = max(r["wall_s"] for r in res.values())
        report.update(totals=tot, span_s=span, secure_payments_per_s=round(tot["ok"] / span, 1),
                      lat_ms_median=lat[len(lat) // 2] if lat else None, lat_ms_p95=lat[int(len(lat) * .95)] if lat else None,
                      cert_ms_median=cms[len(cms) // 2] if cms else None, cert_ms_p95=cms[int(len(cms) * .95)] if cms else None,
                      votes=sorted({v for r in res.values() for v in r["votes"]}),
                      errors=[e for r in res.values() for e in r["errors"]][:5],
                      certs_new_at_N1=after["N1"]["certs"] - before["N1"]["certs"],
                      receipts_new_at_N1=after["N1"]["redeemed"] - before["N1"]["redeemed"],
                      receipts_new_at_R=after["R"]["redeemed"] - before["R"]["redeemed"],
                      wall_s=round(wall, 1))
        stg = [x for r in res.values() for x in r.get("stages", [])]
        if stg:
            med = lambda i: sorted(x[i] or 0 for x in stg)[len(stg) // 2]
            report["stages_median_ms"] = {"sign": med(0), "cert": med(1), "onion_request": med(2), "total": med(3)}
            report["with_history"] = sum(1 for x in stg if x[4])
        td = sorted(x for r in res.values() for x in r.get("t_done", []))
        if td:
            bucket = 30
            report["secure_per_s_by_30s"] = [round(sum(1 for x in td if i * bucket <= x < (i + 1) * bucket) / bucket, 1)
                                             for i in range(int(td[-1] // bucket) + 1)]
        report["certs_per_s_at_N1"] = round(report["certs_new_at_N1"] / span, 1)
    finally:
        jsave(os.path.join(lab, "stop.json"), {"stop": True})
        for p in procs:
            try:
                p.wait(20)
            except subprocess.TimeoutExpired:
                p.kill()
        print(json.dumps(report, indent=1))
        if a.out:
            jsave(a.out, report)
        shutil.rmtree(lab, ignore_errors=True)


if __name__ == "__main__":
    main()
