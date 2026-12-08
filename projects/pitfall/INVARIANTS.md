# PITFALL Invariants

## PT-I-01: Every indexed doctrine path resolves

**Claim:** Every file linked from `.pitfall/PITFALL.md` exists inside the repository.

**Why it matters:** A portable index that points to missing doctrine is false
discoverability.

**Test:** Python reference tests plus Rust
`valid_repository_is_typed_and_clean` and `missing_linked_file_is_structured`.

**Status:** VERIFIED

## PT-I-02: Every indexed document has entries

**Claim:** A registered principles, invariants, or pitfalls document contains at
least one stable entry ID.

**Why it matters:** Placeholder files must not appear as active doctrine.

**Test:** Python `test_entry_contract_failures_are_reported` and Rust
`missing_fields_are_reported`.

**Status:** VERIFIED

## PT-I-03: Entry identities are unique within a namespace

**Claim:** The pair `(namespace, entry ID)` occurs at most once across a local
PITFALL registry.

**Why it matters:** Reviews and tests require an unambiguous target.

**Test:** Python `test_duplicate_ids_fail` and Rust
`duplicate_ids_are_reported`.

**Status:** VERIFIED

## PT-I-04: The checker does not require network access

**Claim:** Validation reads only the repository path supplied by the caller.

**Why it matters:** Doctrine must remain usable in CI, offline worktrees, and
private repositories.

**Enforcement:** `pitfall-core` and `tools/check_pitfall.py` read only local
paths; neither contains a network client.

**Evidence:** Both Rust and Python suites run the checker fixtures without
network access.

**Status:** ENFORCED

## PT-I-05: Local doctrine files do not need to move

**Claim:** Registry paths may point anywhere inside the adopting repository.

**Why it matters:** Adoption must not rewrite established repository history or
ownership boundaries.

**Test:** The fixtures and four adopter pilots link from `.pitfall/PITFALL.md`
to existing doctrine paths, including compact invariant tables.

**Status:** VERIFIED

## PT-I-06: Solved Pitfalls Keep Retention Anchors

**Claim:** Solved and superseded pitfall entries keep a test, evidence link, or
translation/supersession note that explains why the failure memory remains
usable.

**Why it matters:** A solved status without retained evidence becomes cleanup
theater and invites the same failure class to return during rewrites.

**Test:** Rust `solved_pitfalls_without_retention_anchor_are_warned` and
`superseded_pitfalls_can_keep_translation_notes`; Python
`test_solved_pitfall_without_retention_anchor_warns` and
`test_superseded_pitfall_translation_note_preserves_memory`.

**Evidence:** `PT-PF-04`, `docs/solved-memory-retention.md`, and validator
warning `PITFALL103`.

**Status:** VERIFIED
