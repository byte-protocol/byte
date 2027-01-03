"""LAN/Wi-Fi throughput for receipt-sized messages over TCP.
Server: python link_capacity.py serve PORT      Client: python link_capacity.py run HOST PORT [BYTES]
Reports receipts/s streamed (no acks) and receipts/s with one ack per receipt (round trip each)."""
import json
import socket
import struct
import sys
import time


def rd(s, n):
    b = b""
    while len(b) < n:
        c = s.recv(n - len(b))
        if not c:
            raise EOFError
        b += c
    return b


def serve(port):
    srv = socket.socket()
    srv.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    srv.bind(("0.0.0.0", port))
    srv.listen(1)
    srv.settimeout(120)
    c, _ = srv.accept()
    c.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
    try:
        while True:
            n, ack = struct.unpack(">IB", rd(c, 5))
            rd(c, n)
            if ack:
                c.sendall(b"k")
    except EOFError:
        pass


def run(host, port, size):
    c = socket.create_connection((host, port))
    c.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
    msg = struct.pack(">IB", size, 0) + bytes(size)
    n = 20000
    t = time.perf_counter()
    c.sendall(msg * n)
    c.sendall(struct.pack(">IB", 1, 1) + b"x")  # flush marker with ack
    rd(c, 1)
    stream = n / (time.perf_counter() - t)
    msg = struct.pack(">IB", size, 1) + bytes(size)
    m = 1000
    t = time.perf_counter()
    for _ in range(m):
        c.sendall(msg)
        rd(c, 1)
    ack = m / (time.perf_counter() - t)
    print(json.dumps({"receipt_bytes": size, "streamed_receipts_per_s": round(stream), "acked_receipts_per_s": round(ack),
                      "mbit_per_s_streamed": round(stream * (size + 5) * 8 / 1e6, 1)}))


if sys.argv[1] == "serve":
    serve(int(sys.argv[2]))
else:
    run(sys.argv[2], int(sys.argv[3]), int(sys.argv[4]) if len(sys.argv) > 4 else 216)
