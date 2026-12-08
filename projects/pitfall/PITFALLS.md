# PITFALL Pitfalls

## PT-PF-01: Principles collapse into slogans

**Pattern:** A repository records admirable statements that cannot reject a
choice or be tested against a real decision.

**Domain:** Principle catalogs and engineering handbooks.

**Why it is hard to catch:** The prose sounds correct and attracts consensus.

**Structural solution:** Require a decision rule or falsifiable test for every
principle.

**Status:** SOLVED

**Test:** `tools/check_pitfall.py` rejects principles without either field.

## PT-PF-02: Invariant status inflation

**Pattern:** A believed property is labeled verified even though no test or
structural enforcement protects it.

**Domain:** Reliability, compatibility, and correctness claims.

**Why it is hard to catch:** The property may hold in all examples seen so far.

**Structural solution:** Separate OPEN, ENFORCED, VERIFIED, and PARTIAL states and
require the evidence field appropriate to each.

**Status:** MITIGATED

**Test:** The checker requires a status and a test or enforcement field, but
semantic truth remains a review responsibility.

## PT-PF-03: Pitfall catalogs become bug diaries

**Pattern:** Entries describe isolated incidents without extracting the reusable
failure mechanism or structural prevention.

**Domain:** Retrospectives and troubleshooting notes.

**Why it is hard to catch:** Incident detail creates an impression of rigor.

**Structural solution:** Require pattern, domain, detection difficulty,
countermeasure, status, and evidence.

**Status:** SOLVED

**Test:** `tools/check_pitfall.py` validates the minimum pitfall fields.

## PT-PF-04: Solved knowledge is deleted

**Pattern:** Teams remove an entry after fixing the current implementation, so a
later rewrite reintroduces the same failure class.

**Domain:** Long-lived systems and architecture migrations.

**Why it is hard to catch:** Cleanup appears to reduce stale documentation.

**Structural solution:** Retain SOLVED and SUPERSEDED entries with current tests
or translation notes.

**Status:** MITIGATED

**Countermeasure:** Review policy and Git history still catch actual deletion,
while the Rust checker and Python reference checker warn surviving solved or
superseded pitfalls that lack retention evidence, a test, or a translation note
with `PITFALL103`.

**Test:** Rust `solved_pitfalls_without_retention_anchor_are_warned` and
`superseded_pitfalls_can_keep_translation_notes`; Python
`test_solved_pitfall_without_retention_anchor_warns` and
`test_superseded_pitfall_translation_note_preserves_memory`.

**Evidence:** `docs/solved-memory-retention.md`, `SPEC.md`,
`docs/adoption-guide.md`, `INVARIANTS.md` `PT-I-06`, and ICELINES explicitly
retaining SOLVED and SUPERSEDED entries as institutional memory.

## PT-PF-05: The standard absorbs local semantics

**Pattern:** A shared convention evolves into a central approval system or
universal doctrine catalog.

**Domain:** Cross-repository governance.

**Why it is hard to catch:** Centralization initially improves consistency.

**Structural solution:** Keep local owners in every registry row and limit PITFALL
to structure, lifecycle, templates, and validation.

**Status:** MITIGATED

**Test:** The specification's ownership and non-goal clauses are reviewed by the
Adopter Advocate.
