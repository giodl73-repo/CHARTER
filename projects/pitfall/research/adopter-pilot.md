# PITFALL Adopter Pilot

Date: 2026-08-21

## Question

Can PITFALL index and type-check mature doctrine without moving files,
centralizing semantics, or forcing repositories into one prose style?

## Sample

| Repository | Doctrine shape | Registry rows | Parsed entries | Errors | Warnings |
|---|---|---:|---:|---:|---:|
| ICELINES | Compact invariant table plus broad pitfall catalog | 2 | 34 | 0 | 40 |
| BISECT | Five domain invariant files and five domain pitfall files | 10 | 58 | 0 | 14 |
| FERRIS | Principle-led engineering governance | 1 | 12 | 0 | 12 |
| PROOF | General and component invariants plus three pitfall catalogs | 5 | 46 | 0 | 32 |
| **Total** | Four distinct repository styles | **18** | **150** | **0** | **98** |

Both the Rust validator and Python reference produced the same error and warning
counts for every repository.

## Changes justified by repeated evidence

1. Stable IDs use one or more digits. PROOF has healthy long-lived `I-1` forms;
   zero-padding is presentation, not identity quality.
2. Heading entries accept colon, hyphen, or em-dash separators.
3. Field labels accept both `**Claim:**` and `**Claim**:` Markdown.
4. Multiline field values are preserved rather than truncated.
5. Compact invariant tables are a first-class read profile when they provide
   `ID`, `Invariant` or `Claim`, `Status`, and evidence-bearing `Notes`.
6. Local lifecycle terms remain visible as `status_raw`. The parser maps known
   PITFALL vocabulary to a canonical enum but does not reject local vocabulary.
7. Missing pitfall domain and detection context are warnings for legacy
   catalogs. New PITFALL entries should still include both.

These changes broaden syntax and preserve evidence without broadening the three
doctrine types or transferring semantic authority to PITFALL.

## Genuine doctrine improvement

The pilot found thirteen structural gaps in PROOF rather than parser
incompatibilities:

- twelve md-path invariants had no evidence status;
- one general invariant did not explain why its exit-code claim matters.

PROOF now marks the twelve unassessed invariants `OPEN` and records the missing
significance. No doctrine files moved.

## Warning interpretation

The 98 warnings are improvement inventory, not failed adoption:

- 55 pitfalls inherit detection difficulty from context rather than stating it;
- 27 pitfalls inherit domain from a focused document;
- 16 entries have no explicit `Evidence` or `Test` field.

Warnings remain visible because adding these fields can improve future review.
They do not justify rewriting mature catalogs in one migration.

## Decision

The shared parser thesis is supported for V1. PITFALL can provide a typed,
deterministic view over materially different local doctrine systems while
retaining their locations, identifiers, styles, and status vocabularies.

The Python checker is not deleted yet. Publication of adopter commits and the
final four-role review remain explicit deletion gates.

