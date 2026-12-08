# Review Gate

## Scope

PITFALL V1 specification and Rust implementation readiness.

Gate type: implementation/adoption

Decision: pass

Date: 2026-08-21

## PITFALL Role Findings

| Role | Decision | Finding |
|---|---|---|
| Doctrine Steward | pass | The triad is semantically distinct, locally owned, and bounded by explicit non-goals. |
| Evidence Auditor | pass | Stable IDs, contained links, typed fields, finding codes, deterministic JSON, and Python parity are demonstrated. |
| Adopter Advocate | pass | Four pilots preserve doctrine locations and local language; only thirteen explicit PROOF evidence gaps were strengthened. |
| Simplicity Skeptic | pass | Two small crates cover 150 entries; local status vocabularies remain visible and optional context stays advisory for legacy catalogs. |

## Role Review Matrix

| Lane | Required | Decision | Evidence / Rationale |
|---|---|---|---|
| Systems engineering | yes | pass | Shared structure preserves repository-local semantics and ownership. |
| Requirements traceability | yes | pass | Requirements map through specifications and bounded work packages. |
| V&V | yes | pass_with_action | Rust parity and four adopter scenarios remain required. |
| Software assurance | yes | pass_with_action | Typed boundaries, deterministic diagnostics, and path containment are specified. |
| Security/privacy | yes | pass_with_action | Offline operation and repository containment require adversarial tests. |
| Safety/mission impact | no | not_required | PITFALL records doctrine but does not make operational decisions. |
| Source custody | yes | pass | Doctrine remains in owner repositories and files. |
| Configuration/change control | yes | pass | V1 surfaces and schema-growth gates are explicit. |

## Productive Tensions

| Tension | Resolution |
|---|---|
| Uniform validation vs local expression | Standardize discovery and minimum semantics; leave wording, placement, IDs, and evidence policy local. |
| Typed metadata vs Markdown accessibility | Markdown remains authoritative; Rust provides a typed read model and diagnostics. |
| Faster cleanup vs safe migration | Preserve the Python reference until parity and adopter proof are complete. |
| Broader compatibility vs schema restraint | Add syntax or fields only after the same incompatibility appears in at least two representative adopters. |

## Findings

| ID | Severity | Finding | Required Action | Disposition |
|---|---|---|---|---|
| FIND-001 | major | The current Python checker exposes strings, not a stable typed diagnostic contract. | Define finding severity, code, path, message, and optional entry ID in Rust and JSON. | fixed |
| FIND-002 | major | A Rust rewrite could falsely claim success while diverging from accepted failures. | Retain reference fixtures and publish a parity matrix before deletion. | fixed; deletion deferred |
| FIND-003 | major | Designing from PITFALL alone risks overfitting its Markdown style. | Run four distinct index-only pilots before schema changes or V1 completion. | fixed |
| FIND-004 | minor | Splitting parser and CLI is useful, but more packages would create maintenance without independent ownership. | Limit V1 to `pitfall-core` and `pitfall-cli`. | accepted |
| FIND-005 | minor | Workflow concepts could leak into the public CLI. | Restrict commands to doctrine validation and rendering; keep VTRACE in project documents. | accepted |

## Required Follow-Up

1. Publish PITFALL and the four adopter commits.
2. Retain the 98 warnings as an incremental improvement queue.
3. Keep the Python checker through publication; delete it only in a distinct
   change with replacement instructions and stable-pipeline evidence.

## Portfolio Taxonomy Role Review

Scope: portfolio-scale pitfall family taxonomy added to `README.md`,
`docs/adoption-guide.md`, and `research/portfolio-doctrine-study.md`.

Gate type: documentation/research

Decision: pass

Date: 2026-08-28

| Role | Decision | Finding |
|---|---|---|
| Doctrine Steward | pass | The taxonomy remains a pitfall-writing aid and research observation; it does not add a fourth doctrine type or collapse principles, invariants, and pitfalls. |
| Adopter Advocate | pass | The guide uses the families as prompts, not mandatory labels, so repositories keep local vocabulary, IDs, file locations, and publication decisions. |
| Evidence Auditor | pass_with_note | The aggregate counts come from the generated TRACKER portfolio findings report; the family counts are explicitly described as a heading-profile sample, not a complete mutually exclusive census. |
| Simplicity Skeptic | pass | No checker schema, required field, central registry, or workflow service was added; the update is documentation and role routing only. |

Review notes:

- The categories are intentionally multi-label because common failures combine
  proof gaps, ownership drift, authority overclaim, and custody drift.
- The operational guide tells adopters to prefer the family that reveals the
  next action, not to tag every entry exhaustively.
- The research study records the sample limitation so the taxonomy is useful
  without overstating statistical precision.

Required follow-up:

1. Regenerate the portfolio findings in TRACKER before refreshing the published
   taxonomy counts.
2. If family labels ever become machine-readable, require a separate PITFALL
   role gate because that would expand the V1 contract.

Role sufficiency decision:

- The original four core PITFALL roles are sufficient for V1 semantics, but too
  coarse for portfolio-scale adoption review.
- PITFALL now defines category-triggered specialist lenses for validation,
  authority boundaries, integration custody, source custody, AI grounding, and
  safety/privacy side effects.
- The Craftworks Dynamics review added a configuration-experience lens because
  common failures appeared in user-mode authoring and handoff workflows rather
  than only in process, proof, or dependency mechanics.
- These specialist lenses route review; they do not add a fourth doctrine type,
  required schema field, central registry, or machine-readable workflow.
- Repo-local specialists remain required for actual domain authority such as
  legal, clinical, civic, financial, compliance, safety, privacy, source
  licensing, release, and customer evidence.

Doctrine sufficiency decision:

- Principles, invariants, and pitfalls remain the complete PITFALL V1 doctrine
  triad.
- Work items, ADRs, postmortems, rubrics, VTRACE rows, and ROLES reviews should
  be linked as evidence or follow-up rather than promoted into new PITFALL
  artifact types.

## Configuration Experience Catch-Up Review

Scope: August 2026 portfolio follow-up after the Craftworks Dynamics
configuration review, covering the TRACKER scan record and repo-local pitfall
entries in PROOF, WITNESS, STEWARD, LATTICE, FLETCH, SIGNALS,
Formarium/LEXICON, SCENE, PROSE, SCORE, AMAZE, KILN, and RUNE.

Gate type: documentation/research

Decision: pass_with_note

Date: 2026-08-28

| Role | Decision | Finding |
|---|---|---|
| Configuration Experience Reviewer | pass | The catch-up shows the family is not Craftworks-specific; it recurs where users must choose between source files, generated summaries, review modes, templates, governed records, and operator-state controls. |
| Evidence Auditor | pass_with_note | The TRACKER generated reports show 1478 doctrine entries, 529 pitfall entries, 167 open pitfalls, and 0 validator errors after MUNDUS adoption; future paper claims still need per-repair evidence before counting a bug as PITFALL-discovered. |
| Integration Custodian | pass | The new entries stay repo-local and do not require cross-repo runtime coupling, central issue migration, or checker schema expansion. |
| Simplicity Skeptic | pass | The update adds review prompts and research accounting rules, not a new artifact type or mandatory configuration taxonomy. |

Required follow-up:

1. When a repo fixes one of the new entries, cite the pitfall ID in the change
   record and preserve the validation artifact.
2. File external GitHub issues only when the repo owner wants issue-based
   tracking; repo-local PITFALL remains the first record of structural risk.
3. Keep configuration-experience examples in the adoption guide aligned with
   the generated TRACKER findings report.
