# Language Binding Design

Status: proposed extension point, no executable bindings or frozen wire schema.
This design is authorized by PACT-001 amendment A1. PACT works without it.

## Three Different Jobs

| Mode | Question | Example | Claim limit |
|---|---|---|---|
| Investigate | What does this code appear to do or depend on? | Rust/Cargo package graph or TypeScript import graph shows new client dependencies | Observed structure, not runtime placement or intent satisfaction |
| Test | Does this observation support a named promise in this configuration? | Existing native test exercises invalid-input rejection and preserved valid behavior | Only assertions executed on the named source/configuration |
| Enforce | Can a specific prohibited condition be rejected at a named gate? | Compiler rejects an invalid type use; CI blocks a forbidden dependency edge | Only that property and gate, not all edits, runtime effects, or the entire pact |

Rust can use native types, compile-fail fixtures, Cargo metadata, tests, and
Clippy. TypeScript can use compiler diagnostics, import-boundary checks and its
native test runner. C# can use analyzers, attributes, compiler diagnostics and
native tests. These are candidate mechanisms, not shipped adapters.

## Promise To Evidence

A binding design must identify:

- project and pact ID/revision, promise ID, and owning repository;
- source symbols/paths, exact source baseline and evaluated diff/commit;
- mode, native tool/version, configuration/features/target, and trust boundary;
- expected observation and a counterexample that would fail;
- actual result, including unavailable/skipped/stale, and coverage limitations;
- evidence reference, with disclosure classification retained by its owner.

Use external mappings first. Comments and native attributes may name stable
promise IDs where that improves maintenance; do not require every function to
carry a work contract. A comment is a reference, not compiler enforcement. Rust
does not gain arbitrary semantic checking merely by adding an attribute macro.

Example, not machine-readable API: `UI-014/A1 -> existing settings view test ->
one read operation, no writes -> evaluated at commit X using tool/config Y`.
The check would not establish that the UX is understandable or that every
possible write path is absent. Those require their own review or bounded checks.

## Execution And Enforcement Safety

Pact text and result artifacts are untrusted inputs, never executable authority.
Do not execute a command copied from a pact without normal workspace review and
tool authorization. A future runner must not auto-install dependencies, enable
macros/build scripts, grant network access, or execute consumer code merely to
inspect it. Safe read-only inventory and authorized build/test execution are
separate operations. No current runner exists.

An adopted gate must specify how failures and unavailable checks are handled;
neither can count as a pass. Blocking that gate does not block every possible
agent edit or external action. Claims must name the covered surface and bypasses.
Do not require signed approvals, attestations or centralized storage unless a
separately scoped need establishes their value.

## First Experiment Gate

Choose one actual recurring promise, one language, and an existing native check.
Freeze the observation and a negative control before implementing the adapter.
Compare against direct native tooling, including setup and false alarms. Prove
that stale evidence, missing checks and unsupported analysis cannot turn green.
Only then consider a Rust binding CLI or structured result schema under a new
pact. Enforcing declared facts is not enforcing human intent.
