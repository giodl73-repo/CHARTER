# FRAMES

FRAMES retrieves familiar analogies for coordination, status, and operational
decisions. Each entry records a suggested action, an evidence boundary, and a
failure mode. Treat a result as a heuristic and check whether the analogy's
authority model and constraints fit the actual situation.

## Quickstart

From the CHARTER root:

    cargo run --locked --manifest-path projects/frames/Cargo.toml --example coordination

The example chooses **Four-way stop** for peer teams sharing constrained
attention. It prints the action cue, evidence boundary, and failure mode.

## Public scope and review

This source-only edition contains the Rust engine and four generic traffic
examples. The review catalog is empty. The private research catalog and
historical workbench builds remain in the original private repository.
The project follows CHARTER's [review panel](../../.roles/ROLE.md) and
[integration contract](../../PROJECT_INTEGRATION.md). See the [original
license notice](LICENSE) for software and content terms.

Source snapshot: 4e70b9dca124b33ba4ed0b06b2c0b0acb01f630b. The public intake changed the embedded catalog
and fixtures while retaining the engine's scoring and filtering code.
