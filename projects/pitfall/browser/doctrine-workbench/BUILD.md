# Private supplied-repository workbench

This workbench shares the original PITFALL Markdown parsers and validation rules.
The native filesystem wrapper keeps canonical root/symlink/IO behavior. The new
backend reads a bounded supplied regular-file byte tree and uses logical root
`/workspace`. It is not a host filesystem or permission/symlink/alias audit.

`original-cli-controls.json` retains 31 twice-captured original repositories in
human/JSON form (62 outputs), stderr and exit. Raw outputs are retained with
their original temporary roots. Separate `relocated_stdout` changes only JSON
`report.root` and human `OK` root to `/workspace`. All other output bytes,
findings, entry/registry order, statuses and fields must match. This explicit
relocation is not raw full-CLI byte identity. Existing native CLI recapture still
compares those complete outputs after the same root-only relocation.

The foundation guard reverses only the reviewed IO factor in the original core
and checks its original checksum. Forty-seven other original bodies are guarded;
README/.gitignore may gain navigation. The CLI, Python reference, original tests,
pins, self-doctrine, specification/history, roles and grants are unchanged. Python
deletion and adopter publication stay behind their original separate gate.

Use Rust 1.95.0 + `wasm32-unknown-unknown`, Python 3.12+, Node 22+ and exact
wasm-bindgen CLI 0.2.127. From the repo root:

```powershell
cargo fmt --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --manifest-path browser/doctrine-workbench/Cargo.toml --check
cargo clippy --manifest-path browser/doctrine-workbench/Cargo.toml --all-targets --locked -- -D warnings
python browser/doctrine-workbench/build-core.py --bindgen <path-to-wasm-bindgen>
```

Set `CARGO_TARGET_DIR` externally to a shared cache or omit it for the repo's
`target/cargo`. No Cargo dependency uses TRACKER-relative paths. The native two-
crate workspace gains no dependency; the standalone adapter adds only pinned
transport/serialization/WASM support. Its lockfile was seeded from the original
native lockfile; `verify-pins.py` enforces every original registry version and
checksum, including distinct syn versions. JSON/serde/regex direct exact pins
constrain the adapter to the native versions, not a new parser grammar.

Current controls: original 11 Rust tests plus three portable tests (14 Windows,
15 Unix with the native symlink escape/canonical-alias test), eight Python tests,
31 original relocated JSON reports, 62 original CLI output exports, 33 additional
admission/transport cases and three raw stdin refusals. Actual native and WASM
execute all 64 complete adapter outcomes. The control helper maps native report
exit 0/1, input refusal 2 and internal response failure 3, with no input panic or
success fallback. `.cache` receipts are evidence only after commands pass.

Measured Windows checkpoint WASM is 1227227 bytes, SHA-256
`5dc77862d77a0df0c65e3688a1f3de7020e034f88f3a07f4064c6c1c7ebe4464`.
It retains native regex/Unicode behavior; no grammar or matching feature was
removed to meet a borrowed size budget. Actual memory maximum is 64 MiB. The enforced
delivery runtime budget is 2 MiB; measured package counts, hashes and sizes are
in its inventory. Dated timing observations are retained with wave evidence. Cross-platform binary identity is not claimed.

## Input/resource profile

Request limit 4 MiB UTF-8 before JSON parsing. Expected object: `label` string and
`files` array; each file has only `path` string and `bytes` array of integers
0..255. Label limit 256 bytes. Core limits: 128 files, 128 KiB each, 512 KiB total,
256-byte paths, 4096 LF-separated chunks per file/16384 total, 16384 bytes between
LF per line. These physical-byte budgets include a final empty chunk, distinct
from Markdown validity. Native human/JSON reports are capped at 1 MiB each and
the full response at 4 MiB; refusal must export no partial report.

Paths are exact-case relative forward-slash ordinary file names. Duplicate,
case-alias and file/directory conflicts, host-specific drives/UNC/device names,
control/reserved characters and unsupported path forms are refused, not repaired.
Ordinary registry `..` traversal remains the native contained-path finding.
An absent linked file means absent from supplied bytes, not a statement about the
host checkout. Invalid UTF-8 in an indexed file retains native read diagnostics;
unindexed bytes are not interpreted as doctrine. Host IO races/permissions,
symlinks, Unicode/short-name aliases and other OS metadata require native checks.

## Development editor and import/export

After core qualification, run `python browser/doctrine-workbench/build-preview.py`.
From `browser/doctrine-workbench`, run `npm ci`, `npx playwright install chromium`
and `npx playwright test`. The test server uses loopback port 49301 under
`/PITFALL/`; set `PITFALL_URL` for an existing server or `PITFALL_SITE_DIR` for a
different built site. The preview is `target/doctrine-preview/PITFALL`; its build
record labels dirty source and incomplete delivery. Generated examples derive
from frozen original file bytes without needing historical Git objects.

The editor holds file records independently, including duplicate-path input,
with separate original/current tree and per-file byte exports. Choose a folder
for explicit relative layout or select individual files and edit their paths.
Review the selection before loading; Markdown files are initially selected,
others remain explicitly selectable. Only selected files form the supplied tree.
No silently dropped file is presented as a complete host checkout. File handles
are user-selected; the app performs no ambient path reads.

Workspace JSON uses the same `{label, files:[{path, bytes:[0..255]}]}` transport.
It is checked as raw JSON by Rust before adoption, so extra or duplicate fields
are not silently discarded by JavaScript conversion. Opened JSON bytes remain
independently downloadable even when import is refused or WASM is unavailable.
Restart the engine before applying a queued bundle. Invalid UTF-8 in indexed
files is retained for native PITFALL002/008; the editor marks opaque bytes and
requires an explicit replacement action before converting them to text. BOM/
CRLF bytes remain unchanged through selection/checks until an actual edit.

Native entries/findings are derived views. The index and linked text files are
editable source; namespace-scoped duplicate IDs and raw/typed local statuses stay
visible. All native JSON/human stdout bytes can be exported independently of
original/current source. No reference URL is fetched and no test is executed.
Worker startup/compute and file/example reads have deadlines; stale jobs/reads,
cancellation and restart retain source and clear old derived output.

Browser tests load large 64-case qualification vectors from local `.cache` in
the test runner and send them to the actual worker. They are not required in the
primary demo download or its startup path. Complete source retains generators
and frozen original controls for independent reconstruction.

## Complete private package and source replay

From clean committed source, build the core and preview above, then run:

```powershell
python browser/doctrine-workbench/package-private.py
python browser/doctrine-workbench/verify-package.py --git-root .
python browser/doctrine-workbench/verify-source.py --bindgen <path-to-wasm-bindgen>
```

The package is `target/doctrine-release/PITFALL`. It includes the complete
tracked Git source ZIP, file hashes/modes, exact original MIT license, original
dependency notices and Rust runtime notices. The ZIP uses fixed timestamps and
retains every tracked source blob, including the original Python reference,
tests, doctrine and history documents. `.source-record.json` adds provenance
without requiring Git or historical objects. Preview source/notices links are
explicit placeholders; the private package replaces them with complete files.

Replay extracts outside Git, verifies every source byte/mode, touches first-
party Rust sources and uses a distinct `pitfall-replay` native profile in the
configured Cargo cache. It rebuilds native/Python/original CLI and all 64 actual
WASM outcomes, then runs 24 browsers against the rebuilt source. Windows has
14 native tests; Unix has 15 including the native symlink/alias test. This is
functional parity, not a cross-platform binary identity claim.

Private CI packages only clean committed source, repeats source replay and tests
the final package in 24 fresh browsers. Successful runs upload
`doctrine-workbench-private-demo` and `doctrine-workbench-qualification`, retained
for 90 days. Live private metadata is checked before building and before upload;
no Pages deployment or visibility change is performed. Large QA vectors remain
in the separate qualification artifact, outside the demo startup path.

Download an explicitly selected successful main run with authenticated `gh`:

```powershell
gh run download <run-id> --repo giodl73-repo/PITFALL --name doctrine-workbench-private-demo --dir pitfall-demo
python -m http.server 49301 --bind 127.0.0.1 --directory pitfall-demo
```

Open `http://127.0.0.1:49301/PITFALL/`. No compiler, Node or Git is needed to
use the downloaded demo. Keep it private. Rebuilding requires the toolchain
listed above and network access for locked dependencies/tool installation.
For verification, set `PITFALL_SITE_DIR` to the download's parent of `PITFALL`,
run the browser tests, and use `verify-package.py --site <download>/PITFALL`
with `--base-url http://127.0.0.1:49301/PITFALL/` to compare every served byte.
Add `--git-root <matching-checkout>` to compare all source blobs and modes
against the exact recorded commit. Successful main artifact qualification is
recorded separately in the wave; do not infer it merely from these commands.

Runtime budget: 2 MiB for HTML/CSS/JS/worker/WASM/package metadata; source ZIP
4 MiB; complete package 16 MiB. All are enforced during packaging. Actual size,
source counts and hashes are derived in `build.json` and `inventory.json`.
