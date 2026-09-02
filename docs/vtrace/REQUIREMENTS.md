# Requirements

## Scope

PITFALL V1 contract, typed Rust validation, and representative adoption.

## Requirement Table

| ID | Requirement | Rationale | Priority | Owner | Verification | Status |
|---|---|---|---|---|---|---|
| REQ-001 | A repository shall expose `.pitfall/PITFALL.md` as its doctrine entry point. | One predictable path enables discovery. | must | Doctrine Steward | fixture inspection | accepted |
| REQ-002 | The index shall map namespace, doctrine type, local file, and owner. | Discovery must preserve local authority. | must | Doctrine Steward | parser tests | accepted |
| REQ-003 | Linked doctrine paths shall resolve inside the repository and exist. | Broken or escaping links are not valid discovery. | must | Evidence Auditor | negative tests | accepted |
| REQ-004 | Entries shall have stable, non-empty, repository-local unique IDs. | Findings and evidence need durable references. | must | Evidence Auditor | duplicate/empty tests | accepted |
| REQ-005 | Principles shall provide rationale plus a decision rule or falsifiable test. | Slogans are not operational doctrine. | must | Doctrine Steward | field tests | accepted |
| REQ-006 | Heading invariants shall provide a claim, status, significance, and test or enforcement; compact tables shall provide ID, invariant, status, and evidence notes. | Claims must be falsifiable while established compact catalogs remain usable. | must | Evidence Auditor | field/status/table tests | accepted |
| REQ-007 | Pitfalls shall provide pattern, structural countermeasure, and status; domain and detection context shall be diagnosed when absent. | Reusable failure knowledge needs a mechanism and prevention, while legacy context can improve incrementally. | must | Adopter Advocate | field and warning tests | accepted |
| REQ-008 | Diagnostics shall be structured, deterministic, and available as JSON. | Tests and tools need stable machine-readable findings. | must | Evidence Auditor | golden CLI tests | accepted |
| REQ-009 | Validation shall remain offline and shall not interpret domain truth. | Local owners retain semantic authority. | must | Simplicity Skeptic | dependency/source review | accepted |
| REQ-010 | Existing doctrine may remain in place and retain local language. | Adoption must not create migration churn. | must | Adopter Advocate | adopter diffs | accepted |
| REQ-011 | The Rust slice shall preserve the accepted and rejected behavior covered by the Python checker before replacement. | Reimplementation must not silently regress the contract. | must | Evidence Auditor | parity matrix | accepted |
| REQ-012 | Python checker deletion shall occur only after Rust self-validation, fixture parity, adopter proof, and documented CLI replacement. | The deletion target must be evidence-gated. | should | Simplicity Skeptic | deletion gate review | accepted |
| REQ-013 | Solved and superseded pitfalls shall retain a test, evidence link, or translation/supersession note. | Fixed failure knowledge must survive rewrites as usable memory, not empty status labels. | should | Evidence Auditor | retention-warning tests | accepted |

## Deferred Requirements

| ID | Reason Deferred | Revisit Trigger |
|---|---|---|
| REQ-D-001: semantic truth checking | Requires domain authority the shared tool must not own. | Never without a separate owner contract. |
| REQ-D-002: centralized catalog | Conflicts with repository-local ownership. | A separate discovery product demonstrates a bounded need. |
| REQ-D-003: arbitrary Markdown dialects | V1 needs a small interoperable profile. | Two representative adopters fail for the same syntax. |
