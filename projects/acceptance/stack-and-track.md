# STACK-AND-TRACK membership and acceptance

This host-owned record points to the [project entry point](../stack-and-track/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Follow the [performance example](../stack-and-track/examples/performance-10-to-8.md) from its candidate stack to Illustrative results. | The reader can identify the planned change and recorded outcome. | The illustrative p95 target was 8 seconds. The worked result reached 7.8 seconds from 10.0, a 2.2-second reduction subject to persistence and guardrail checks. |
| One failure and recovery | In the [planning snapshot](../stack-and-track/models/example-performance.json), inspect P-02 and compare it with the results table in the worked example. | The record distinguishes an open result from a realized gain. | The snapshot still has p95 of 10 seconds. P-02 has result state `none` and a null attributed gain. The worked example gives P-02 an illustrative 0.4-second attribution against a 1.0-second prediction. |

Tested revision: `50582618a76c953f420813921028d8fdb1dc99a2`.
Reviewer and review date: Automated fixture replay on Windows, December 15, 2026.
Decision and open evidence: The illustrative result and the open planning
snapshot matched their documented states. From `projects/stack-and-track`,
`pwsh -NoProfile -File tests/check-proof.ps1` accepted the portable model
and rejected the invalid fixture with the expected schema and missing
decisions diagnostics. Independent practitioner usability and software
admission remain open.
