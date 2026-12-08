# Evidence Ledger

| Evidence ID | Type | Source / Command | Expected Result | Actual Result | Status |
|---|---|---|---|---|---|
| EVID-PORTFOLIO-001 | research | `research/portfolio-doctrine-study.md` | The triad recurs across independent repositories. | Representative systems and counts recorded. | complete |
| EVID-SELF-001 | inspection | `.pitfall/PITFALL.md` and linked doctrine | PITFALL expresses its own governing doctrine. | Self-index and three doctrine types exist. | complete |
| EVID-PY-001 | test | `python -m unittest discover -s tests -v` | Reference accepted, rejected, alias, and compact-table cases pass. | Six reference tests pass. | complete |
| EVID-RUST-001 | test | `cargo test --workspace` | Typed validation covers accepted, rejected, multiline, traversal, table, JSON, and exit-code cases. | Seven core and two CLI tests pass. | complete |
| EVID-PARITY-001 | analysis | `docs/vtrace/PARITY.md` | Rust and Python agree on retained fixtures and four adopters. | Both report zero adopter errors and identical warning counts. | complete |
| EVID-ADOPT-001 | integration | ICELINES, BISECT, FERRIS, and PROOF `.pitfall/PITFALL.md` | Existing doctrine is indexed without relocation. | 18 documents and 150 entries parse with zero structural errors. | complete |
Evidence state is factual: `pending` is not treated as proof.
