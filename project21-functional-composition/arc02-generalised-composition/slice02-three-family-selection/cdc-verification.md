# GC-02 · CDC verification

**Accept local GC-02** at source `9bfb6d09f11c2f191ba51f42bb4e90a1be8dff70`,
tree `0ea39080f031f26bccb021db0875ec125802d3d4`, using release CLI SHA-256
`98784a75350a2ac931c0b3088e56aec88ef3ec8d7e37d89d19ec11766de26590`.
Sol 6.1 High CDC independently reviewed the two Luna 6 High implementation
lanes and executed the acceptance replays. Lead owned Git, shared corpus,
integrated gates and planning. Reviewed 2026-12-26.

The initial implementation assignment remains
`cc-prompt-iteration01.md`. LC-02 preserves the three linked correction
prompts. The companion LC-02 verification records the source proof, erased
intrinsic boundary, gate receipts and implementation limits.

## Row dispositions

| Row | Independent disposition |
| --- | --- |
| TF-01 | Verified. Original explicit named implementations and mismatch controls remain on their own revision. Current named controls and automatic calls are recorded separately. The original CORD divergence and its scoped repair remain visible. |
| TF-02 | Approved direction verified. Duncan reviewed the type-local mapping and selected inferred payload position with automatic derivation of the saved operator. Decision/Verdict controls establish that the payload can occupy a non-leading slot. |
| TF-03 | Verified. CDC independently ran the current same-scope Option, Result and Writer program on all four routes. Both `>>=` and `>=>` work for each owner. Number-to-string payloads, early None and Err, later Err, fixed error slots, reused saved steps and left-before-right notes produce the expected outputs. |
| TF-04 | Verified locally. Separate independent controls cover aliases, implementation and operator shadows, ordinary shifts, failed selected calls, source-order capture, repeated invocations, dynamic proof and refusal diagnostics. The final 29-source matrix and four-route three-family replay pass. The lead's full standard gates and pinned cost gate pass at the same candidate. |

## Reproduced composition

Paths below are relative to the extracted implementation packet retained at
LC-02 `artifacts/implementation-and-review.tar.gz`.

`p21-cdc/automatic/shared-three.lykn` is the reviewed shared consumer program.
It imports the same two operation names once and uses each owner-authorized
implementation. CDC ran native checked and stripped output plus Public and
browser compilation and execution. All four runtime outputs are byte-equal
and contain the same 14 lines. They include `3`, `n=3`, `none`, `r=4`,
`early`, `later`, `w=5fg`, `n=2`, `none`, `r=8`, `early`, `later`, `w=9fg`
and `w=11fg`. Corresponding source, generated JS, stdout and stderr are retained
under the `shared-three` prefix.

CDC also independently replayed `p21-cdc/automatic/shared-middle-alias.lykn`.
The changing payload occupies the middle of three owner slots. Cross-aliased
operations preserve their imported identities. Native checked, stripped,
Public and browser all print `low`, `v=5`, `high`, with byte-equal stdout.
This directly exercises inferred payload position and unchanged surrounding
slots at the final candidate.

The separate `p21-cdc/automatic/final-score.log` reports **29/29 distinct native
checks and 116/116 route outcomes**. Its 11 valid sources execute 44 times
across native checked, stripped, Public and browser. The 18 invalid sources
refuse compilation 72 times with the expected diagnostic family. These counts
keep repeated native check fields out of the route denominator.

The effect controls observe construction once in left-to-right order and the
first stage once on each saved invocation. `effects-delayed.lykn` produces
`n=3` and `first,next,first`. The absent second invocation skips the
continuation. `bind-delayed.lykn` produces `n=3` and `next`, retaining the
earlier scalar result across a later selected call. Both agree on all four
routes after correction03. Writer's `fg` output distinguishes note order.
Result's error payload is preserved. Rebuilt Err wrapper identity remains a
separate library requirement.

The linked owner proof prevents a valid ordinary cross-owner bridge or a
fixed-slot-changing adapter from becoming a mapped bind. The shared lossy
control still works as an explicit named function. Wrong owner, input payload,
fixed error, mapping target and dynamic proof refuse before runtime selection.
An invalid selected `>>=` call receives a checked refusal. Source inspection
confirms direct-call lowering and captured unary closures with an erased
compiler binding.

## Gate reconciliation and retained failures

CDC independently confirmed source HEAD/tree, clean tracked state, exact CLI
hash and source/embedded mirror equality. The lead's GC-02
`artifacts/local-composition.tar.gz` retains `gate03.log`, its exit receipt,
`committed-paths.log` and the pinned budget receipt. Full `make check` exits 0
with the lead's counts of 2,497 Rust tests in 71 groups, 2,021 JS/Lykn tests
with 121 steps and 503 docs tests. Committed citations pass. The bundle is
121,048 gzip bytes under the 122,880-byte cap. These are lead executions
reconciled by CDC with the exact final candidate.

The implementation packet preserves initial CC attempts, the first CDC
100/108 route result, correction01's complete 108/108 replay, and the original
delayed-effect native success with Public/browser refusal. Three correction
passes were used. Permanent tests now cover the scope and delayed-effect
regressions. Original named review inputs and CORD records remain historical
evidence under their original pins.

## Bubble-up and limits

GC-02 supplies the requested local automatic comparison across three families
and a non-leading payload. GC-03 retains imported evidence and provider
delivery. The explicit GC-04 and LC-04 handoff owns runnable author guidance
and Book teaching. Project11 retains public Option/Result library design and
its semantic obligations.

The compiler checks the generic relation and local binding authority. Library
laws, continuation count and wrapper identity retain their separate proofs.
The local profile supports named intrinsic subsets and aliases, direct
top-level immutable bind aliases and normal lexical shadowing. Unsupported
nested alias declarations and dynamic automatic proof receive explicit
refusals. The companion LC-02 record carries the Rust source API change and
precise backend boundary. Lead owns final ledger closure, artifact transfer
and arc-plan updates. Release promotion remains separately authorized.
