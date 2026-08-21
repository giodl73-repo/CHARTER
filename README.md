# PITFALL

**Engineering principles, invariants, and structural failure memory.**

PITFALL is a portable repository convention for durable engineering doctrine. It
helps teams state how they decide, what must remain true, and how their systems
are known to fail without moving local knowledge into a central catalog.

| Artifact | Question | Contract |
|---|---|---|
| Principle | How should we decide? | A named rule with a rationale and decision test. |
| Invariant | What must remain true? | A falsifiable property with enforcement and evidence status. |
| Pitfall | How does this class of system fail? | A reusable failure pattern with a structural countermeasure. |

PITFALL was derived from working portfolio examples including ICELINES, BISECT,
FERRIS, PROOF, MDPath, SIGNALS, STACK-AND-TRACK, CERES, HUNT, and STEWARD.

## Adopt PITFALL

Add a local index:

```text
.pitfall/
  PITFALL.md
```

The index links doctrine wherever it already lives. Existing
`design/PITFALLS.md`, `PRINCIPLES.md`, and `design/INVARIANTS.md` files do not
need to move.

Validate a repository:

```powershell
python tools/check_pitfall.py C:\path\to\repository
```

Start with:

- [`SPEC.md`](SPEC.md) for the normative V1 contract;
- [`docs/adoption-guide.md`](docs/adoption-guide.md) for incremental adoption;
- [`research/portfolio-doctrine-study.md`](research/portfolio-doctrine-study.md)
  for the evidence behind the convention;
- [`templates/`](templates/) for copyable documents.

## Ownership

PITFALL owns the convention, templates, lifecycle vocabulary, and checker. Adopting
repositories retain their semantics, identifiers, evidence policy, review
policy, and publication decisions.

PITFALL complements:

- [ROLES](https://github.com/giodl73-repo/ROLES), which owns review lenses;
- [PROOF](https://github.com/giodl73-repo/PROOF), which owns evidence custody and
  document verification;
- [VTRACE](https://github.com/giodl73-repo/VTRACE), which owns
  mission-to-evidence traceability.

## License

MIT. See [`LICENSE`](LICENSE).
