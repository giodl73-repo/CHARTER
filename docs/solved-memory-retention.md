# Solved Memory Retention

This boundary mitigates `PT-PF-04`.

Solved and superseded pitfalls are retained because their value is not only the
current bug fix. They preserve the reusable failure mechanism, the structural
countermeasure, and the evidence or translation note a future maintainer needs
when the implementation is rewritten.

## Retention Rule

A pitfall entry with `SOLVED` or `SUPERSEDED` status remains useful only when it
keeps at least one retention anchor:

- `Test` or `Test required` names executable regression evidence;
- `Evidence` names proof, review, or retained implementation evidence;
- `Superseded by`, `Translation note`, `Migration note`, or `Replacement` names
  how the failure memory moved to a newer architecture.

The Rust checker emits warning `PITFALL103` when a solved or superseded pitfall
lacks one of those anchors. The Python reference checker emits the same warning
text during the parity period.

## What This Does Not Prove

The checker cannot prove that an entry was never deleted from Git history. That
remains a review responsibility. The validator instead prevents surviving
solved or superseded entries from becoming empty victory labels without the
evidence needed to preserve the lesson.
