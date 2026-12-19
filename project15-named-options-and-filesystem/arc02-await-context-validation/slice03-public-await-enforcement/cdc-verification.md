# Final public await S03 independent CDC review

Date: 2026-12-19 UTC. Independent CDC, assigned Sol 6.1 High.

## Pin and disposition

Reviewed **a5f44b3b3501c5d642f596ed23e9e1e1b55b9bfc**, tree
**c9aa80a7e6cd125b39a3ef477bbf0cb32ccefbdb**, clean dedicated
`lang/.worktrees/named-options-fs`. Source/Git were not mutated.
HEAD/tree, clean tracked state and `git diff --check HEAD^ HEAD` checked.
Compared the actual product diff with accepted formal-origin 8c669908
and accepted native adfd8747. The 24-path final inventory matches except
the deliberately superseded guide07 entry. Its exact amended SHA-256 is
`00826e820fd34a1479824f103ceaa85ddd5e57f70a8905eb3144cacacef309c5`;
the sole dc61b304→a5f44b3b change is that property-access correction.

**HOLD PA-01–03 for one consolidated class-member authority defect.**
The full committed canonical gate passes, but actual wrapped constructors
and accessors receive authority that the native contract explicitly denies.

| Row | Disposition | Evidence |
| --- | --- | --- |
| PA-01 | HOLD | Async wrapper incorrectly grants await authority to constructor/get/set bodies; all three native counterparts reject as synchronous. |
| PA-02 | HOLD | The same context error emits invalid async constructor/accessor JS on all four public routes. Other replayed source/generated-wrapper, scope, fragment and macro controls pass. |
| PA-03 | HOLD overall; gates accepted | Exact canonical/docs/size/cold/mirror and 104-route preservation receipts pass. Final composition remains incomplete until the class rule is corrected and independently reviewed. |

## Consolidated blocking finding: wrappers cannot make these bodies async

`expandClassMember` accumulates `asynchronous` through wrappers and then
unconditionally selects Async for any non-field member. It does not restrict
that authority to ordinary methods. The accepted native validator grants
Async only when `member.grammar == ClassMemberGrammar::Method`; constructor,
getter and setter bodies remain Sync.

Actual independently authored sources:

```lisp
(class C () (async (constructor () (await 41))))
(class C () (async (get value () (return (await 41)))))
(class C () (async (set value (x) (await x))))
```

Each compiles on public Source, browser package, actual browser expander
and lax Source: **12/12 incorrectly admitted cases**. Actual generated
output includes `async constructor`, `get async value`, and `set async
value`; all twelve fail JavaScript parsing. These are not synthetic IIFEs
mistaken for source callables. Current native **check and compile reject
all six corresponding attempts** with `await is not allowed in synchronous
callable`, preserving seeded compilation output.

Minimum correction: derive class body authority from actual member grammar,
matching native: ordinary method plus explicit async wrapper may use Async;
constructor/get/set remain Sync. Keep formal expressions Formal and fields
Field. Preserve surrounding authority for executable member keys. Do not
repair general unsupported async-wrapper grammar or change source programs
to avoid the diagnostic.

Corrective oracle: direct and macro-produced await/for-await-of in wrapped
constructor/get/set body reject before output, through strict public,
browser, browser-expander, lax and applicable fragment paths. Preserve
native synchronous diagnostics and seeded native outputs. Ordinary async
methods remain legal. A nested independently async callable in any of
these synchronous members still owns its own suspension context.

Those positive discriminators were actually run: three nested async callback
cases (constructor stores one, getter returns one, setter stores one) and
an ordinary async method each print **41 on all four routes, 16/16**.
The macro-produced callable under async also prints **41 on all four
routes**, so this finding does not justify automatic async promotion or
blanket rejection of async descendants.

An async constructor wrapper **without await** independently still emits
invalid JS on all four routes. That is a separate existing writer/grammar
admission limitation. It is not made a new lexical-repair requirement:
the blocker is the explicit source suspension authority mismatch above.

## Source review and successful policy evidence

Inspected source-execution facts, original admission, macro fixed point,
resolution gate, callable/default/class transitions, scope extension,
ordinary/deferred cloning, classifier yield/tilde rewrites and scoped-let
computed-key projection. Source admission is recorded without interpreting
heads. Effective operators are checked after lexical binding dispatch;
macro payload receives call-site context, with targeted async propagation
to the produced callable. Generated functions without source-callable facts
inherit surrounding authority, preserving transparent completion wrappers.
Formal-origin names select Formal after early lowering. Explicit raw/lax
callables have an admission path; the raw writer remains lower level.

The independently replayed preserved Lykn-generated observers record
**96 bounded + 8 imported-surface routes = 104 observations** against
the exact candidate source. A separate Lykn audit matches the author
records' case/route, emitted JS or diagnostic, and runtime stdout.
These are mixed positive/negative/raw-boundary observations, not 104
successful executions. Original packet copies remain separately named.

The replay covers multi/iterator defaults and balanced visibility, same-
versus other-clause async, macro formal/payload, nested synchronous
descendants, computed/static keys, bound ordinary calls, fragment and
strict/lax/raw admission, scoped-let/try cleanup and imported surface
module isolation. Source alias macros execute in the same caller scope;
their imported spelling does not grant async authority. Browser imports
remain explicitly unavailable. Canonical imported-alias rejection and
positive execution tests pass. The scoped-let computed-key bound-async
witness now executes **41**, rather than the previous wrapper error.

The strict top-level bare-kernel diagnostic remains earlier than body-await
validation. No automatic async, second macro evaluation or raw-writer policy
is claimed. The missing class grammar discriminator is the single
substantive lexical finding identified by this review.

## Exact gates and literal documentation

Independent committed command
`CARGO_NET_OFFLINE=true DENO_NO_UPDATE_CHECK=1 make check` exits **0**:
**2264 Rust tests in 66 groups**, **1818 JS/Lykn tests, 121 steps**,
**491 documentation tests**, with existing native await suite **5/5**.
Formatting, lint, clippy, citation/dependency and remaining canonical gates
pass. Source was frozen throughout this independent gate. Existing recipe
registry/dry-run behavior was not replaced or relabelled network-free.

`make bundle-size-check` passes: **85869 / 92160 gzip bytes**.
`make build-dist` stages the five packages. Full source/embedded mirrors
compare equal. Source-execution.js matches across source, embedded, built,
staged and fresh extracted cold package, SHA-256
`9eab25a9550b335a7ed3e6736d8749d1b814be4e3b2accf6c278729f1a83db4f`.

Owned exact release executable SHA-256:
`cd5fe0ae016b8374fb09923211c1c3d74b1489d80d44af8bc0abb21758d5dbd9`.
Fresh XDG runs execute the source await example (**42**) and macro-alias
example (**The guard passed.**). Cached dependency inputs were reused;
this is not a fresh-toolchain or uncached-dependency claim.

The exact guide07 process-all fenced definition was extracted unchanged
into owned scratch, with an explicit process-item provider and ordinary
property-shaped options. Native and all four public routes print
**[2,3]**, **[4]**, **AbortError** for non-aborted, absent signal and aborted
signal. The generated condition is ordinary property access. These are
**4/4 extra public executions**, completing 20 positive executions in the
extra class/guide matrix. The earlier some-> property bug remains retained
in the author's original/fixed guide receipts. Guides03/11 and the amended
guide07 are also exercised by the exact independent documentation gate.

## Retained limitations and evidence

The historical unmatched-delimiter reader timeouts, public-valid balanced
fixtures' pre-existing native no-method role rejection, typed generator
yield/await synchronous check-IIFE defect, quoted await emission and native
ungrouped awaited class base keep their established separate dispositions.
They were not converted into policy success or folded into this correction.
S03 composition must continue to retain the native diagnostic-role limit
instead of accepting an unrelated earlier error as the desired await error.

Independent packet:
[artifacts/cdc-a5f44b3b.tar.gz](artifacts/cdc-a5f44b3b.tar.gz), SHA-256
**f9b0d5bf8ca848697982a8c1102046f11954a89fe4eb3a336eddc257d97c005c**.
It retains the 104-route replay, author observation copies, authored Lykn
controls, exact emitted JS and runtime diagnostics, native seeded rejection,
guide literal, gate/cold/mirror/source identities and attempts. Owned
binary/XDG/build directories and source symlinks are excluded for size;
exact pins/hashes remain, and scratch is available.

- Canonical log: `05e8bf95b75555cb03943c2630004037974fa29f0d6eac70f030e353c4915246`.
- Class/macro results: `9bca9ab4967b3d127f3438af6bb95cd4afdcd8fcc30996e0f59bfeddbe3109cb`.
- Positive/separate grammar/guide results: `cb3850354f132c19feb5a086caf2ed1177bf12645df4d5fb5a40eb1e3c72f282`.
- Native seeded results: `613305333c8f5b8e7b40dc27229893886969e5d9164d12b5529dd88b98dfc477`.

The author attempt archives and original inventories remain untouched.
My first no-await wrapper scratch input had an extra closing delimiter and
stalled the reader worker; only that owned worker was terminated. The input
and interrupted results are retained, and the balanced retry supplies the
separate writer observation above. Initial guide extraction and audit
observer errors are retained; the successful literal and audit are separate.
No generated JS was hand-repaired, no source changed, and no failed setup
is counted as product acceptance.

Retrospective: the source/generated callable distinction and formal bridge
substantially improve the public compiler, but authority must also respect
the callable grammar inside a class wrapper. A green broad matrix omitted
that small cross-product. Correct the shared class-region decision and add
the discriminating tests, preserving nested independent async ownership.

**Source/build/runtime lease released to root.** All PA rows remain held
for the bounded correction and independent corrected-checkpoint review.
No source/Git mutation, release or project closure was performed.
