# PACT membership and acceptance

This host-owned record points to the [project entry point](../pact/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Trace `VIEW-01-A3` in the [settings-view example](../pact/examples/settings-view.md) to Evidence To Collect and read the recorded owner state. | The promise, evidence, and owner decision can be identified separately. | The no-mutation promise is `not-demonstrated`. The example calls for native observations bound to the source and pact revision. The fictional agreement is confirmed and owner acceptance is pending. |
| One failure and recovery | Apply [challenge S9](../pact/docs/scenarios.md) to `VIEW-01-A3` when a binding cannot observe a dynamic call. Return to Evidence To Collect. | The unsupported check leaves the promise open and the example identifies the evidence still needed. | A UI check could miss a background write. The replay retained `not-demonstrated` and identified a native view/API observation that would cover the write path. The proposed server extension still needs an owner decision. |

Tested revision: `42e85097b6114fbc27896e325aab34e9eecdb368`.
Reviewer and review date: Manual convention replay, December 15, 2026.
Decision and open evidence: The source walkthrough passed. The example
is fictional. Runtime enforcement, consumer adoption, and owner
acceptance of the fictional delivery remain open.
