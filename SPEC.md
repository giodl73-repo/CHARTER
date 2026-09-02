# PITFALL Specification

**Status:** V1

PITFALL defines a repository-local convention for principles, invariants, and
pitfalls. It standardizes discovery and minimum evidence fields while leaving
doctrine content under the adopting repository's ownership.

## Required entry point

A conforming repository contains:

```text
.pitfall/
  PITFALL.md
```

`PITFALL.md` explains the local doctrine system and contains a registry table:

```markdown
| Namespace | Type | File | Owner |
|---|---|---|---|
| `runtime` | `principles` | [Principles](../docs/PRINCIPLES.md) | Runtime maintainers |
| `runtime` | `invariants` | [Invariants](../design/INVARIANTS.md) | Runtime maintainers |
| `runtime` | `pitfalls` | [Pitfalls](../design/PITFALLS.md) | Runtime maintainers |
```

Paths are relative to `.pitfall/PITFALL.md`. Doctrine files may remain in existing
locations.

## Shared entry contract

Each entry has:

1. a stable, locally namespaced identifier such as `RT-P-01`, `RT-I-01`, or
   `RT-PF-01`;
2. a concise name;
3. a statement that can affect a decision or evaluation;
4. an owner or owning area discoverable from the index;
5. evidence or an honest status showing that evidence is still absent;
6. history preserved through supersession rather than silent deletion.

Identifiers are local contracts. PITFALL does not allocate global IDs.

### Markdown profiles

The portable heading profile uses an ID and name separated by `:`, `-`, or `—`,
followed by bold field labels. Both `**Claim:** value` and `**Claim**: value`
are accepted, and field values may continue on following lines.

An invariant document may instead use a compact table with `ID`, `Invariant` or
`Claim`, `Status`, and `Notes` columns. `Notes` carries the evidence or
enforcement reference. This profile preserves established tabular catalogs
without manufacturing prose fields.

## Principles

A principle is a durable decision rule. It is not a slogan, feature request, or
description of current implementation.

Each principle includes:

- a statement and rationale;
- a `Decision rule` or falsifiable `Test`;
- consequences for a real choice;
- evidence or provenance when the principle was learned empirically.

Recommended lifecycle:

| Status | Meaning |
|---|---|
| `PROPOSED` | Under review; not yet normative. |
| `ACTIVE` | Governs current decisions. |
| `SUPERSEDED` | Replaced by a linked principle; retained for history. |
| `RETIRED` | No longer applies and has no replacement. |

## Invariants

An invariant states a property that must remain true. Violating an active
invariant is a defect, not an ordinary tradeoff.

Each invariant includes:

- a falsifiable `Claim`;
- why the property matters;
- enforcement or a test reference;
- an evidence status.

Recommended lifecycle:

| Status | Meaning |
|---|---|
| `OPEN` | Stated but not structurally enforced. |
| `ENFORCED` | A type, validator, or boundary enforces it; direct test absent. |
| `VERIFIED` | A passing test would fail if the property were violated. |
| `PARTIAL` | Enforced only on named surfaces with a carry-forward. |
| `SUPERSEDED` | Replaced by a linked invariant. |

An untested invariant is a promise. A verified invariant is a maintained
guarantee.

## Pitfalls

A pitfall describes a reusable class of failure, not merely one bug or incident.

Each stable pitfall includes:

- a `Pattern`;
- a `Structural solution` or `Countermeasure`;
- a status and evidence or test reference.

New entries should also state the affected domain or applicability and why the
failure is difficult to detect. Existing focused catalogs may inherit scope
from their document and may add detection context incrementally; validators
report these omissions as warnings rather than rejecting index adoption.

Recommended lifecycle:

| Status | Meaning |
|---|---|
| `OPEN` | Known failure class with no adequate countermeasure. |
| `MITIGATED` | Operational care reduces risk, but recurrence remains possible. |
| `SOLVED` | Structural prevention exists and evidence exercises it. |
| `SUPERSEDED` | Historical architecture no longer exists; entry remains useful context. |

Lifecycle terms are an interoperability vocabulary, not a central authority.
Validators preserve repository-local status text and provide a canonical typed
status only when the value maps without semantic guesswork.

Solved pitfalls are retained. Their value is the connection between a failure
pattern, structural prevention, and regression evidence.
Solved and superseded entries should keep a retention anchor: `Test`,
`Evidence`, `Superseded by`, `Translation note`, `Migration note`, or
`Replacement`. Validators warn when a surviving solved or superseded pitfall has
none of those fields; actual deletion remains a review and Git-history concern.

## Relationships

- A **principle** guides a choice.
- An **invariant** rejects states that must never occur.
- A **pitfall** explains a recurring path to failure.
- A **rubric** scores an artifact and remains outside PITFALL V1.
- An **ADR** records one decision and remains outside PITFALL V1.
- A **postmortem** records one incident; a repeated lesson may later promote to a
  pitfall.

One item may create another. A pitfall can motivate an invariant; an invariant
can operationalize a principle. Keep the entries separate and link them.

## Conformance

| Level | Requirements |
|---|---|
| Indexed | `.pitfall/PITFALL.md` exists and links at least one doctrine file. |
| Typed | Indexed files declare one of the three V1 artifact types. |
| Stable | Entries have unique stable IDs and required type-specific fields. |
| Evidenced | Entries carry statuses and test, enforcement, proof, or provenance links. |
| Reviewed | Relevant local roles review changes and unresolved dissent remains visible. |

## Non-goals

PITFALL V1 does not:

- centralize repository-specific doctrine;
- define rubrics, ADRs, postmortems, or general knowledge management;
- require existing doctrine files to move;
- turn beliefs into facts through formatting;
- require software beyond Markdown and Git.
