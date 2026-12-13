# Workbench contract

The project catalog identifies the project, source, browser entry point, and owning workspace. Use consistent project navigation, standalone and source links, and an explicit engine loading or failure status.

A workbench owns its Rust/WASM module, fixtures, inputs, result schema, and provenance. Preserve share URLs and source or result downloads. Test startup, a representative interaction, and any changed deployment routes before retiring the old source.

## Accept a real project workflow

Use a maintained project fixture that exercises the published engine or artifact.
In the [project acceptance record](repo-setup.md), name the entry point, fixture,
expected domain outcome, tested source and release revisions, environment,
commands, and observed evidence. Record these checks for a browser release:

- Open the shared launcher and the standalone URL. At mobile width, use the
  keyboard to reach the primary action and inspect the result.
- Observe the runtime reach readiness and complete the named task. For a
  worker or WASM release, exercise the compiled engine through the public UI.
- Exercise a supported failure and recovery. Preserve the draft where
  supported, and invalidate stale results and downloads when inputs change.
  Verify one promised export or handoff against the recovered result.

An embedded workbench that declares `engineStatus: true` sends the launcher's
`portfolio.workbench.status.v1` message with its project ID and `ready` after
the first usable result, or `error` on startup failure. Send to the registered
launcher origin and keep inputs and results out of the message. Retain
standalone status and recovery controls.

[SCENARIUM's acceptance record](../projects/acceptance/scenarium.md) shows a
comparison, rejected input, recovery, and exact output. For source-only
projects, use the [deliverable-specific checks](repo-setup.md#pick-the-check-that-fits-the-deliverable)
with the actual command, artifact, or source inspection path.
