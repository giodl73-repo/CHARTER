# Mission

## Scope

Repo: PITFALL

VTRACE adoption scope: the V1 doctrine contract, typed offline validation, and
index-only adoption by repositories with established doctrine.

## Mission Need

Repositories already record principles, invariants, and recurring failure
patterns, but their formats and locations vary. PITFALL must make that doctrine
discoverable and mechanically inspectable without taking ownership of its
meaning or requiring files to move.

## Falsifiable Thesis

A small shared index and typed parser can validate the shape, identity, links,
and evidence posture of locally owned doctrine across distinct repositories
without centralizing semantics. The thesis fails if representative adopters
must rewrite doctrine, if meaningful findings require domain policy in the
parser, or if typed validation adds more maintenance than it removes.

## Users

| User | Need | Success Signal |
|---|---|---|
| Repository maintainer | Keep existing doctrine and expose one entry point. | Adoption adds only `.pitfall/PITFALL.md`. |
| Doctrine author | Express positive rules, falsifiable claims, and reusable failure patterns. | Existing entries retain their local language and IDs. |
| Reviewer | Distinguish structural errors from semantic judgment. | Diagnostics identify files, entries, fields, and severity. |
| Tool author | Consume stable metadata without reparsing prose. | JSON output is deterministic and typed. |

## Constraints

- Repository owners retain doctrine semantics, IDs, evidence policy, and review.
- V1 covers only Principles, Invariants, and Pitfalls.
- Validation is offline, deterministic, and path-contained.
- Existing doctrine files may remain anywhere inside the repository.
- Schema growth requires repeated adopter evidence.

## Non-Goals

- Central doctrine registry or global ID allocator.
- Truth proof, policy enforcement, or replacement for expert review.
- Rubrics, ADRs, postmortems, general patterns, or lessons.
- Product-facing VTRACE workflow commands.

## Success Criteria

| Criterion | Validation |
|---|---|
| PITFALL validates its own doctrine. | Self-validation fixture and repository run. |
| Typed diagnostics preserve accepted and rejected cases from the Python checker. | Rust/Python parity tests. |
| ICELINES, BISECT, FERRIS, and PROOF adopt without moving doctrine. | Index-only diffs and repository validation. |
| Schema changes are driven by repeated incompatibility rather than convenience. | Adopter findings and role review. |
| The Python checker has an explicit retirement gate. | Deletion criteria in implementation and verification plans. |

