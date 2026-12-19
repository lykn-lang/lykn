# Native S01 independent CDC review — 2026-12-19

Independent Sol 6.1 High CDC review of Luna 6 High CC's frozen candidate.
Source/build/runtime lease is released at this handoff. No source or Git
mutation was made; all research helpers were authored in Lykn.

## Exact candidate and verdict

Source `05aeddae4f161a54469449d1d8da30ba30538f0f`, tree
`7e1a06e5c4d3d2f206186938f3ee7fa9aef4cda6`, dedicated
`codex/named-options-fs` worktree, compared with accepted Arc01 `ee3ee6e4`.
HEAD/tree and clean source status were checked before/after review. All
11 source SHA entries match. CC archive hash matches
`b523e2f80a9ea2559ab3cc64ea3c9af4f9a08e76b3ccefcab5779469fba3859d`.
All changed code/tests/docs and affected scope, lexical-region, binding,
expander, analysis and writer consumers were inspected.

**HOLD NA-01–03 for one substantive role-projection defect.** The canonical
gate is green, but the new validator misses executable computed binding
keys. This incomplete implementation of the requested admission contract
must be corrected before slice acceptance. Do not fold the separately
observed pre-existing emission defects below into that correction.

| Row | Disposition | Reason |
| --- | --- | --- |
| NA-01 | HOLD | Actual prohibited awaits in computed formal/binding keys pass check/checked/stripped/kernel/lax and workspace build/dist. |
| NA-02 | HOLD | Executable computed-key slots are omitted from traversal; their key macro and parameter-shadowed call also fail to expand/resolve. Other tested region/data/contract controls pass. |
| NA-03 | HOLD overall; gate receipts verified | Historical negative reconciliation, examples/guides and canonical/delivery checks are supported, but do not establish complete lexical correctness while the executable-slot gap remains. |

## Blocking finding — computed binding keys are executable slots

`classifier/await_context.rs:288` relies on `clause.default_paths`; ordinary
bind/kernel declaration/loop/class-method paths likewise consume projections
that include defaults but omit computed selector expressions.
`lexical_regions.rs:386` handles raw alias targets/defaults without projecting
the admitted `(alias (computed expression) target)` key expression. The
writer explicitly emits that key with `emit_expr` inside brackets
(`codegen/emit.rs:1568`). It is executable, not a static pattern name.

Minimal formal counterexample:

```lisp
(bind value
  (async (kernel:=>
    ((object (alias (computed (await "answer")) answer)))
    answer)))
```

All five CLI routes accept it. Checked/stripped emit
`const value = async ({[await "answer"]: answer}) => answer;`, then Deno
rejects `Illegal await-expression in formal parameters of async function`.
Seeded output is overwritten because the compiler incorrectly accepts it.
The illegal await is directly in an actual formal region, not a synthetic
IIFE introduced during emission.

The complete independently authored examples remain in the compact packet:

| Input | Actual check/compile outcome at candidate | Required policy |
| --- | --- | --- |
| `computed-formal.lykn`, exact source above | check/checked/stripped/kernel/lax all 0; checked/stripped runtime 1 | Reject await in formal initializer, including explicit async callable. |
| `bind-computed-sync.lykn`: `(func value :args () :body (bind (object (alias (computed (await "answer")) answer)) (object)) answer)` | all five routes 0; both runtime 1 at computed key | Reject await in synchronous callable. |
| `const-computed-sync.lykn`: same body using `kernel:const` | all five routes 0; both runtime 1 | Same synchronous-body policy; do not exempt kernel declaration patterns. |
| `method-computed-formal.lykn`: `(class Value () (async (method ((object (alias (computed (await "answer")) answer))) (return answer))))` | all five routes 0; both runtime 1 | Reject formal await even in an async method. |
| `loop-computed-key.lykn`: sync func containing `(kernel:for-of (object (alias (computed (await "answer")) answer)) (array (object (answer 41))) (console:log answer))` | all five routes 0; both runtime 1 | Key inherits surrounding sync-body restriction; loop pattern is not inert data. |
| `macro-computed-formal.lykn`: a whole async arrow/formal with the await is produced by `make-value` | all five routes 0; both runtime 1 | Apply the same formal restriction after expansion; do not use macro origin to grant authority. |
| `computed-bound-head.lykn`: `(kernel:function lookup (async (object (alias (computed (async 5)) answer))) (return answer))`, invoked with a callback selecting `answer` | native all five routes 0; both runtime 1, emitted `[async 5]`; actual public Source resolves the parameter call and executes 41 | Resolve key calls in the formal parameter environment; bound `async` is an ordinary call, never an async wrapper. |
| `macro-computed-key-number.lykn`: ``(macro selected-key () `41)`` used at `(computed (selected-key))`, caller selects property 41 with value 41 | native all five routes 0; both runtime 1 because `selectedKey` remains undefined; actual public expands the key and executes 41 | Expand the executable key macro once in its real formal environment. This is ordinary existing macro expansion, not a new helper interpreter. |

A fresh runtime-package workspace containing the formal counterexample
successfully runs native `build` and `dist`, both exit 0, and stages the
same invalid JavaScript. This proves the gap is in the shared semantic
preparation used by actual package routes, not just one CLI formatting path.

`catch-computed-key.lykn` is **separate**: check accepts, but checked/stripped/
kernel/lax compilation already reject `native binding plan: unsupported
binding pattern computed` and preserve the destination. No new catch grammar
or promise of successful emission is required by this correction.

## Corrective design boundary and consumer audit

Fix actual executable pattern projection before await validation, including
resolution and macro expansion. Do not add a text-head await search.
Formal computed keys have the same parameter-environment visibility as
defaults: existing resolver/pass2/binding walks first collect parameter names,
then traverse selected paths. Public `lexical-regions.js` already projects
raw alias computed keys. Static/typed keys and pattern/binder tokens remain
data. Ordinary binding/loop key expressions use their surrounding execution
region; formal/method keys use Formal even when the callable is async.

The shared projection must represent the semantic distinction precisely.
Resolver, pass2, binding and shadow consumers use these paths as executable
slots. Analysis is not entirely generic: `match_subject` uses
`Retention::RawDefault` to retain raw-expression lowering policy, suppress
unsupported native nested-match claims and track assignment/opaque effects;
`lexical_owners` also has ParameterDefault locator names. This is not evidence
that every default always executes. A shared executable-pattern collector
with ComputedKey/Default role information, or an equally explicit audited
raw-pattern-expression contract, can serve the necessary consumers without
silently turning default-specific APIs into unrelated semantics.

Visit computed keys before their target/default expressions, preserve existing
default traversal behavior and structural occurrence identity, and leave the
writer's actual lazy/default/runtime order unchanged. Discriminate macro
expansion count/order, shadowed ordinary heads, nested async function values,
static keys and typed selectors. Revalidate all consumers affected by the
projection rather than patching the validator alone.

## Independent gates and controls

Owned scratch `/private/tmp/p15-native-cdc-05aeddae`. Existing owned Deno
dependency inputs were reused; XDG and fresh snapshot materialization were
separate. No dependency installation or generated-code repair was introduced.

- Unchanged canonical `make check`, with authorized local listener access:
  exit 0; all Rust suites pass, 1809 JS/Lykn tests with 117 steps, 491 docs.
  Original CC attempts 1–8 remain retained; this reviewer did not alter
  assertions or gate recipes. The canonical recipe retains its existing
  registry/dry-run behavior; this is not a network-free gate claim.
- Targeted current-source suites: async_expression_values 2/2,
  await_context 3/3, contract_predicate_lowering 15/15. The await test itself
  covers 20 negative sources x five CLI modes and 13 runtime positives x
  checked/stripped, plus precedence/kernel/quote controls. These denominators
  do not include the previously missing key geometry.
- Separately authored matrix logs contain 19 input runs x five routes =
  95 check/compile records, plus actual runtime records where emission
  succeeds. They include the blocking and positive/unrelated controls;
  negative runtime results are retained, never counted as policy success.
- Independently checked normal positives include nested async callback in a
  sync creator and an async body with binding-pattern default. Nested sync
  macro await, sync class key and async-wrapped constructor await reject in
  all five modes and preserve seeded output. Unsupported if-let pattern
  remains rejected; no new support is inferred.
- `make bundle-size-check`: exit 0, gzip 84960 / 92160. `make build-dist`:
  exit 0, five packages. Actual staged testing alias compiles/executes and
  prints `staged testing passed`; actual new await example prints 42.
- After the canonical gate, an owned snapshot of the exact release executable
  hashes to `5605e7fbf379ace83ba9190cfd5a62db660b1ed85ad6664fd23652f4c53a5381`.
  From a new XDG directory it runs await and macro-alias examples successfully.
  Its cold embedded loader equals canonical/staged bytes, SHA-256
  `bedb1f8691eb2515bb8876b9f24d07c21aab4be6478037446c6cca9a66a401aa`.

The historical direct-formal-await and invalid-earlier-sync expectations were
changed to native preparation rejection while valid nested async defaults,
static await keys, directive, S28 try/scoped-let and promise controls remain.
That oracle reconciliation is justified. Low-level raw Rust writer admission
is unchanged; Source/native CLI policy is not silently imposed on that API.

## Separately reproduced pre-existing emission defects

These observations were reproduced, not inferred from CC's description.
Base native input is the immutable accepted Arc01 snapshot with digest
`761c052898fcdb17b79a45283e760dee093acbe6dc7713b2c89dcc3ed168947b`.
Public Source uses an immutable archive at `ee3ee6e4`; no public compiler
files change in `ee3ee6e4..05aeddae`, so that is also the current public code.

| Witness | Native base ee3ee6e4 | Native current 05aeddae | Public ee3/current code | Disposition |
| --- | --- | --- | --- | --- |
| Typed async generator `(yield (await 41))` | checked compile 0, runtime 1 | checked compile 0, runtime 1; stripped runtime 0 printing 41 | compile 0, runtime 1 | Synthetic synchronous yield-check IIFE contains await. Source region is legal; separate Project03 emission follow-up. |
| Ungrouped module-level awaited class base | compile 0, runtime 1 | checked/stripped compile 0, runtime 1 | compile 0, runtime 0 printing 41; public parentheses are correct | Native emits `extends await ...` without required grouping. Separate Project03 native writer follow-up. |
| Quoted await data inside sync func | compile 0, runtime 1 | checked/stripped compile 0, runtime 1 | compile 0, runtime 1 | Existing raw `quote(await 1)` emission; quoted data must remain excluded from lexical await scanning. Separate Project03 quote/emission follow-up. |

The native one-expression `seq` class-base grouping control executes 41;
public rejects that precise source because its seq requires two expressions.
Do not misreport it as a portable positive. Sources, emitted JS and actual
stderr for all these boundaries remain separate from the lexical correction.

## Evidence and review retrospective

Independent [receipts](artifacts/cdc-receipts-05aeddae.tar.gz), SHA-256
`f6086ae07dcc19545d9f6767e1c61d0c54ab8fa452844994f5cf7af44d6dbb21`,
contain exact owned inputs/harness, route and runtime observations,
workspace build/dist payloads, full canonical/targeted/delivery logs,
separate base/public/current emission observations, reviewed patch and
snapshot hash. Caches, binary payload and CC's duplicate full logs are
excluded; CC's original archive remains unchanged. The owned executable
snapshot remains available in scratch for future immutable comparison.

Reviewer harness setup failures (surplus parenthesis, wrong cond marker,
consequent missing output), the string-key exploratory macro failure and
the incorrect guessed planning/output paths are explicitly retained in
`reviewer-setup-attempts.md` and raw outcomes. A separately named numeric
macro control replaces none of that evidence. No empty or missing output
execution is used as success evidence.

The main review lesson is semantic: a role-aware validator is only as
complete as the executable-slot projection it consumes. A broad green
matrix without computed binding keys missed both illegal suspension and
pre-existing resolution/expansion faults in the same slots. Extend one
precise semantic substrate, preserving actual scopes and raw/default
policies, then replay the discriminating cases and required full gate.
Keep allowed-source emitter failures separate so the validation repair
does not grow into an unrelated code-generator rewrite.

No new slice close, release action, publication or source repair was performed.
All three NA rows remain held pending the bounded corrected candidate.

---

## Correction01 final independent disposition — 2026-12-19 UTC

The initial review above remains historical evidence. This appendix
supersedes its HOLD for the corrected checkpoint only.

Source **`adfd87475f000697494bf26206e0bfc6a7a2de29`**, tree
**`eb8315ebe9ff34444f63568939f99bec8efe6a1d`**, in the same dedicated
`codex/named-options-fs` worktree. All 19 correction source/fixture hashes
match `artifacts/correction01-source-sha256.txt`. HEAD/tree and clean
tracked state were independently checked before/after runs;
`git diff --check HEAD^ HEAD` passes. CC correction archive SHA-256 is
`f63ca9b63bcbbfcf0311bfbda5fcc3121b7e5a65464488d4052780964f02dc7a`.
No source/Git mutations were made by this reviewer.

**ACCEPT NA-01, NA-02 and NA-03 at this exact checkpoint.** No remaining
native lexical-await blocker was found in the frozen scope. Public Source
await validation remains Arc02 S02; this is not Arc02 or project closure.

| Row | Corrected disposition | Independent evidence |
| --- | --- | --- |
| NA-01 | ACCEPT | Direct and macro-produced computed-key awaits reject in formal/sync roles across check, checked, stripped, kernel and lax routes, preserving seeded compile destinations; actual raw .lyk and package build/dist routes reject too. |
| NA-02 | ACCEPT, bounded native scope | Original bound-call/numeric-key macro cases execute 41; ordinary/grouped/scoped bindings, loop keys, typed/static data, nested callable authority, once-only expansion and runtime default order pass. Catch emission grammar is not extended. |
| NA-03 | ACCEPT | Shared consumers inspected; historical reconciliation retained; exact independent canonical, actual staged consumers, cold executable, source examples and size gates pass. Known prior emission/public limitations below remain explicit follow-ups. |

### Shared role and scope review

The correction replaces the incomplete default-only projection with private
`PatternPath`/`PatternRole::{Default,ComputedKey}` facts. It projects only
the executable expression of raw alias computed keys, before their nested
target/defaults. Typed/static keys remain data. Existing nested default
traversal is retained; the writer itself is unchanged. These APIs are
`pub(crate)` implementation details, not a new public Rust API.

Resolver and pass2 use the projection for real formal/class environments,
ordinary/kernel declarations, grouped/scoped bindings and loop patterns.
Declaration and loop keys use their established surrounding scope; formal
keys see the callable parameter environment. Dispatch remains resolution-
aware: a visible bound `async` in a key is an ordinary call. Binding and
shadow walks use the same selected expressions rather than dispatching
static pattern markers as forms. The validator applies Formal to actual
formal slots and the surrounding Module/Async/Sync authority to body keys.

Analysis was not blindly renamed to imply eager default evaluation.
`match_subject` explicitly retains `RawPatternExpression` policy and
suppresses claims about native nested matches in raw-emitted pattern
expressions while observing effects. Lexical-owner paths include a distinct
`ParameterComputedKey` locator and occurrence paths for module/binding
pattern expressions, rather than labelling every key ParameterDefault.
Existing typed parameter, match/guard, owner/binding and contract suites
remain green. No writer evaluation order change is claimed.

### Actual corrective matrix

Owned scratch: `/private/tmp/p15-native-cdc-adfd8747`. The original input
sources were copied unchanged from the first independent review packet;
new records are separate. `matrix-results.json` contains **20 sources ×
5 routes = 100 route receipts**. Sixteen lexical-policy sources have the
required outcomes in all 80 routes. The other four sources deliberately
retain three known emission observations plus the older string-macro
observation described below; their runtime failures are not counted green.

| Original witness | Corrected check/compile policy and runtime |
| --- | --- |
| raw computed formal, ordinary bind, kernel const, async class-method formal, for-of key, whole macro-produced formal | All six reject in all five routes with the correct formal/synchronous diagnostic; seeded destinations remain intact. |
| resolved `async` callback in formal key | All five routes accept; checked/stripped execute 41. |
| numeric key macro in formal | All five routes accept; checked/stripped execute 41. |
| catch key containing prohibited await | All five now reject the synchronous await before unsupported emission; this is narrower admission, not added catch grammar. |
| original nested async positive, body default positive, macro/sync-class/constructor negatives | Expected original legal/illegal region outcomes retained. |

Separately authored `extra.lykn` contains **15 sources × 5 routes = 75
route receipts**, with no final oracle mismatch. Thirteen runtime-positive
sources execute in both checked and stripped output (**26/26**). They
cover ordinary/grouped/scoped bound-async key calls, for-of bound callback,
for-await-of awaited key inside async body, raw var/let numeric key macros,
typed nested static await key, static raw key, nested async function value,
nested synchronous function rejection, macro-produced sync await and the
following order/count controls:

- Actual runtime destructuring prints `41 key,outer,inner`, proving the
  computed key precedes the outer lazy fallback and then the inner default.
- Pure Lykn-authored surface callbacks return proper AST nodes and record
  compile-time visits. Function projection prints `41 key,inner,outer`;
  class projection prints `41 key`. Each structural macro occurrence
  expands exactly once, with the preserved default traversal order.

An independent raw `.lyk` formal replay rejects **5/5**, preserving all
seeded destinations. A catch pattern without await checks successfully
but all four compile routes reject the existing unsupported computed
binding pattern and preserve output. This corroborates the explicit catch
boundary without silently broadening grammar.

An actual disposable package uses matching source directory/metadata short
name `probe` and seeds the real build/probe/mod.js destination. Invalid
formal source rejects both build and dist, preserving that build seed.
Build also leaves the seeded stage alone; **dist clears the previous stage
before rejecting**, so no staged-file-preservation claim is made. Replacing
the input with a valid async-body computed key makes build and dist succeed;
the actual staged mod.js executes 41. The CC workspace test seeds `probe`
while its package metadata short name is `await-probe`; this independent
matching-name control supplies the stronger actual-destination evidence.
Aligning that test's seed path is a nonblocking test-maintenance follow-up.

### Canonical, staged, cold and size evidence

Independent unchanged command
`CARGO_NET_OFFLINE=true DENO_NO_UPDATE_CHECK=1 make check` exits **0**.
Rust suites (including all **5/5 await-context tests**), clippy, formatting,
syntax/lint and cited-path gates pass. The JS/Lykn suite reports **1809
passed, 117 steps, 0 failed**; documentation **491 passed, 0 failed**.
The existing canonical recipe and its registry/dry-run behavior were not
replaced. No new dependency acquisition or gate bypass was introduced.

`make bundle-size-check` exits 0: **84960 / 92160 gzip bytes**.
`make build-dist` exits 0 and stages the five existing packages. A real
consumer imports actual staged testing macros using a supported relative
specifier. Native and unchanged immutable public compilation and execution
both pass, printing `staged testing passed`. The source await example
prints **42**; the alias example prints **The guard passed.**

After canonical, a fresh owned copy of the exact release executable hashes
to **`d2c7f068ffe5d438c33a84f0ada3653891a763ec0c76e52c37296f4e3abbe549`**.
Both examples pass from a new XDG directory. Built, staged and freshly
materialized embedded `macro-imports-deno.js` bytes all hash to
**`bedb1f8691eb2515bb8876b9f24d07c21aab4be6478037446c6cca9a66a401aa`**.
Existing cached Deno dependencies were reused; fresh XDG is not a claim of
uninstalled toolchain or freshly downloaded dependencies.

### Explicit retained limitations and contrast

The three original emission findings remain witnessed in the corrected
matrix: typed generator yield/await checked output fails while stripped
executes 41; ungrouped awaited class base still fails JS parsing; quoted
await data still emits invalid JS. Their exact prior/native/public
distinctions above remain valid. They are allowed-Source writer follow-ups,
not reasons to scan synthetic IIFEs or quoted data as forbidden Source.

The older `macro-computed-key.lykn` string control was not silently changed
to a numeric success. ``(macro selected-key () `"answer")`` also fails
outside patterns: immutable native ee3ee6e4, original 05aeddae and corrected
adfd8747 all compile it to `console.log(answer)` and fail with an unbound
identifier. The immutable public ee3ee6e4 compiler throws an undefined-node
expansion error. In the original computed-key geometry the two earlier
native compilers leave selectedKey undefined; corrected native now expands
the malformed scalar result to `[answer]`, exposing a TDZ error. The proper
numeric and explicit AST-node callbacks pass. This is a separately witnessed
pre-existing scalar-string quasiquote/macro-result limitation for Project03,
not a remaining native await-role defect. `contrast-results.json` retains
both prior binary identities and exact emitted source/runtime outcomes.

The unchanged public compiler also fails the separately authored scoped-let
computed-key bound-async control with its existing async-wrapper error;
corrected native executes 41. Public ordinary/grouped binding, loop,
for-await, typed/static key, runtime default order and node-returning macro
controls execute as recorded. Therefore public formal projection evidence
must not be generalized into complete public ordinary-pattern parity.
Route the scoped-let limitation explicitly when preparing public S02 or a
bounded follow-up; this native review does not repair or accept it.

My first single-expression object-returning callback, compiled by the
immutable ee3 native compiler, produced an invalid concise object arrow
and failed companion loading (`Unexpected token ':'`). A multi-expression
Lykn callback avoided that separately existing emission problem. Native
base behavior was witnessed; public direct-emitter applicability was not
probed. Neither generated JS nor source implementation was hand-patched.

### Preserved attempts, packet and retrospective

The successful packet is
[artifacts/cdc-correction01-adfd8747.tar.gz](artifacts/cdc-correction01-adfd8747.tar.gz),
SHA-256 **`114f06a5d1c11018db929cb470b21336db7588f314ced88c78fc6669a45cd456`**.
It contains the owned Lykn helpers, exact input/output copies, all matrix,
public/prior contrast, raw/package, cold and gate receipts. Binary/XDG
directories are excluded to keep the packet bounded; identities/hashes and
cold output are included, and the owned scratch remains available.

Selected file digests:

- `make-check.log`: `64205589f9ada0b68bf996f4350915546b2c59d0b3ed4e2434448d0b5c03ab6c`.
- `matrix-results.json`: `dbc81c63cd71b66a102c8d9c88bf207cbccf22b8531d29eeb60739641ca85f49`.
- `extra-results.json`: `0055526202b60386fb167c06c34ed8ad7787fca35550f120929b6e812ea5cfc0`.
- `contrast-results.json`: `03cdcb1e1ee29a3ce7be8d001a36e52a5552e8383832a02f926a88d4d13c4566`.
- `delivery-results.json`: `fb1a84375a294833acf35e45017ba6a73f8991a0179612340d24309e12918ba0`.

Initial extra fixtures had an extra parenthesis, unsupported typed alias
shape, unsupported parenthesized method receiver and misplaced direct
surface-macros directive. Their sources/results are retained under
extra-initial. The next companion-loading failure and exact generated
callback are retained under extra-retry1; final proper callback passes.
An initial public observer omitted module-cache reset, so its shared
counter accumulates across cases; a fresh observer resets all three caches.
The first staged public attempt used an unsupported absolute filesystem
specifier and was rejected; supported relative retry passes. One status
message prematurely called public staging green; it was explicitly
corrected before this final disposition. My first delivery observer assumed
failed dist retained the stage, and its missing-file failure is retained;
the retry records actual removal explicitly. No initial failure is counted
as successful acceptance, and no failing source/oracle was silently erased.

The correction validates the original review's proposed engineering scope:
one precise executable-role substrate fixes diagnostics, name resolution
and macro expansion together. The new tests discriminate static data,
actual callable authority, macro occurrence count and runtime lazy order.
The remaining failures have explicit immutable prior contrast rather than
being folded into lexical policy or hidden by a broad green gate.

**Native source/build/runtime lease released to root.** No release ref,
planning status row, slice close or publication was changed by this review.
