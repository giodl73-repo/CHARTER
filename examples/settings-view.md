# Synthetic Example: A Settings View

Fictional project Lantern; no real customer, code, approval or test result.
Convention: PACT draft 0.1. Charter r1 assigns settings storage and validation to
the existing server API. The client renders state. That boundary is inherited.

## VIEW-01 r1

Owner request in fictional issue 14: "Show the current settings in the client."
Interpretation: a read-only view of the existing settings response, loading,
empty and error states. No editing, new endpoint, cache database, or scheduler.
Agreement: confirmed for this synthetic request; delivery: in-progress;
owner acceptance: pending. Actions: local implementation and tests, no deploy.

| Promise | Acceptance observation | Result |
|---|---|---|
| VIEW-01-A1 | View uses existing server response; no independent settings authority | not-demonstrated |
| VIEW-01-A2 | Loading, empty, failure and populated states are visible | not-demonstrated |
| VIEW-01-A3 | No mutation request is sent by this view | not-demonstrated |

## A1: Proposed Amendment

Discovery: the existing response lacks a desired display label. The agent
proposes a server response extension. This would change the no-new-server-work
boundary and needs an owner decision. It is not authorized by the original UI
request. A new label test alone would not supply that decision.

Possible dispositions: keep the existing identifier in this view; confirm a
bounded schema amendment with the server owner; or open a separate linked pact.
No option has been selected in this example. The agent may continue unaffected
loading/error-state work while the disputed label change is pending.

## Evidence To Collect

Bind native view/API observations to the exact source and pact revision. A path
inventory can flag server changes, but cannot prove that all client logic is
read-only. A UI test might miss a background write; name that limit and choose
the appropriate observation. Report results without inventing executed tests.
