# PITFALL

**Engineering principles, invariants, and structural failure memory.**

## Private supplied-repository workbench

The [Rust/WASM workbench](browser/doctrine-workbench/BUILD.md) checks a supplied
regular-file tree using the existing registry, heading/table, required-field,
status and retention rules. Native filesystem checks retain their original
backend. The portable profile uses logical root `/workspace` and does not inspect
host symlinks, permissions or aliases. Findings and raw/typed statuses preserve
owner declarations; structural checks do not prove doctrine, evidence or review.

Actual repository visibility is private. No public source/Pages/visibility change
is authorized. Download a successful main run's private Actions artifact and
serve it on loopback using the build guide. It contains the multi-file editor,
independent source/report exports, full source ZIP and original notices. The
workflow rebuilds the delivered source outside Git and checks the final package
in real browsers before uploading. See the [controlled wave](context/waves/2026-11-02-private-wasm/WAVE.md)
and [active VTRACE review](docs/vtrace/WASM_REVIEW.md). The Python reference and
its publication/deletion gate remain unchanged.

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
Portfolio adoption later expanded to 92 indexed repositories, 1478 doctrine
entries, and 529 pitfall entries. The most common pitfall families are
validation/proof gaps, dependency or consumer ownership drift, claim/authority
overreach, review/governance drift, schema/contract drift, evidence custody
drift, synthetic evidence overclaim, AI grounding boundaries, scale overclaim,
security/privacy/safety side effects, and user-mode configuration failures.
The August 2026 configuration-experience catch-up added or confirmed repo-local
entries across PROOF, WITNESS, STEWARD, LATTICE, FLETCH, SIGNALS,
Formarium/LEXICON, SCENE, PROSE, SCORE, AMAZE, KILN, and RUNE.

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
cargo run -q -p pitfall-cli -- C:\path\to\repository
cargo run -q -p pitfall-cli -- C:\path\to\repository --format json
```

The CLI returns nonzero when errors are present. Its JSON report exposes typed
registry entries, doctrine entries, statuses, and structured findings for tests
and other local tooling. Validation is deterministic and does not use the
network.

The dependency-free Python reference remains available during the Rust parity
period:

```powershell
python tools\check_pitfall.py C:\path\to\repository
```

It will be removed only after the Rust checker passes self-validation, retained
fixture parity, the four representative adopter pilots, and the PITFALL role
gate.

Start with:

- [`SPEC.md`](SPEC.md) for the normative V1 contract;
- [`docs/adoption-guide.md`](docs/adoption-guide.md) for incremental adoption;
- [`docs/vtrace/`](docs/vtrace/) for requirements, traceability, and validation;
- [`research/portfolio-doctrine-study.md`](research/portfolio-doctrine-study.md)
  for the evidence behind the convention and portfolio-scale pitfall taxonomy;
- [`research/adopter-pilot.md`](research/adopter-pilot.md) for the four-repository
  parser and adoption results;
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
