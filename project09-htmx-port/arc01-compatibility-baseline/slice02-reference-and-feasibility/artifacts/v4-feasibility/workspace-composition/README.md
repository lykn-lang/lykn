# Exact final workspace/package composition — HF03 independently reproduced

HF03 is done for this exact composed build/dist and fresh-consumer technical
gate. The [independent CRC review](independent/independent-package-review.md),
SHA-256 9e9a36aabccd60023542868b0c406917b30e5f792f16f0231471236a360e99ef,
is separate from the [original author packet](records/assembly-packet.md),
SHA-256 b023fac4fc955d171d0294339b0123b3ca98fc622781ee6ad68234ee40313eb6.
HF01/HF04 and arc completion do not follow from this result.

| Exact population | Author manifest | Independent manifest |
| --- | --- | --- |
| 115 workspace files: 29 inputs + 29 build + 57 dist | dd631bd62ec686a8ca0939b60c5b9db58016af0ed764683140a85580cf2a3ec8 | 95d4de3ddff4aa5eccd25fc7e47832ba1d700d2ef6b3870d5f0badfa5a43c85a |
| Consumer/control source and output files | 41; eb8feeb19444aedeecf3c5d7ef08773dccf1c141d219025425c044fecf97b285 | 44; 2dbbbbc9e340a66906b98465d18473d812279ddb242e6306db9de2a0d39d1473 |

The workspace has 25 Lykn files: 22 fixture and 3 marker modules. Its four
other inputs are project.json, fixture/library deno.json and the declared
inherited fixture lock. Independent consumer inputs additionally retain the
actual checkJs config and surface-Lykn bad-call discriminator. These file
populations are not native test pass counts.

The independently source-built compiler c96002eb reports the same 0.6.0/exact
c12e0da source provenance as the author's 0691ccaf, with unexplained different
binary bytes; no binary reproducibility claim follows. Independent full
fmt/check/lint/build/dist all exited 0 across the entire source population.
All 29 build files match exactly; dist differs only in two actual build stamps.
Fresh consumers produced total graphs 1/3/4, marker subgraphs 0/2/3, actual helper
markers and complete 72/266/400-byte browser IIFEs. Broken source build/dist and
consumer compile exited 0; info exited 0 with missing.js error node; runtime and
IIFE exited 1 on the real missing module. Actual checkJs positives exited 0 and
bad-call TS2349 exited 1, proving only narrow inferred String typing.

Source/configuration inputs are retained in source-workspace/, consumer-good/,
consumer-broken/ and source-broken/. Generated target trees are losslessly
archived in source-generated-output.tar.gz and consumer-generated-output.tar.gz.
The independent/ directory retains its own fresh inputs, generated archives,
original raw commands/results and review. No generated source was edited.
CDC extracted each archive pair beside copied source in owned scratch roots:
all author 115 + 41 file hashes and 165 named record hashes verified; all independent
115 + 44 file hashes and 124 retained raw-record/review hashes verified. Check logs
are in each cdc-preservation/ directory. These are preservation checks, separate
from CRC's actual generation/consumer reproduction.

The original B/D fixture descriptor is deliberately selected over C's different
root export. Every source maps to build/dist; exact A request/activation, HF02,
C06 and D06 source/emitted bytes map to their actual primary receipts. B remains
unserved by its invalid resolved-value guard, C persistent failed, and D's
terminal ErrorEvent source predicate remains incomplete. No combined router,
concurrent interactions, full browser matrix or htmx implementation is claimed.

Producer qualifications remain visible: '21-file B/D Lykn/config' means 21
Lykn plus 4 other inputs; exact inventories give the 29-input union. Generated
Deno checks have 19 supported direct roots and 4 browser ESM entry roots, with
2 delivery bridges as dependencies; the independent exploratory 21-root command
also failed on the real browser URL. Local TS2307 diagnostics are retained, not
mirrored away. Default JS checks do not establish full semantic/runtime typing.
Historical HF02 Stage A labels do not mean upstream request Sentinel A.

Original author failures (wrong-cache IIFE and inventory path) and independent
initial log-redirection failure remain disclosed in their records. No source
repair, sixth refinement, server/browser action or publication occurred during
this composition. Marker Deno root/SSE versus root-only npm exports, export-star
declarations, absent dist README/LICENSE/NOTICE and exact present upstream
inputs are explicit observations with Arc05 ownership; no product delivery or
license conclusion follows from HF03.

Storage qualification: three successful-IIFE stderr files in each records/
set end in native blank lines that fail the repository whitespace gate. They
are stored losslessly as .stderr.gz using native gzip -n, with original
uncompressed digests in compressed-stderr.sha256 (and its independent copy).
No text was normalized and no validation option was disabled. Copy records to
an owned reconstruction directory and decompress those six files there before
checking the original logical record manifests. CDC did exactly that: all165
original author records and all124 independent record/review digests verify,
exit0, after storage reconstruction. The source freezes and original scratch
records were untouched; after-storage check logs are retained.
