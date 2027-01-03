# BYTE project layout

*Reference page, not a feature: no status level applies. Features are listed with their level (working, in development or planned) in the README.*

| Location | Contents |
|---|---|
| `src/`, `tests/` | Rust core (prototype) and tests |
| `module/` | Modules outside the core, each its own crate (e.g. `module/account`: account with 12 words and backup) |
| `docs/ARCHITECTURE.md` | Structure of the core|
| `docs/app/` | Design of the future app (concept, sketches) |
| `docs/research/` | Research and feasibility questions (e.g. built-in chips offline) |
| `docs/ci/` | Corporate identity: overview, style guide, logos, mockups, fonts, generator (`source/`) |

New files go only in these locations; throwaway files go to a temporary directory outside the repository.
