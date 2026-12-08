# Rust and Python Parity

Date: 2026-08-21

## Reference Fixtures

| Case | Python | Rust | Result |
|---|---|---|---|
| Accepted heading repository | no errors | no errors | match |
| Missing linked file | error | `PITFALL007` error | match |
| Missing required fields | errors | `PITFALL012` errors | match |
| Duplicate local ID | error | `PITFALL010` error | match |
| Multiline fields and legacy aliases | no errors or warnings | no errors or warnings | match |
| Repository traversal | rejected by containment check | `PITFALL005` error | Rust adds retained coverage |
| Compact invariant table | no errors | typed table entry, no errors | match |

## Adopter Outcomes

| Repository | Registry rows | Entries | Python errors / warnings | Rust errors / warnings |
|---|---:|---:|---:|---:|
| ICELINES | 2 | 34 | 0 / 40 | 0 / 40 |
| BISECT | 10 | 58 | 0 / 14 | 0 / 14 |
| FERRIS | 1 | 12 | 0 / 12 | 0 / 12 |
| PROOF | 5 | 46 | 0 / 32 | 0 / 32 |

The warning concentration is useful evidence rather than migration failure.
Focused legacy pitfall catalogs often inherit domain from the document and omit
explicit detection-difficulty prose. FERRIS principles carry decision rules but
not per-entry evidence. PITFALL preserves these documents and reports the gaps
for incremental improvement.

## Deletion Decision

Deferred. Structural result parity is demonstrated, but the Python reference
remains until the adopter commits, final role gate, and replacement
documentation are published.

