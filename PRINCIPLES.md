# PITFALL Principles

## PT-P-01: Local doctrine remains locally owned

Repositories own the meaning, identifiers, evidence policy, and publication of
their doctrine. PITFALL owns only the shared convention.

**Decision rule:** Reject central catalogs that become authoritative over local
semantics.

**Evidence:** The portfolio examples retain repository-specific domains,
identifiers, and review policies despite sharing the same three doctrine forms.

**Status:** ACTIVE

## PT-P-02: Positive and negative knowledge belong together

Principles explain preferred choices while pitfalls preserve how those choices
fail. Neither is a complete engineering memory alone.

**Test:** Can an adopter find both the intended decision posture and the known
ways it breaks?

**Status:** ACTIVE

## PT-P-03: Invariants must be falsifiable

An invariant names a property that can be evaluated as true or false. Goals and
aspirations belong in principles or plans.

**Decision rule:** Rewrite any invariant that cannot identify a violating state.

**Evidence:** ICELINES and PROOF distinguish executable or believed properties
from general design guidance through explicit claim and status fields.

**Status:** ACTIVE

## PT-P-04: Evidence state must remain honest

Formatting does not turn belief into proof. Open, enforced, partial, and verified
states remain distinct.

**Test:** Could a reader tell exactly what mechanism or test supports the claim?

**Status:** ACTIVE

## PT-P-05: Preserve solved failures

A solved pitfall is institutional memory connecting a failure class to structural
prevention and regression evidence.

**Decision rule:** Supersede or solve entries; do not delete them merely because
the current implementation passes.

**Evidence:** ICELINES, BISECT, MDPath, and PROOF retain solved pitfalls with
their structural solution and regression references.

**Status:** ACTIVE

## PT-P-06: Stable IDs outlive prose

Entry wording may improve, but identifiers remain stable so tests, reviews, and
decisions can link to doctrine.

**Test:** Do references survive a heading rewrite or document reorganization?

**Status:** ACTIVE

## PT-P-07: Adoption must be incremental

Existing doctrine should be indexed in place before teams are asked to rewrite
or relocate it.

**Decision rule:** Prefer a link and an honest gap over a migration that destroys
history or local voice.

**Evidence:** The `.pitfall/PITFALL.md` registry and checker resolve doctrine
files outside `.pitfall/`, including the test fixture's
`design/PITFALLS.md`.

**Status:** ACTIVE

## PT-P-08: Promote only repeated forms

PITFALL adds artifact types only after multiple repositories demonstrate a stable,
distinct contract.

**Test:** Is the proposed type repeated, semantically distinct, and cheaper to
standardize than to leave local?

**Status:** ACTIVE
