# Programs on BYTE: security model

2026-12-14. Runtime: byte-mesh `mesh/programs/`, docs
byte-mesh `docs/PROGRAMS.md`. This page is the «why»: what we protect, what we chose, what stays open.

## What runs where

A hosted program is **other people's code on the host's device**. Today the host is the owner's own node (the program's
author = the device's owner), so the first line of defence protects the owner from a *buggy* or *badly configured*
program, from a package somebody gave them, and from a program that was fine until its config pointed somewhere else.
The same model must hold when a stranger's program runs for BYTE (not built; the switch is off), so it is built as if the
author were hostile.

## Threats (what a program might try)

| | threat | answer |
|---|---|---|
| T1 | read or write files, keys, the ledger, other programs | no file system at all: the module sees only its linear memory and its own key-value store (`store`, quota) |
| T2 | open sockets, talk to the LAN, the node's API, other devices | no sockets; `net` only to listed public hosts, private/loopback/`.byte` refused, master switch, daily bytes |
| T3 | spend the owner's BYTE | `pay` only when granted, per payment and per day, booked before sending, given back when the network refuses |
| T4 | burn the CPU (endless loop, heavy work) | fuel per event (instructions) + wall-clock deadline per event; traps end the event |
| T5 | eat memory | per-store memory ceiling: `memory.grow` is refused above it |
| T6 | hang the node | each program has its own worker thread and queue; a request waits at most 30 s; requests above the per-minute limit get 429 |
| T7 | crash in a loop | five traps in ten minutes: stopped as «crashed», the owner restarts by hand |
| T8 | flood logs / disk | 300 lines in memory, 512 kB on disk, 200 program lines per event; store bounded |
| T9 | escape through the host-call boundary (bad pointers, huge blobs, non-JSON) | pointers and lengths checked against the module's memory before every read/write (8 MB cap), bad JSON = error; a host bug turns into an error for the program, never an exception in the node |
| T10 | smuggle files out of the package (`../`) | ZIP entries with `..`, absolute or `__MACOSX` paths are ignored; `www/` is served only from the manifest list |
| T11 | pretend to be the owner (`from`) | the host writes `from` into every request: `local` for the owner's device, else the asking node's id; `owner: true` only on the owner's test events |
| T12 | abuse the network (serve huge answers) | `response_max` per program, cut with a header; the normal route pricing applies (the reader pays per byte) |
| T13 | a hostile package attacks the Browser of a visitor | the program's HTML is rendered like a hosted site: sandboxed frame, CSP `default-src 'none'`, no network, links and forms become messages to the app |

## Variants compared

| variant | isolation | portability | cost | verdict |
|---|---|---|---|---|
| **WebAssembly in wasmtime (chosen)** | memory-safe VM, no ambient authority: only two imports we define; fuel, epochs and memory limits are built into the engine | Windows, Linux x86_64/aarch64, macOS (pip wheel); **not** Android/armv7 today | ~150 kB per program, 0.1-0.5 ms per request, one native library | the only option with capability-based rights and deterministic CPU accounting in-process; matches «runs anywhere, small» |
| Deno / V8 isolates | strong, but a full JS runtime; permissions are process-wide flags, not per call | a 100 MB binary per platform, none for the Android Python | heavy, JS only | too big for a mesh node that must stay small |
| Containers (Docker/podman) | kernel namespaces, good | needs a container runtime: not on phones, not on the phone B, Docker must not pop up | seconds to start, hundreds of MB | wrong tool for small programs on everyday devices |
| Python sandboxes (restricted exec) | **none that holds** (every known Python sandbox was escaped) | everywhere | free | rejected: cannot be made safe |
| Own bytecode VM / rules language | as safe as we write it, slow, no ecosystem | everywhere | months | rejected for now; a pure-Python wasm interpreter could later bring programs to phones (slow but same ABI) |

Decision: **wasm32 modules in wasmtime with an explicit capability model** (every right is a host-call check against the
owner's grants). Languages: anything that compiles to wasm32 (Rust SDK shipped; C/AssemblyScript/TinyGo/Zig work with the
same ABI).

## The capability model in one sentence

A program can do exactly two things by itself: compute and ask the host. The host says yes only to what the owner granted,
counts it, and tells the owner in the log.

## What we checked (byte-mesh `tests/test_programs.py`, 14.12.2026)

Endless loop (fuel), memory eater (ceiling), deadline (epochs), WASI import refused, missing exports refused, pay without
grant / above per call / above per day / refused by the network, net to an unlisted host / master switch off / private
host, store quota, unknown call, bad pointer, oversized answer, log flood, five traps -> crashed, 429 per minute, ZIP
traversal, state across restart; three real nodes (Visitor-Relay-Host): dynamic page + POST paid like a site, exchange-bot
pays a registered buyer, not twice, not above the limit. A real chain run: byte-mesh `docs/PROGRAMS.md` «Example».

## Open risks (honest)

- **wasmtime itself** is the trust anchor (a mature, fuzzed engine with a security process, but a native dependency we
 do not audit). A bug there is a bug for us; keep it updated.
- **Side channels / timing**: a program can measure time through `now` only; no shared memory with other programs.
- **Host-call logic bugs** are ours: the checks live in one file (`mesh/programs/__init__.py` `_pay`, `_net`, `_store`),
 which is why they are small and tested one by one.
- **The owner's config is trusted**: a program pointed at a wrong RPC or merchant does wrong things within its limits;
 the limits are the safety net (per-day cap), the log the audit trail.
- **Running strangers' programs** is not built; before it is, the grants must be signed by the host (not the author),
 compute must be priced, and a misbehaving program must be stoppable by the host without the author.
- **Phones**: no engine, so programs cannot run there yet; nothing unsafe runs, it simply does not run.
