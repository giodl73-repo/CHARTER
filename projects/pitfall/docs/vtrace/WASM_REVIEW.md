# Active supplied-repository portability review

This additive review leaves the historical V1/adopter/Python-deletion fixed points
intact. `context/waves/2026-11-02-private-wasm/WAVE.md` controls PITFALL-WASM-001..004
and maps them to existing requirements/interfaces/CR rules. No new doctrine type,
required field, migration, central catalog, test execution or native CLI command.

## Preserved behavior and evidence

The original `validate_repository(&Path)` signature and root canonicalization are
retained. Only is-file/read-text/path resolution dispatch changes; native delegates
directly to the original filesystem operations. Shared lexical containment is
factored from, not substituted for, native canonical/symlink checks. The foundation
guard mechanically reverses this reviewed IO seam and verifies the original full
core checksum, protecting every original parser/model/validation/test body. It
also guards 47 original file bodies and the raw frozen CLI control hash; README
and .gitignore are two explicitly mutable entry docs among 50 baseline files.

Before the factor, 31 original file-tree cases were captured twice in both native
CLI formats (62 outputs, stderr/exit). Raw original output is retained; only JSON
root and the human OK root are relocated to `/workspace` in separate expectations.
No finding, entry, field, raw/typed status, ordering or other byte is normalized.
All fourteen current finding codes appear in retained cases: PITFALL001..010,
PITFALL012 and PITFALL101..103. The original CLI still matches both formats; the
portable backend matches all 31 complete JSON reports and the adapter matches all
62 relocated native export strings and native exits.

Windows native validation passes 14 tests (11 original plus three portable) and
all eight Python reference tests. Linux core CI
[41581941943](https://github.com/giodl73-repo/PITFALL/actions/runs/41581941943)
passes at `8858d413`, with 15 Rust tests including the native symlink outside-root
refusal and canonical-alias duplicate check. Every original registry dependency
version/checksum (15) remains present in the standalone lockfile. The original
native Cargo files, CLI/Python, specification/history, self-doctrine, roles and
license remain unchanged. Root workspace still has two crates; a standalone
private transport/build crate avoids coupling native users to browser bindings.

Actual Node/WASM executes 64 complete outcomes after adding a whole-report guard
case (31 original repositories + 33 admission/transport controls). Three raw stdin
cases require explicit exit 2; reports preserve native 0/1 and malformed internal
response exits 3. No caught input error becomes process success or partial output.
The amplification control must specifically reach `ReportLimit`, not merely fail
an earlier input guard. Windows WASM SHA-256 is
`5dc77862d77a0df0c65e3688a1f3de7020e034f88f3a07f4064c6c1c7ebe4464`
(1227227 bytes); the earlier Linux checkpoint is 1227091 bytes. Both inspect the
actual memory section for a 64 MiB maximum. Binary identity across platforms/build
directories is not claimed. Native regex Unicode behavior remains enabled; the
proposed 2 MiB runtime budget reflects measured code, not reduced semantics.

## Simulated role findings

These are AI-simulated lenses, not claims of outside/human approval.

| Role/lane | Finding and disposition |
|---|---|
| Doctrine Steward / Adopter Advocate | Same triad, local wording/IDs/statuses, placement and retained solved/superseded memory; no schema growth or adopter edits. |
| Evidence Auditor / Boundary Authority | Source declarations remain source declarations. Unknown local status is preserved, not guessed. No proof, certification, history audit, authority or adoption claim. |
| Validation Engineer | Full original controls plus actual WASM and native filesystem checks pass at their stated checkpoints; full source and final package are checked before workflow upload. |
| Safety Privacy | Portable backend performs no ambient host IO or link fetch; native host checks stay native. Bound bytes/files/paths/lines/outputs/memory; explicit refusals remain distinct from native findings. |
| Integration Custodian | Public native entry signature stays compatible; no workflow/provider/downstream dependencies. Standalone JSON/WASM transport pins are separate, with every original checksum preserved. |
| Source Custody | Original MIT/prior grants and source bodies stay intact; private access is not public authorization. Exact Git source/modes, original dependency/runtime notices and outside-Git replay are implemented and pass the stated Windows checkpoint. |
| Configuration Experience | A useful UI must expose the actual index and linked files, derived report versus editable source, and exact original/current file trees. The 24 browser cases and reviewed desktop/mobile layouts cover this gate. |
| Simplicity Skeptic | One private IO seam and bounded supplied-file backend; no native crate proliferation, central service or Python deletion. Existing Rust regex/serde remain; dependency-free Python reference is retained. |

## Concrete native-only boundary

The supplied model is an exact-case ordinary regular-file tree, not an OS.
Missing means absent from supplied data; it does not assert host absence. Symlinks,
permissions/races, native aliases and actual checkout identity remain native-only.
Owner PITFALL, revisit on a browser filesystem-access adapter proposal. Unsupported
drive/UNC/device/case-alias/ambiguous trees are refused, not silently repaired.
Invalid UTF-8 for indexed files retains native read findings; it is not dropped
to manufacture a clean report. Native root/path metadata is not authenticated.

## Delivery gates

The private workflow rebuilds native/Python/CLI/WASM, runs 24 browser cases,
packages complete exact Git source/modes and original notices, rebuilds that ZIP
outside Git, and tests the final package in 24 fresh browsers. It checks actual
private metadata before build and upload. Success-only artifacts expire in 90
days. The baseline implementation, source-custody and access boundaries remain
separate from actual run evidence: authenticated downloaded-artifact bytes/fresh
browsers and merged-main qualification must be recorded for each delivery in
TRACKER's corresponding private-workbench snapshot. A workflow file alone does
not establish those checks. Source, WASM and notices are independently linked.

## Development UI evidence

Windows Chromium now passes 24 browser cases, including all 64 complete native
worker outcomes. This evidence supersedes UI-implementation-pending status at
its stated development checkpoint. Multi-file editing, rename/add/remove/restore,
explicit relative-path selection, raw JSON shape refusal without dropping fields,
duplicate path slots and distinct namespaces are covered. Opaque invalid UTF-8
remains supplied for native read findings; BOM/CRLF and exact original/current
tree/file bytes survive selection/check/edit/restore. Native JSON/human strings
remain independently exportable. Whole-report refusal clears prior results.

Privacy/inert text, reload, keyboard/390px, unavailable WASM, startup/compute and
file/example deadlines, cancellation and stale input/worker suppression pass.
Desktop and 390px screenshots were reviewed; mobile tables render as labelled
cards, retaining owner/raw/typed status context rather than compressing it away.
The app reads only explicitly selected file objects; the Rust portable backend
does not inspect ambient host paths. Rust validates imported bundle shape before
the editor adopts it. Large qualification vectors stay in test-runner cache and
are sent directly to the actual worker; they do not load in the reader startup.

Windows source checkpoint `42eb865f` verifies all 83 Git source blobs/modes,
47 unchanged original Git blobs, the reversible core guard and raw frozen hash.
The complete source replay passes 14 native tests, eight Python tests, 62 CLI
exports, 64 actual native/WASM outcomes, three raw stdin refusals and 24 browser
cases. A separate packaged check verifies all 86 served files and another 24
fresh browsers. Runtime is 1266808 bytes; original MIT, 27 Cargo records and 12
Rust notices are included. Desktop/390px navigation-to-ready observations were
807/101 ms; check-to-render was 71/76 ms on fresh Windows headless Chromium,
loopback, no throttling, a four-file/three-entry example. These include automation
latency and are not physical-device performance guarantees. Later exact run and
merged-main artifact evidence remains a separate snapshot record. No publication/
deletion, adopter or domain-authority gate is closed by UI or delivery checks.
