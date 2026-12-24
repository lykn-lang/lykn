---
project: project21-functional-composition
arc: arc01-reusable-typed-functions
slice: slice02a-browser-compiler-size
status: closed
version: "1.1"
---

# Fit the unchanged browser compiler cap

Closed: five of five rows met on 6f6a68bb. Final gzip 114,686, unchanged cap
114,688. See [report](closing-report.md) and [verification](cdc-verification.md).
Authorization and held history below remain provenance. S02/ST-04 is open.

Duncan retained 112 KiB and approved a focused size refactor when needed. The lead
authorized this named follow-up after the full functional S02 gate went green.
S02 remains open; ST-04 belongs to a later scoped follow-up, not this refactor.
The [lead size design](../artifacts/size-options.md), [ledger](ledger.md) and
[CC prompt](cc-prompt.md) govern this increment.

## Input and ownership

Use the same dedicated source worktree/branch from `f388e149`, preserving all
uncommitted functional S02 work. Lead's exact input hashes are
`target/p21-lead/packaged.sha256`, with its saved patch/example and logs. The
[frozen functional receipt](../artifacts/s02-functional.md) was saved at planning
commit `52407ff5`. The input is 847,332 raw, 391,240 minified and 115,097 gzip
bytes: 409 bytes over the 114,688-byte cap.
Current expander SHA256 is
`86a8ddf4e48855f10af8a0a19de8d1920e5a41e964cc9e97efb5d5af324f018b`;
classifier is `4440212338fe0c54025c197eefcb1c149d4bab174eb0f4153785b2ea1046b3b0`.
Lead full gate: 2,449 Rust tests, 1,972 suite tests with 121 steps, and 501 docs,
including M6.

Same approved Sol 6.1 High CDC independently reviews Luna 6 High CC. Lead owns
architecture, Git, full gates/replays, bin replacement and arc records. CDC owns
this slice's planning. CC alone edits the allowed product paths and its named
execution record. No other slice, native semantics, Book, cache implementation,
dependency, metric, cap, API or release change. No Git mutations or make clean.

## Worked route

First share the duplicate finite/unproved name-marker operations and copying
of finite/unproved/arm metadata around `copyFactEnv` in expander-core.js. Preserve
the three independent stores, nonempty/absent behavior and independent Set copies;
do not alias environments. Share repeated typed-binding validation/registration
where its input/normal-exit/effect contracts are identical, retaining generic
fresh instantiation and precise diagnostics. Measure each isolated coherent step.

If insufficient, classifier.js has a source-grounded reduction:
`literalizeDiscardAliasKeys` already handles default/rest/spread at its root;
array/object child branches repeat that same descent. Factor/reuse the existing
root recursion while keeping object alias key normalization exclusive to object
members, preserving initializer tails and exact AST/source metadata. Fn/genfn
parameter preparation is another bounded fallback, but must retain header capture
order, yield instrumentation and tail-try/return differences. No general rewrite.

## Proof and substrate

Compare each isolated change to its immediate predecessor and the frozen full
functional input with unchanged pinned DD-37 measurement; report raw/min/gzip,
exit and warnings. Historical reference 27,906 is distinct from the S01 baseline
114,627 and functional input 115,097. Keep failed attempts and readable rationale; no
feature/diagnostic/source-map removal, obfuscation or hidden dependency.

Keep raw expander/classifier and their tracked embedded mirrors byte-identical
by mechanical copy, then cmp. M6 caught the initially omitted S02 mirror; retain
that failure in S02 history. All macro-sensitive native replays require a matching
CLI payload and a fresh absolute XDG_CACHE_HOME per payload, with normal
DENO_DIR (`/Users/oubiwann/Library/Caches/deno`) and post-execution cmp. Cache
repair is out of scope; see the [freshness reproduction](../artifacts/embedded-compiler-freshness.md).
CC may refresh staged packages with bin/lykn build;
coordinate matching native CLI refresh with lead. Do not touch target/p21-lead.

Use existing regression tests and unchanged source/value/diagnostic/effect
oracles. Lead owns 144 original, 120 core and 80 scope observations and final full,
citation and pinned size gates. CDC independently reviews/reproduces focused
claims. Evidence home `artifacts/cc-execution.md`; scratch target/p21-cc/s02a
and target/p21-cdc/s02a. No new verifier is needed. All helper logic is Lykn.

Author readiness: current source above and relevant metadata/callback/binding
paths, classifier recursion/preparation and lead design inspected; constraints,
implementation shape and discriminating existing suites are in the prompt.
Close only with all ledger rows met, independent proof and retrospective.

## Assignment history

The lead authorized [continuation 02](cc-prompt-iteration02.md) after
the architecture hold at 115,023 gzip bytes. Lead rebased onto the accepted
freshness repair; S01 is now `27b34b68`, with preserved callback changes.
Full callback revalidation passed 2,450 Rust tests, 1,972 suite tests with 121
steps, 501 docs and unchanged 380 observations. Only two experiments are now
authorized: bare/full context construction, then producer serialization in the
full wrapper. Product scope is expander-core.js, surface-type-context.js, their
tracked mirrors and direct tests. Other structural experiments stay held.
Private prepared APIs and collect(serializedOwner) remain unchanged. Use the
accepted explicit refresh command and full-tree parity before builds.

| Date | Assignment | State | Owner |
| --- | --- | --- | --- |
| 2026-12-23 | cc-prompt.md | Prepared from frozen functional input; lead full-gate green authorizes dispatch | CC |
| 2026-12-23 | Readability pass | Lead-requested spacing and receipt links only; issued scope and obligations unchanged | CDC |
| 2026-12-23 | [Continuation 01](cc-prompt-iteration01.md) | Lead authorizes equivalent existing-predicate reuse and focused additional deduplication after the 349-byte blocker | CC |
| Lead rebased green gate | [Continuation 02](cc-prompt-iteration02.md) | Two context-boundary experiments authorized on `27b34b68`; 115,023 gzip / 335 over, full gate and 380 observations reconciled | CC |
| After two-step freeze | [Continuation 03](cc-prompt-iteration03.md) | Explicit final private initialization experiment on independently confirmed 114,824 gzip / 136 over; stop for review afterward | CC |
| After final full-gate population failure | [Continuation 04](cc-prompt-iteration04.md) | Exact M6 109-case guard and JSDoc placement only; no additional size experiment | CC |
| Duncan reactivation | [Assignment 05](cc-prompt-iteration05.md) | New bounded local-binding installer assignment; optional separate finite-literal reuse at three remaining sites if needed | CC |

The two-step checkpoint passed focused verification but remains 136 bytes over
cap. Lead then explicitly authorized continuation 03 as the current increment:
only private v2/producer initialization separation, preserving normal v1,
private APIs and all fallback/order behavior. No further experiment follows
without a new decision. Original authorization history above remains provenance.

Current disposition: [held handoff](held-handoff.md), not closure. The final
private-init checkpoint is 114,751 gzip bytes, 63 over cap; independent tests and
the explicit [BS row walk](cdc-verification.md) are preserved. Continuation 04
authorizes only M6 population/JSDoc correction after the full-gate mismatch.
Source is frozen for the corrected full rerun. The [adapter assessment](artifacts/private-adapter-assessment.md)
is design only; no further product experiment is authorized.

## Subsequent local-binding authorization

Duncan explicitly authorized assignment 05 after the held checkpoint. Previous
prompts, handoff and measurements remain historical evidence. Current source is
the verified corrected 11-path patch on `27b34b68`, release `9c69bcb9`, planning
`e1370d5f`; the corrected full gate and replay are recorded in
[s02a-initialization](../artifacts/s02a-initialization.md).

CC may share only installation of already inferred local facts/finite evidence
in the four do/let loops. If insufficient, separately reuse the identical finite
literal predicate at the three named remaining sites. Caller policies, effects,
shadowing, aliases, any, unproved/payload provenance and diagnostics stay exact.
No adapter or unrelated refactor. New execution/review records preserve the
prior hold: [CC](artifacts/cc-local-bindings.md), [CDC](artifacts/cdc-local-bindings.md).
Report a stable candidate even if over. S02b starts only after lead confirms
under-cap and green gates; no S02b authoring is authorized yet.
