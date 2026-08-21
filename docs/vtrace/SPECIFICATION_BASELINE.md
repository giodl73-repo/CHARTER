# Specification Baseline

## Scope

Repo: PITFALL

Baseline type: mixed (`current` Markdown standard plus `target` Rust validator
and adopter proof)

Baseline date: 2026-08-21

## Specification Sources

| Source | Evidence | Status |
|---|---|---|
| Normative V1 standard | `SPEC.md` | current |
| Self-owned doctrine | `.pitfall/PITFALL.md`, `PRINCIPLES.md`, `INVARIANTS.md`, `PITFALLS.md` | current |
| Python reference checker | `tools/check_pitfall.py`, `tests/test_check_pitfall.py` | current |
| Portfolio study | `research/portfolio-doctrine-study.md` | current |
| Typed Rust validator | Cargo workspace | current |
| Adopter indexes | ICELINES, BISECT, FERRIS, PROOF | current |

## Controlled Specification Items

| Spec ID | Parent REQ IDs | Statement | Verification | Owner | Status |
|---|---|---|---|---|---|
| SPEC-001 | REQ-001/002/010 | `.pitfall/PITFALL.md` contains a registry of locally owned doctrine documents. | accepted/adopter fixtures | Doctrine Steward | current |
| SPEC-002 | REQ-003/004 | The parser rejects escaping or missing paths and duplicate or empty entry IDs. | negative tests | Evidence Auditor | current |
| SPEC-003 | REQ-005/006/007 | Each doctrine type has a bounded required-field profile; heading aliases, compact invariant tables, and local raw statuses are preserved without weakening structural errors. | table and adopter tests | Doctrine Steward | current |
| SPEC-004 | REQ-008 | Findings contain severity, code, message, path, and optional entry ID and serialize deterministically. | golden JSON tests | Evidence Auditor | verified |
| SPEC-005 | REQ-009 | Validation performs local filesystem and Markdown analysis only; no network or domain-policy inference. | source/dependency review | Simplicity Skeptic | verified |
| SPEC-006 | REQ-011/012 | Rust must reach reference parity and adopter proof before the Python checker is removed. | parity and deletion gate | Simplicity Skeptic | parity verified; deletion deferred |

## Public Contracts

| Contract ID | Spec IDs | Surface | Compatibility Rule |
|---|---|---|---|
| IF-001 | SPEC-001..003 | Markdown index and entry profile | V1 required fields cannot change without adopter evidence and migration notes. |
| IF-002 | SPEC-004 | CLI human and JSON diagnostics | Finding codes and JSON field meanings are stable within a major version. |
| IF-003 | SPEC-005 | Library API | Parser accepts a repository root and returns typed report data without network access. |

## Package Allocation

| Spec IDs | Package | Responsibility | Forbidden Responsibility |
|---|---|---|---|
| SPEC-001..005 | `pitfall-core` | Typed models, Markdown parsing, path checks, validation, findings. | Domain truth, workflow, publication, remote access. |
| SPEC-004 | `pitfall-cli` | Repository argument, output selection, exit status. | VTRACE commands, editing doctrine, policy decisions. |
| SPEC-006 | Python reference and integration tests | Temporary parity evidence. | Permanent duplicate implementation after deletion gate. |

## Nonfunctional Constraints

| ID | Constraint | Verification |
|---|---|---|
| SPEC-NF-001 | Identical repository content yields byte-identical JSON findings. | repeated golden test |
| SPEC-NF-002 | Invalid input never produces success-shaped output. | negative CLI tests |
| SPEC-NF-003 | Dependencies remain few, named, and justified. | manifest review |
| SPEC-NF-004 | Paths are interpreted relative to the repository root and cannot escape it. | traversal tests |

## Specification Gate

Decision: pass_with_risk

The contract is bounded enough for a vertical slice. The principal risk is
overfitting one Markdown style; adopter pilots must precede schema expansion.
