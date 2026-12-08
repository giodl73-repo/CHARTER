# Work Packages

Product boundary rule: VTRACE closeout is not PITFALL CLI scope. The public
command validates doctrine; it does not expose work-package or evidence workflow.

| ID | Objective | Product Requirement | Parent IDs | Affected Surfaces | Entry Criteria | Exit Criteria | L0 / L1 / L2 | VTRACE-Only Closeout | Status |
|---|---|---|---|---|---|---|---|---|---|
| WP-001 | Build typed parser and validator. | Parse and validate V1 doctrine. | REQ-001..007 / SPEC-001..003 | `pitfall-core` | V1 baseline accepted. | Self-index and fixture tests pass. | L0: fmt / L1: core tests / L2: self-validation | evidence and trace rows | complete |
| WP-002 | Expose stable diagnostics. | Provide human and JSON validation. | REQ-008/009 / SPEC-004/005 | `pitfall-cli` | Core report type stable. | Golden CLI and exit-code tests pass. | L0: fmt / L1: CLI tests / L2: deterministic self-run | evidence and trace rows | complete |
| WP-003 | Prove reference parity. | Preserve accepted and rejected behavior. | REQ-011 / SPEC-006 | Rust and Python fixtures | Rust CLI runnable. | All retained Python cases agree. | L0: focused fixtures / L1: both suites / L2: parity ledger | parity receipt | complete |
| WP-004 | Pilot complete and split doctrine. | Adopt without moving doctrine. | REQ-010/011 / SPEC-001..006 | ICELINES and BISECT | Parity achieved. | Index-only validation and findings recorded. | L0: indexes / L1: owner checks / L2: Rust validation | adopter evidence | complete |
| WP-005 | Pilot principle-led and mixed doctrine. | Test bounded triad compatibility. | REQ-010/011 / SPEC-001..006 | FERRIS and PROOF | First pilots reviewed. | Repeated incompatibilities classified. | L0: indexes / L1: owner checks / L2: Rust validation | adopter evidence | complete |
| WP-006 | Decide Python deletion. | Remove duplication only after proof. | REQ-012 / SPEC-006 | checker, docs, tests | All four pilots complete. | Role gate passes or explicitly defers deletion. | L0: command docs / L1: full parity / L2: role and adopter gate | deletion decision | deferred_until_publication |
