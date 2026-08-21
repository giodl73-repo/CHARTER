# PITFALL Invariants

## PT-I-01: Every indexed doctrine path resolves

**Claim:** Every file linked from `.pitfall/PITFALL.md` exists inside the repository.

**Why it matters:** A portable index that points to missing doctrine is false
discoverability.

**Test:** `tests/test_check_pitfall.py::test_valid_repository_passes` and
`test_missing_linked_file_fails`.

**Status:** VERIFIED

## PT-I-02: Every indexed document has entries

**Claim:** A registered principles, invariants, or pitfalls document contains at
least one stable entry ID.

**Why it matters:** Placeholder files must not appear as active doctrine.

**Test:** `tests/test_check_pitfall.py::test_entry_contract_failures_are_reported`.

**Status:** VERIFIED

## PT-I-03: Entry identities are unique within a namespace

**Claim:** The pair `(namespace, entry ID)` occurs at most once across a local
PITFALL registry.

**Why it matters:** Reviews and tests require an unambiguous target.

**Test:** `tests/test_check_pitfall.py::test_duplicate_ids_fail`.

**Status:** VERIFIED

## PT-I-04: The checker does not require network access

**Claim:** Validation reads only the repository path supplied by the caller.

**Why it matters:** Doctrine must remain usable in CI, offline worktrees, and
private repositories.

**Enforcement:** `tools/check_pitfall.py` uses only Python's standard library and
local paths.

**Evidence:** `python -m unittest discover -s tests -v` runs the checker fixtures
without packages or network access.

**Status:** ENFORCED

## PT-I-05: Local doctrine files do not need to move

**Claim:** Registry paths may point anywhere inside the adopting repository.

**Why it matters:** Adoption must not rewrite established repository history or
ownership boundaries.

**Test:** The valid checker fixture links from `.pitfall/PITFALL.md` to
`design/PITFALLS.md`.

**Status:** VERIFIED
