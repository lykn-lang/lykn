# 41bd native outcomes and compiler diagnostic provenance

2026-12-17, CDC record. Source41bd5482acf177c166fe064455b5f02a6499436a,
served manifest766ea08f6597c5c4fc5a7df0cdfbd95de39df9d92bfda5cc4d37d181b3dca0c0.
All RFs remain open. Full upstream-classic calibration passed; first candidate
GET failed, other candidate actions and both ESM modes were not run.

[Prior CRC readiness](refinement06-crc-readiness.md) cleared exact41bd source/
emission,16 copied/hash-compared inputs and the13 browser-file syntax checks,
plus real observer GET200 and zero-ingress preflight. It did not establish
candidate request dispatch. The [frozen manifest](refinement06-served-manifest.sha256)
and [parser input list](refinement06-parser-input-hashes.txt)/[log](refinement06-parser.log)
retain those identities. Complete [make log, lossless gzip](refinement06-make-check.log.gz)
inflates to542489 bytes, SHA-256
6e7f0edbf42f89f157f2274797ceba8325bbda6def82a3feface0ed029e3f16c;
native tool session63006 reported actual exit0. These remain limited repository/
syntax gates despite the later candidate runtime failure.

Primary [upstream observation](refinement06-upstream-classic-primary.md),
[raw final JSON](refinement06-upstream-classic-receipts.json), and
[independent reconciliation](refinement06-crc-upstream-classic.md) retain14
application entries/completions,17 true ACKs and three zero-delta checks.
143 phases/117 ctx-bearing strict identities and console state are operator
observations, not fields in that final raw JSON. Do not collapse the distinction.

The [candidate primary](refinement06-candidate-classic-failure.md) and
[raw zero-ingress JSON](refinement06-candidate-classic-receipts.json) retain
one actual config event followed by no issue/finally/HTTP/ACK. Root's run was
ba7c04db-9c29-46c6-ac03-13e93d263bf0, tab154. No retry/reload or ESM attempt.
[CRC diagnosis](refinement06-crc-dispatch-diagnosis.md) independently corroborates
the misplaced close: the dispatch await is a fourth serialization-if operand
and disappears from direct/staged JS. This is source arity, not compiler cause.

Root actually invoked, cwd the named app-managed source home:

```text
target/release/lykn compile --kernel-json lib/htmx/v4-runtime.lykn -o /private/tmp/lykn-p09-a09-s01-iab41.4xipc8/candidate-classic-v4-runtime-kernel.json
target/release/lykn compile lib/htmx/v4-runtime.lykn -o /private/tmp/lykn-p09-a09-s01-iab41.4xipc8/candidate-classic-v4-runtime-direct.js
```

No env overrides or redirects; both actual exit0. Root's combined tool output
carried14 unused-binding warnings, same set in differing order. Raw combined
diagnostic text was not separately retained; these known results are operator
provenance, not reconstructed raw logs. No repeat was run to manufacture logs.
[Kernel gzip](refinement06-failed-kernel.json.gz) losslessly preserves464870
original bytes, SHA-256
5d6f02bc1413862b432e569bf3074b1e960252ac196afdb21127533036d4e781.
[Direct JS text](refinement06-failed-direct.js.txt) preserves21532 bytes,
SHA-2566d13c308acba2c3b0aaf9215c05fb13d98f1888371ccdaa9e3368b3377a0d1eb.
The .txt suffix identifies retained compiler evidence, not authored JS or a
servable replacement. The old staged file matches this direct output.

Native upstream session66273 and candidate session57585 were each stopped by
owner Ctrl-C, actual exit130; lsof8139 returned1 and16 frozen hashes passed after
each stop. The manifest's entries are source-root-relative: one initial check
from the served cwd failed to resolve16 paths; the corrected source-cwd check
passed16/16. This was a check-base error, not changed content.

Prompt07 is the final allowed repair. Retain the single-task and settle-timing
limitations for Slice06; no native tool trace proves full timing parity.
