# PACT

**Agree on the work. Check what was delivered.**

PACT is a portable `.pact` convention for human-agent work agreements. Preserve
the request, make boundaries explicit, record amendments, and compare the result
with the promises. It works with any language and does not require a service.

Status: draft 0.1, locally reviewed foundation. PACT is its own first adopter;
reduced rework and cross-agent reliability are not yet demonstrated.
This is a work-agreement convention, not the unrelated Pact consumer-driven
API testing ecosystem. No affiliation or naming exclusivity is claimed.

## Start Small

1. Read the [convention](SPEC.md) and [adoption guide](docs/adoption.md).
2. Add a [.pact/CHARTER.md](skills/pact/assets/CHARTER.md) or point to an existing
   charter. A project can span repositories; do not duplicate its authority.
3. Start one [work pact](skills/pact/assets/WORK.md) for a bounded outcome.
   A short, explicit request can already authorize that exact work. Ask about
   material ambiguity, not every implementation detail.
4. Review changes against it. Propose amendments before crossing its boundaries.
5. Attach exact evidence and leave unmet promises visible.

```text
.pact/
  CHARTER.md
  work/
    001-settings-view.md
```

Use the self-contained [PACT skill](skills/pact/SKILL.md) with an agent that
supports local skills, or read it directly. Adoption and platform-specific
installation are separate; this repository does not change global settings.

## The Model

| Term | Meaning |
|---|---|
| Project | The continuing endeavor, not an authorization to do everything on its roadmap |
| Charter | Durable purpose, constraints, and responsibility boundaries |
| Pact | One agreed, bounded outcome, potentially spanning repositories |
| Amendment | A proposed or confirmed change to identified promises |
| Evidence | Observations about delivery, with revision and limits |
| Acceptance | The owner's decision, distinct from an agent's delivery report |

A pact is a working agreement, not a legal contract, security boundary, or
proof that an agent will obey. Its value is making disagreement and drift
visible while they are still inexpensive to address.

## Inspect, Test, Enforce

[Language bindings](docs/bindings.md) are a designed extension point, not
implemented software. Rust, TypeScript, C#, and other ecosystems can use their
native tools to investigate structure, execute declared tests, or gate a bounded
constraint. An annotation names a promise; it does not prove it. Future
PACT-owned executable tooling will be Rust; no Python dependency is required.

## Reuse Existing Work

- [VTRACE](https://github.com/giodl73-repo/VTRACE) owns mission-to-evidence
  traceability. A pact can reference an existing work package.
- [ROLES](https://github.com/giodl73-repo/ROLES) owns review lenses.
- [PITFALL](https://github.com/giodl73-repo/PITFALL) owns durable doctrine.
- OXIGEN remains a separate architecture/convention research effort; PACT has
  no runtime dependency on it and imports no private research artifacts.

See the [synthetic example](examples/settings-view.md), [challenge cases](docs/scenarios.md),
[founding pact](.pact/work/001-foundation.md), [product plan](PRODUCT_PLAN.md),
and [review record](docs/vtrace/REVIEW.md).

## License

MIT for the convention, templates, skills, examples, ordinary technical
documentation, and any original software. See [LICENSE](LICENSE).
Adopting PACT grants no rights to the adopter's source, pacts, or private evidence.

## Contributing

Read [AGENTS.md](AGENTS.md). Open a bounded proposal with a concrete task and
counterexample. Contributions use MIT; do not submit private source or evidence
without disclosure rights. Do not label a filled template as measured benefit.
