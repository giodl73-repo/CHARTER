# Implementation Plan

## Sequence

1. Freeze the V1 requirements, interfaces, and role findings.
2. Add `pitfall-core` typed models and parser for the existing self-index.
3. Add structured findings, deterministic JSON, and CLI exit behavior.
4. Port accepted, missing-file, missing-field, and duplicate-ID fixtures.
5. Add traversal, malformed-registry, and deterministic-output cases.
6. Add index-only pilots in ICELINES, BISECT, FERRIS, and PROOF.
7. Compare Rust and Python outcomes; revise only for repeated adopter evidence.
8. Retire Python only when every deletion criterion passes.

## Deletion Target

`tools/check_pitfall.py` and its Python tests are transitional. Remove them only
after the Rust CLI validates PITFALL itself, matches all retained reference
fixtures, validates all four pilots, documents replacement commands, and passes
the PITFALL role gate. Until then both implementations remain runnable.

## Stop Conditions

- Stop schema growth when only one adopter needs a field or syntax.
- Stop adoption when an index requires moving or rewriting healthy doctrine.
- Stop Python deletion on any diagnostic or exit-status mismatch.
- Stop package splitting until independent versioning pressure is demonstrated.

