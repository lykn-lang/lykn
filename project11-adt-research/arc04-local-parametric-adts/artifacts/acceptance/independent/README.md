# Arc04 independent acceptance

Reviewer: fresh Operator-selected Sol 6.1 High CDC `/root/pa_cdc`, separate
from CC and the coordinator. No product/Book changes, shared builds, Git
writes, remote actions, Python, substitute helper language or delegation.
All authored probes and drivers are Lykn; executed JavaScript is compiler
output. Deno 2.9.6 runs the native/Public/browser/classic consumers.

## Initial promoted review · hold

Compiler `release/0.6.x` is clean at
`64b8b2e859025187076cbbf4c512f459c1f7626c`; Book main is clean at
`9c769baf9405f0ae01360d013f4afa51acae874e`. Read the Arc04 contract and
seven ledger rows, accepted declaration/construction/inference rules,
24-case matrix, callable decision, IM-05 producer decision and
exhaustiveness contract. The accepted design explicitly says the generic
head selects qualified owner semantics even for annotation-only use.

Actual CLI SHA-256 is
`f98801c37c903bf71e32d03c26ac3f5585be8010283810f8ac0419a9e4e815b7`;
canonical, embedded, build and dist analyzer copies all hash to
`58a6cb61ec21759675e20b154ba06493f3f6f7e27418063e406b51bcb431b231`;
actual classic bundle hashes to
`ddfa4c3f725b8faf41e31ac763e2348d0a98a5fe91fea6c154e0c545071f56b8`.
These match the exact promoted independent receipt. The archived prior
390 build, 390 dist and 78 classic observations retain their original
executor/date: they are not fresh executions by this reviewer. Their pins
and supported local scope match; the new finding limits their population.

| Fresh execution | Result |
| --- | --- |
| Ten sources × two producer profiles × five build routes | 98/100 contract expectations |
| Same population on dist | 98/100 |
| Actual classic bundle, ten sources × two profiles | 19/20 |

Routes are native check, checked compilation, stripped compilation,
strict Public and modular browser. Native routes repeat between stages.
Classic is separate; APIs and classic run under Deno, not an interactive
browser. No separate Public stripped mode is exposed or counted.

All five misses across the three grids are one independent finding:
two unused generic declarations with the same `Value` case compile to
duplicate flat JavaScript `function Value` declarations under ordinary
strict Public/browser/classic. Compilation reports success, but execution
fails before the program starts with `SyntaxError: Identifier 'Value' has
already been declared`. Native and explicitly frozen selection pass. This
newly exposed prior defect violates declaration identity and usable local
compiler composition; it holds PA-01 and PA-04. It is not an acceptable
diagnostic or an Arc05 imported-metadata exclusion.

```lykn
(type (First T) (Value :T value))
(type (Second T) (Value :T value))
(console:log "unused local declarations")
```

The remaining 98 expectations per build/dist grid and 19 classic
expectations pass: invariant rejection of `Box<number>` → `Box<any>`;
same-instance alias preservation; actual ESM mutation through a stored
alias; owner-intact versus copied-object fallback; capture, validate and
reconstruct an Option; mutation of a Child under a frozen outer Box;
stale applied `Child<number>` rejection and its fresh counterpart;
rejection of an unvalidated property reread after validating a different
snapshot; missing nested `Result:Ok Option:None` coverage; and a composed
host → Option → expected Result → alias → nested selected typed prefix →
numeric consumer preserving `0 ml`.

The ESM writer is authored in `foreign.lykn` and compiled to `foreign.mjs`.
Ordinary mutation changes the actual case field to a string while owner
selection still succeeds. Validation reconstructs None. Frozen outer
replacement throws and the unchanged number reconstructs Some. A frozen
Box does not prevent replacement of the mutable Child's field.

## Attempt history and scope

The first 90-observation draft had 24 oracle misses: different widening
diagnostics, a real frozen writer exception, the established primitive
dynamic boundary, and the corresponding native frozen rejection. After
reading the existing independent ordinary-alias decision, these primitive
controls are retained as pre-existing boundary evidence, not newly alleged
applied-type unsoundness. Checked scalar calls can throw; stripped calls
can print `changed1`. No new applied instance is justified by that output.

Two subsequent 100-observation drafts had 22 and 14 misses. A direct call
before constructing the wrapper conservatively expired its precursor;
an arbitrary import also disqualifies the native applied-signature
function through its conservative direct-callable scan. Those attempts
do not establish stale applied admission. The final local applied control
uses a separate seeded direct call before constructing the actual child,
with a local opaque writer and its no-write counterpart. Both profiles and
all routes then reject only the stale case and execute the fresh case.
The real imported writer remains exercised independently in the dynamic
validation/reconstruction consumers. Original attempts are preserved.

One exploratory native profile invocation incorrectly combined `-o` with
the frozen producer flag and was rejected as unsupported; the corrected
direct stdout invocation was used. Initial helper compilations emitted
unused-name warnings for variables referenced in loops/try bodies; the
executed populations above demonstrate that those bodies ran.

## Initial row disposition

| Claim | Disposition at promoted pin |
| --- | --- |
| PA-01 declarations | Hold: unused owners can erase into conflicting flat case bindings on Public/browser/classic. |
| PA-02 construction | Prior exact supported constructor evidence retained; fresh alias/reconstruction and contextual Result composition pass. Await assembled CC coverage before full row disposition. |
| PA-03 selected payloads/coverage | Fresh composed, missing-inner, snapshot-reread and stale applied controls pass within the accepted boundary. Primitive dynamic controls retain their documented limit. |
| PA-04 whole local delivery | Hold on the reproducible declaration-composition failure; assembled packet still to review. |
| PA-05 inference contexts | Prior construction/inference evidence retains its pin/scope; the coordinator/CC fresh 24-case replay is still to be reviewed. |
| PA-06 mutation | Fresh invariant aliases, actual mutation, copied owner, mutable child, stale applied use and validated reconstruction pass within the supported local scope. |
| PA-07 erased representation | Prior local erasure and monomorphic strict-TS evidence remain relevant; final coordinator ABI/cost packet still to review. Generic package export/import declarations remain Arc05. |

## Reproduction

[Initial archive](promoted-initial.tar.gz), SHA-256
`c9e22a6295ab7315d6972b22953439c7f03724a1662e4747eeb31ca01c796de5`,
contains final sources, generated helpers and fixture output, raw JSON,
all final logs and three preserved draft populations. The large classic
bundle is identified by hash above rather than duplicated. Root scratch
is release `target/p11-a04-accept/cdc/fresh`.

Compile the archived Lykn drivers `replay`, `compile-public`, `classic`
with the pinned CLI; compile `foreign.lykn` to `out/foreign.mjs`. Run
`replay.mjs <absolute-release-checkout> build` and then `dist` using
`deno run --cached-only --no-config --allow-read --allow-write=<scratch>
--allow-run`. Concatenate the pinned classic bundle with the compiled
classic driver and execute with the same flags plus `--no-lock` and the
absolute release root. These commands build no shared product.

Correction review and the coordinator's assembled acceptance packet remain
pending. C1 cannot begin on this initial hold.

## Correction 01 · independent replay

Reviewed `cc-prompt-iteration01.md` and the complete four-file private delta
in `codex/p11-a04-unused`, based on `64b8b2e8`. Exact reviewed patch SHA-256:
`2bf8d326b0afb11747413f198c249f933a7dd505a7b34973638a56ca3cdb5324`.
The patch only erases original lowered forms belonging to an inactive,
module-local generic declaration after validation. Active owner namespace
emission and selected frozen producers retain the existing path. It uses
the recorded declaration's exact output nodes, so it does not erase a
separate user binding merely because its spelling matches a case.
Monomorphic legacy emission and the export guards remain unchanged.

The independent review covers the canonical implementation, its identical
embedded mirror, the runtime regression test and updated declaration-erasure
expectation. The latter replaces obsolete expectations that unused generic
cases leak flat functions; the monomorphic Pair control remains emitted.
No supported syntax, producer selection, ABI, inference policy or size cap
changes. Raw unqualified generic names and flat exports remain outside the
contract; their accidental old Public definitions are not preserved.

Final independently checked identities:

| Input | SHA-256 |
| --- | --- |
| Candidate native CLI | `0189d1969216c5e77e03a27b241bc127eba05b943ab63aad2161d6a5b4b4b9f1` |
| Canonical, embedded, build and dist type context | `e26c9739de5f8ecc3a9740a9bc273d312c5205eb35675be682c8d672eb70809a` |
| Actual classic bundle | `018d5073f77f960eb848c151730a6e2dcf95949c6eec61c0cca6e7a57fdca4f5` |

| Fresh candidate execution | Result |
| --- | --- |
| Build: 18 sources × two profiles × five routes | **180/180** |
| Dist: same population | **180/180** |
| Actual classic bundle | **36/36** |
| Admitted generated build/dist file pairs | **96/96 byte-identical** |
| Native local identity audit | **Four profiles/modes pass** |
| Real promoted monomorphic package consumer | **Eight assertions and stripped-package identity pass** |

Each 180-row stage has 60 static rejections, 24 admitted check-only
observations and 96 successful emitted-program executions. Classic has 12
static rejections and 24 successful executions. No expected abrupt completion
is hidden in these totals. Native observations repeat between build/dist.
Product preparation belongs to the coordinator; the reviewer built no
shared output and consumed these products before the coordinator's frozen
full-gate rerun.

The final population adds unused duplicate cases, neither/either/both owners
used, independently declared/exported Value functions and Value/Empty
bindings, legacy flat Value/Plain cases, shared zero-field singleton identity,
cross-owner inequality and invalid unused duplicate binders. The original
mutation, reconstruction, invariance, nested coverage and actual composed
consumer cases all remain selected. The original declaration failure now
executes correctly on strict Public, modular browser and actual classic.

The first 180-row candidate draft expected an owner-name value shadow to
work and missed ten expectations. The exact source rejects at the promoted
baseline too: native reports unsupported generic owner values, Public
reports a bare generic owner has no value instance. Source inspection shows
this correction does not touch those earlier parametric checks. The final
population retains the source as an explicit compatibility rejection, with
baseline logs and its original positive draft under `attempt4`; it is not a
newly accepted value-shadow feature or a hidden product regression.

The local identity audit compiles actual number/string applications and
compares namespace, token and factory counts, shared singleton identity,
different owner identity and independently evaluated identities. It runs
twice per ordinary/frozen and checked/stripped output. This is a fresh
candidate replay of the coordinator's legal local witness. The separately
executed ESM package consumer reads the coordinator's actual promoted
monomorphic package outputs and checks eight runtime assertions plus the
stripped package's freeze and independent singleton. It does not turn them
into candidate-built generic package evidence.

[Candidate replay archive](candidate-replay.tar.gz), SHA-256
`d5b10ae8d7cef6d0882b9bc547d4d5cf2cb47130e183cd075507f9b54d701a9e`,
contains the final 18-source manifest, drivers, emitted outputs, raw JSON,
statistics/parity logs, identity audit, preserved candidate draft, baseline
compatibility controls, exact reviewed patch and identities. Replay uses
the same commands as above with private candidate checkout substituted.
The actual classic bundle remains identified by hash rather than duplicated.

Independent source and product replay pass. Final frozen-gate and assembled
correction-packet inspection remain pending before the final seven-row verdict.

## Final assembly and seven-row decision

**Accept PA-01–07 for the bounded local Arc04 delivery on private compiler
`7afe1df860a98ea9a8662dbc85f36fc8eae4a3b4` and unchanged Book
`9c769baf9405f0ae01360d013f4afa51acae874e`.** No blocking finding remains
in the reviewed correction or assembled local acceptance evidence.
The source and Book trees are clean. The committed four-file patch is
byte-identical to the independently reviewed patch above.

Reviewed the coordinator's `artifacts/acceptance/candidate.md`, receiving
`cdc-verification.md`, CC reports and the current raw gate/consumer logs.
The [candidate archive](../candidate.tar.gz) hashes to
`b4af4f6f374968bf424df559a3aaf094e1a5294548680ea3644110a4bc65642e`.
Its frozen `pass2/make-check.log` is byte-identical to the live successful
gate log, SHA-256
`c9264f69baa26822d4f8dc7cb9c5bdc590b0ed4d6c0b0048e22a6fbd29571f9f`.
The final gate reports build/lint/Rust success, **1,889 JS/Lykn tests with
121 steps**, **496 documentation tests**, and combined success. The
pre/post committed-tree diffs are empty. All six `pass2/compare.log`
identities pass for canonical, embedded, build, dist, CLI and classic
products, and the reviewer independently remeasured the same hashes after
the rerun. This is inspected coordinator full-gate execution, not a claim
that this reviewer rebuilt or reran the shared gate.

The frozen pinned-Deno 2.7.7 size log reports **104,395 gzip bytes** under
the temporary 110,592-byte cap, leaving **6,197**. The 27,906 historical
baseline and existing astring export-condition warnings remain explicit.
No permanent budget amendment follows.

The coordinator's raw PT-06 comparison reports 34 sources and 204 route
observations with no differences from the promoted run, covering all 24
constructor/context cells plus ten branch/ABI cases. The accepted 24-cell
population is 17 positives and seven static negatives, not 24 successes.
The additional coordinator suites retain 140 per-stage payload-sequence
checks plus 28 shared classic observations; 230 match/alias checks plus
46 shared classic observations, with 60 identical Public/browser pairs;
and 60 nested checks plus 12 shared classic observations. Their verifier
logs report 168/168, 276/276 and 72/72 per stage respectively. Shared
classic runs are not double-counted as separate executions.

Inspected the candidate ABI log: 11 successful compiler controls, nine
audits, eight runtime assertions, stripped-package identity, valid strict
TS consumer, and expected readonly/wrong-evaluation diagnostics TS2540
and TS2322. The candidate identity log matches four configurations. The
17 application-cost outputs retain accepted hashes. Actual Book logs
report 24/24 teaching cases, 50 enabled examples across eight sections and
five enabled §10.2 examples, with the stated explicit skips. Relevant
Book mutation, snapshot/reconstruction, selected and nested payload
lessons match the accepted compiler boundary. These coordinator runs are
inspected evidence, separate from this reviewer's fresh executions.

| PA ID | Final independent disposition |
| --- | --- |
| PA-01 | **Verified locally.** Retained lexical scope/arity/diagnostic controls and current full gates remain applicable; fresh duplicate-owner and invalid-unused controls discriminate the repaired emission. Separate functions, values and exports survive. |
| PA-02 | **Verified locally.** Retained nested/recursive/legacy construction proof and current 24+10 candidate replay establish owner/instance-preserving construction. Fresh independent aliases, reconstruction and contextual Result consumers compose with it. |
| PA-03 | **Verified within the admitted local boundaries.** Fresh nested selected typed-prefix use, missing-inner coverage and stale applied controls pass across native checked/stripped, strict Public, staged/browser API and classic. Existing ownership/guard/recursive evidence and conservative exclusions remain explicit. |
| PA-04 | **Verified privately on the corrected pair.** Independent build/dist/classic composition, exact committed correction, frozen full gate, current Book/guide and package evidence complete the receiving review. The original promoted pair is still recorded as failing. |
| PA-05 | **Verified locally.** All 24 agreed inference contexts and ten edge cases retain current candidate results, including conflicts, missing information and repairs. No implicit dynamic solution is counted. The patch changes inactive emission after validation and does not alter inference. |
| PA-06 | **Verified within the recorded mutation policy.** Invariant writable widening rejects. Actual aliased JS mutation, intact owner/copy fallback, frozen-outer mutable child, stale applied-use rejection and validated reconstruction discriminate the claim. Primitive dynamic calls retain their separate checked/stripped behavior. |
| PA-07 | **Verified for local erasure and the supported monomorphic interface.** Fresh independent singleton/token/factory/evaluation checks, identical stage output and inspected strict-TS, declaration, cost and browser-size controls meet the row. Generic imported/exported metadata remains Arc05. |

This acceptance does not expand primitive static checking, imported generic
proof, callable quantification, general Result propagation, public producer
defaults or the browser environment claim. The missing exact historical
31-source packet remains missing; its accepted 28-source behavioral
replacement is not relabelled as recovery. Other recorded guard, formal,
call-result and source-position limitations retain their existing owners.

Release `64b8b2e8` remains unchanged and retains the initial held result;
this is acceptance of the clean private correction, not an assertion of
release promotion, hosted CI, publication or Project11-wide completion.
The coordinator owns subsequent authorized integration and planning records.
