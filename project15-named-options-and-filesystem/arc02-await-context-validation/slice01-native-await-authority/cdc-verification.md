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
