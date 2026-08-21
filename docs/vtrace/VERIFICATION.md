# Verification Plan

## Matrix

| Requirement IDs | Method | Expected Evidence | Result |
|---|---|---|---|
| REQ-001..007 | unit and fixture tests | accepted index plus type/path/ID failures | passed |
| REQ-008 | CLI golden tests | deterministic human and JSON findings, meaningful exit codes | passed |
| REQ-009 | source and dependency inspection | no network path or domain-policy logic | passed |
| REQ-010 | adopter diff inspection | index-first changes; no doctrine relocation | passed |
| REQ-011 | reference parity | Rust and Python agree on retained cases | passed |
| REQ-012 | role and deletion gate | explicit pass or defer decision | deferred |

## Commands

```powershell
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p pitfall-cli -- . --format json
python -m unittest discover -s tests -v
python tools\check_pitfall.py .
cargo run --manifest-path ..\vtrace\Cargo.toml -- .
git diff --check
```

## Validation Levels

| Level | Purpose | Evidence |
|---|---|---|
| L0 | Rust slice sanity | fmt, Clippy, unit and fixture tests |
| L1 | PITFALL self-conformance and Python parity | self-run, JSON golden, parity ledger |
| L2 | Adoption and replacement readiness | four adopter runs, role gate, deletion decision |

## Evidence Ledger

| ID | Evidence | Status |
|---|---|---|
| EVID-001 | PITFALL accepted fixture | passed |
| EVID-002 | Missing-file and traversal structured failures | passed |
| EVID-003 | Missing-field and duplicate-ID failures | passed |
| EVID-004 | Deterministic JSON output | passed |
| EVID-005 | Python/Rust parity matrix | passed |
| EVID-006 | Four adopter indexes and runs | passed |
