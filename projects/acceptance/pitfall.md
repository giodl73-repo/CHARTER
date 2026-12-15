# PITFALL membership and acceptance

This host-owned record points to the [project entry point](../pitfall/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | From `projects/pitfall`, run `cargo run --quiet --locked -p pitfall-cli -- . --format json`. | The checker parses the registry and reports its findings. | The CLI returned three registry entries and zero findings. |
| One failure and recovery | Copy the registry and its three doctrine files. Remove the first Pattern field from the copied PITFALLS.md, run the CLI against the copy, restore the file, and rerun. | The changed copy reports the missing field and the corrected copy clears that finding. | The CLI returned nonzero with PITFALL012. The restored copy returned zero findings. |

Tested revision: CHARTER `9d8f391d24544a76f09f2efd3d4747ebd9023603`, PITFALL tree `bae19aae9e0d2a81ea36cbb7cfd2d77442924d6f`.
Reviewer and review date: Automated acceptance replay, 2026-12-15 on Windows.
Decision and open evidence: The native fixture covers registry self-validation and a required doctrine field diagnostic.
