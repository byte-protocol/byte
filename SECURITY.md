# Security policy

BYTE is a prototype. It has had internal reviews (`docs/SECURITY_REVIEW.md`, `docs/AUDIT-SCOPE.md`, the start-rule gaps
in `docs/START-RULE.md` §9) but **no independent audit**. Do not use it for anything of value.

## Reporting a vulnerability

Please report security problems privately, not in a public issue. Once the repository is public, use GitHub's private
vulnerability reporting («Report a vulnerability» in the Security tab) or the contact address given there. Include:

- what you found and where (file, function, message type),
- how to reproduce it (a test, a script, or the steps in the lab `byte-mesh/tools/start_rehearsal.py`),
- what an attacker gains (BYTE, places in the round reward, privacy, availability).

You will get an answer within seven days. Fixes are published with a changelog entry that names the problem once the
fix is out; reporters are credited if they wish.

## Scope

In scope: the Rust core (`byte/src`), the Python node (`byte-mesh/mesh`), the app shells and shared UI (`byte-app`),
the ESP32 firmware (`byte/esp32`), and the documented rules (round reward, fees, confirmers, names, privacy).

Known open gaps are listed and tracked in the documents; they are not secrets:

- `docs/START-RULE.md` §9: round close by timing, wage tickets without a time check, start share for stake-0 accounts,
 attestation binds a key not a device, data not yet over drawn relays, checkpoint counter scheme.
- `docs/SECURITY_REVIEW.md` §2: a leaked chip key can spend twice offline (bounded by coverage).
- `docs/CURRENCY-SECURITY.md`: a double spend made offline without a chip is detected afterwards, not prevented.
- byte-mesh `docs/PRIVACY.md`: sizes and timing are visible to relays; colluding relays can correlate.

## What we never do

No telemetry, no accounts, no server of the project in the data path. The app never sends anything to the internet
except through a gateway the user chose, and the gateway sees only encrypted BYTE traffic.
