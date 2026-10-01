# PACT Invariants

## PACT-I-01: No Agent-created Consent

**Status:** OPEN
**Claim:** A confirmed pact, amendment or accepted delivery has applicable owner
or explicitly delegated decision provenance, not just an agent's assertion.
**Why it matters:** Self-confirmation hides the misunderstanding PACT addresses.
**Enforcement:** Documentary review only; no authentication or enforced agent gate.
**Test required:** docs/scenarios.md S3, S5 and S8; real adversarial use pending.

## PACT-I-02: No Silent Authority Transfer

**Status:** OPEN
**Claim:** An adopted pact does not silently change charter ownership, repository
permissions, disclosure rights, or native test authority.
**Why it matters:** Cross-repo convenience can become unauthorized scope expansion.
**Enforcement:** SPEC.md sections 1-2 and binding boundaries; procedural review.
**Test required:** docs/scenarios.md S6, S10 and S13; no automatic enforcement.
