# PACT Pitfalls

## PACT-PF-01: Agreement Rewritten To Match Output

**Status:** OPEN
**Domain:** Agent-assisted work.
**Pattern:** The author replaces the original outcome with what was implemented.
**Detection difficulty:** The latest document and passing tests agree with each other.
**Countermeasure:** Separate request and interpretation; retain prior revisions
and explicit proposed/confirmed amendments with decision provenance.
**Test required:** docs/scenarios.md S1, S3 and S8; procedural defense only.

## PACT-PF-02: A Charter Becomes Blanket Permission

**Status:** OPEN
**Domain:** Multi-project and cross-repository work.
**Pattern:** An agent implements a roadmap or crosses an owner boundary merely
because the charter describes it.
**Detection difficulty:** The new work appears aligned with broad product goals.
**Countermeasure:** Name a bounded active pact, participants and consequential
actions; resolve ownership conflicts before affected work.
**Test required:** docs/scenarios.md S6, S10, S11 and S13.

## PACT-PF-03: Metadata Or Tests Become A Truth Certificate

**Status:** OPEN
**Domain:** Evidence collection and language bindings.
**Pattern:** A valid annotation, old receipt or passing authored test is reported
as full intent satisfaction or owner acceptance.
**Detection difficulty:** Precise-looking output conceals coverage and freshness limits.
**Countermeasure:** Bind result to promise/source revisions, actual assertions,
negative controls, unsupported states and separate owner acceptance.
**Test required:** docs/scenarios.md S4, S5 and S9; no executable binding exists.

## PACT-PF-04: Agreement Process Costs More Than The Task

**Status:** OPEN
**Domain:** Routine development and repeated agent interactions.
**Pattern:** Every prompt generates a long template, duplicate records and approval loops.
**Detection difficulty:** Completed forms look like progress.
**Countermeasure:** Short-path agreements, reuse existing authority and measure
total effort against ordinary practice before expanding tooling.
**Test required:** docs/scenarios.md S2 and S14; real-task comparison pending.
