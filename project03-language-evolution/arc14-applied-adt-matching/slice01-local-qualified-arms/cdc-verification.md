# Slice 01 independent CDC verification

## Verdict and authority

Accept the authorized private Slice 01 close for compiler
`b6f4a512d730f91c4ab7049bf8dfa5bf4c29aca9` and Book
`08118b458ec1de3945dfab12214e896e5fba1a2c`.
No blocking finding remains in this reviewed scope. On 2026-12-21 the Operator
approved the temporary 98 KiB browser cap and private Slice 01 close.

Reviewer: the assigned independent Sol 6.1/high CDC context, which authored no
compiler or Book source changes. This review covers the initial assignment,
preserved iteration02 corrections, subsequent independently checked boundary
repairs, and the final threshold/docs-only amendment. It does not approve
promotion, a release, publication, Slice 02, or Arc14 closure.

## Final amendment and independent size gate

The new compiler commit has parent
`82a60c90a090192fb6f605dab0975698857ba56f`. Direct inspection of the complete
diff finds exactly two changed files:

- `scripts/bundle-size.js`: the existing `budgetKiB` constant changes 96 to 98.
- `docs/bundle-size.md`: records the temporary cap, measured Slice 01 size,
  prior cap, and queued packaged-size audit.

No compiler implementation, test, dependency lock, project configuration,
browser entrypoint, baseline-selection shell recipe, archive source, or
minification/compression code changed. `git diff --check` passes. The compiler
worktree is clean at the reviewed commit; the Book remains at the exact paired
commit above.

Independently executed from the compiler task worktree:

```sh
PATH=/private/tmp/lykn-l3-s01.cKOTANBH/tools/deno-2.7.7:$PATH \
DENO_DIR=/private/tmp/lykn-l3-s01.cKOTANBH/size-cache \
make bundle-size-check
```

Exit status: **0**. The real recipe reports Deno **2.7.7** and uses the unchanged
frozen lock resolving esbuild **0.27.4**. The existing task-local measurement
cache was reused; no substitute compiler, fake measurement or Python was used.

| Measurement | Reproduced result |
| --- | --- |
| Historical DD-37 source | `4b9546cdba6bdcd4e5dd82d7cdf6cf58da9edde0` |
| Historical raw / minified / gzip | 217,691 / 105,439 / 27,906 bytes |
| Final raw / minified / gzip | 749,516 / 346,309 / **99,803 bytes** |
| Historical gzip delta | +71,897 bytes |
| Approved temporary cap | **100,352 bytes (98 KiB)** |
| Remaining headroom | **549 bytes** |

The historical source is still exported by the unchanged real shell recipe;
HEAD was not substituted for it. The baseline run clears BASELINE_GZIPPED and
therefore does not execute the amended threshold branch. The full output,
including existing astring package-condition warnings, is preserved in
[the independent log](artifacts/cdc-size.log). The closing size receipt is
[artifacts/browser-size-close.md](artifacts/browser-size-close.md).

The promoted F1 comparison of 97,959 bytes in the earlier receipt is a separate
comparison, not the official historical baseline above. Slice 01 adds 1,844
bytes to that recorded F1 result. This review independently reproduced the
final and DD-37 measurements; it retains the F1 comparison as prior evidence.

## Prior evidence retained and exact limits

The only change from the previously reviewed implementation is the cap constant
and its documentation. The implementation, Book, witness sources, emitted
compiler inputs and behavioral acceptance criteria are unchanged. Consequently,
the prior independently reproduced behavioral checks remain applicable; the
amended size gate was rerun independently instead of copying its old result.

This context independently reproduced the original arithmetic, invalidated
application, argument-order, ordinary-call scope and shadowed-form findings;
then reproduced their corrections. The final focused checks covered both
argument mutation orders, a selected-arm call, and mixed safe/unsafe callers.
Nine native/Public/browser negative checks rejected correctly, and the frozen
counterpart printed `1\n` in native checked, native stripped, Public and browser.
The original six corrective sources retained their intended outcomes in both
Public routes. The focused suites at that checkpoint passed 25/25.

On the final native replay binary, SHA256
`16c2968df56b256ca22ff2f550b5c18c6e3ad5ee8acf96bac3528f8e8898e295`,
this context separately reproduced both untyped forwarding rejections in
native, immutable staged Public and browser: 6/6. The pinned complete explicit
return and tail sources each printed exactly `14\n` on those three routes: 6/6.
Public source, embedded copy, workspace output and immutable staged output had
SHA256 `a4a7c7f237223c23ffc77a206ac9dfea98cda6b9456ef0476cf2f482f5c5b511`;
the final source retains that hash.

For the Book, this context extracted the actual §10.8 positive source and ran
it through native, Public and browser. All produced exactly five lines:
`0 g`, `no measurement`, `scale unreadable`, `0 g`,
`before explicit return 0`, with a trailing newline. The actual two negative
fences reached missing-Missing and incompatible number/string diagnostics.
The §10.3 bridge and the repaired explanation are consistent with the scope.

The coordinator's full `make check`, 48-source workspace/staged replays,
17-fence sweep, HTML/EPUB build and in-app rendered review are recorded in the
[prior verification receipt](artifacts/verification-receipt.md). This context
inspected that receipt and relevant source/evidence; it did not independently
rerun that entire gate or repeat the render review. Their recorded denominators
remain 1,886 JavaScript/Lykn tests with 121 steps, 495 documentation tests, and
380 observations/287 passing assertions in each of the two 48-source replays.
The threshold/docs-only diff cannot affect those behavioral claims. These
coordinator-executed checks are not relabelled as this context's fresh runs.

## Ledger and scope reconciliation

All **seven** opening ledger claims are accounted for; the final dispositions
below apply to the authorized private candidate, with prior evidence strength
and execution ownership distinguished above.

| Claim | Close disposition and evidence |
| --- | --- |
| Entry | Done: promoted F1 pins, migration census/priorities and Operator authorization are retained in the plan and receipt. |
| Native match positions | Done for the local Slice 01 envelope: native return/tail preservation, scoped sink diagnostics and current argument proof independently exercised; comprehensive replay retained. |
| Public and browser parity | Done within the recorded route limits: real strict APIs, both profiles and staged package replay recorded; independent selected checks reproduced. This does not erase documented inherited route differences. |
| Writable payload discipline | Done: ordinary writes and both argument orders reject; mixed safe/unsafe and deferred caller controls reject; selected frozen scalar control runs in both native assertion modes and Public/browser. |
| Paired Book §§10.3/10.8 | Done: exact positive output and intended negatives independently reproduced; 17-fence/build/render evidence retained with its actual executor. |
| Full compiler gate and independent review | Done: passing full-gate receipt retained at unchanged implementation inputs; this independent source/behavioral review and fresh size gate supply the reviewer record. |
| Browser size | Done under the explicit Operator amendment: 99,803 <= 100,352 bytes, independently reproduced. The old 96 KiB result remains preserved as historical failed-gate evidence. |

No row is silently dropped and no general inference claim is added. No no-op is
needed. Later capabilities were never delivered by this slice and remain at
their recorded gates: nested/recursive patterns and guard evidence in Slice 02;
broader escapes, validation/reconstruction, applied-result and package
composition in Slice 03; imported evidence and conditional-pattern admission
at their separate decisions. Native formal checking remains conservative for
unsupported deferred callers. Ordinary runtime type checking is preserved
outside newly proved selected-arm sinks.

## Bubble-up and closing boundary

The slice delivers its assigned first useful local applied match capability
and paired Book lesson, on dedicated private task branches. It is not promoted
to release branches. The source docs now record a temporary 98 KiB cap; the
queued packaged-size audit must inform a longer-term budget rather than this
private close becoming an implicit authorization for further growth.

The temporary cap decision and private-close status must replace the old held
status in the owning planning records. That is an explicit authorized amendment,
not evidence that the original 96 KiB gate passed. No arc decomposition change
is established by the repairs: they enforce existing occurrence, scope and
current-payload obligations. Record the budget decision and current limits in
the arc bubble-up; no Slice 02 preparation or execution is authorized here.

Root owns final planning writes, artifact placement and close-packet commitment.
The preserved review checkpoint, prompts and raw logs remain provenance.
The companion [CDC retrospective](cdc-retrospective.md) records lessons and
follow-through without replacing this technical acceptance.
