# Adopting PITFALL

## 1. Index before rewriting

Create `.pitfall/PITFALL.md` and link existing principles, invariants, and pitfalls in
their current locations. Record a local namespace and owner for each document.

## 2. Classify entries by the question they answer

| If the entry answers... | Use |
|---|---|
| How should we decide? | Principle |
| What property must remain true? | Invariant |
| How does this class of system fail? | Pitfall |

Move goals to plans, one-time decisions to ADRs, incidents to postmortems, and
numeric evaluation criteria to rubrics.

## 3. Stabilize identities

Choose a short repository or domain prefix and assign IDs without renumbering
existing entries. Examples: `DP-01`, `FP-04`, `MD-I-03`.

## 4. Make evidence honest

- Add a decision rule or test to principles.
- Add a claim, status, and test or enforcement mechanism to invariants.
- Add a pattern, structural countermeasure, status, and evidence to pitfalls.
- Add domain and detection-difficulty context to new pitfalls; improve legacy
  catalogs incrementally when warnings identify useful gaps.
- Use OPEN or PARTIAL when proof is incomplete.

## 5. Review through local roles

The technical owner checks semantic correctness. An evidence reviewer checks
claims and test links. An adopter or operator checks whether the doctrine helps
real decisions. A simplicity reviewer rejects fields that do not pay for
themselves.

## 6. Validate

```powershell
cargo run -q -p pitfall-cli -- C:\path\to\repository
cargo run -q -p pitfall-cli -- C:\path\to\repository --format json
```

The checker verifies discoverability and structural contracts. It cannot decide
whether a principle is wise, an invariant is true, or a countermeasure is
sufficient.

The Rust parser accepts heading-based entries and compact invariant tables.
Repository-local lifecycle words remain visible in `status_raw`; known PITFALL
terms also receive a typed canonical status.

## Migration examples

- ICELINES can index `design/INVARIANTS.md` and `design/PITFALLS.md` without
  moving either file.
- FERRIS can index `docs/governance/ENGINEERING_PRINCIPLES.md`.
- BISECT can register multiple domain-specific pitfall documents under one
  namespace or separate namespaces.
- PROOF and MDPath can preserve their mirrored doctrine while declaring which
  repository owns each canonical file.
