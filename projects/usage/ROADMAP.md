# USAGE roadmap

USAGE helps maintainers turn questions people actually ask into product
tests, fix the gaps those tests uncover, and verify the fixes. Adopting
repositories own their questions, runners, release gates, and evidence.

| Milestone | What ships | How we know it works |
| --- | --- | --- |
| 0. Evidence checker | Versioned study packet, Rust library and CLI, synthetic NPS with sensitivity and comments, a seeded multi-cohort profile example, and paired results | Complete locally. The CADENCE adapter reconciled 200 retained rows. [Acceptance record](ACCEPTANCE.md) |
| 1. Verify runs against retained artifacts | An independently saved study plan, a receipt with artifact checksums and runner provenance, and a file-backed CLI check. Keep the portable core usable for supplied-packet checks. | Complete locally. The CADENCE replay verified four retained artifacts and matched the expected revisions. Tests reject changed assignments, missing rows, wrong revisions, and missing or altered artifacts. |
| 2. Test with fresh public questions | A question bank with source, collection date, expected answer or outcome, and a trace to the task and issue. Freeze a fresh set before tuning the product. | ICELINES completed a 100-question baseline and local replay, with separate answer and search results. Its public retest remains open. |
| 3. Prove portability across products | A downstream CI example and adapter for LIBRO, plus a question-to-atlas pilot for OCEANIA. Locate the original OCEANIA and REVISTA artifacts before claiming a historical replay. | LIBRO replays pinned manuscript comparisons with separate modeled ratings and passage observations. OCEANIA records a runnable atlas task, a failure or blocked path, and a paired retest. Adopters choose their own release policy. |
| 4. Make studies easier to inspect | A Pages workbench that uses the Rust checker in WebAssembly. Include a public fixture and allow a local packet to be opened in the browser. | Verify the public sample, a malformed packet and a local-file replay with native/WASM parity. Provide source, build instructions and artifact downloads. |

See the [adoption candidates](adoption/README.md) for the ICELINES pilot and
other repo entry points.

## Next implementation slice

Start the next pilot with the [MAXIM question bank](adoption/README.md#maxim-starter).
Freeze the questions, expected answers and entry points before tuning
labels or search. Preserve the first useful result, answer correctness,
and elapsed time independently. TERRAIN is the next candidate for testing
an import-to-export workflow. A fresh CADENCE discovery pass remains a
separate follow-up to its retained paired study.

Keep the synthetic rating model fixed during paired comparisons and preserve
missing ratings. A separate human study can measure unaided discovery,
interpretation, and actual recommendation scores.
