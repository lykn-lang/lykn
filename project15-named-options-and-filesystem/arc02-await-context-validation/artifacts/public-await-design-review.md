# Public await implementation design review

Independent Sol 6.1 High CDC, immutable public source `ee3ee6e4` (unchanged
by native `05aeddae`). Read the prepared S02 prompt, native CDC findings,
actual lexical layouts, expansion dispatch, source emitters, formal helpers,
deferred handoff and clone mechanisms. No mutable source build, source/Git
edit or new runtime probe was needed for this bounded design review.

## Smallest reliable design

Validate **during the existing once-only Source expansion**, using immutable
execution context on expansion environments and narrow private provenance
for real source callable/formal regions that lowering moves. Do not run a
second macro-expansion pass, interpret final generated function shapes as
source boundaries, or infer authority from `isKernel` alone.

Reuse `functionRegionLayout`/`classRegionLayout`, selected keyword groups,
existing binder projections and existing occurrence cloning. Public raw
parameter layout already projects `(alias (computed expression) target)`
keys; retain that behavior. Await and all other executable-slot consumers
must distinguish static typed keys from actual key expressions. Native's
computed-key correction is the activation dependency; use its accepted
scope/negative matrix as the new oracle, not the held initial candidate.

`typeContext.linkExpansion` is a binding/ADT event link, not a general
source-callable or execution-region registry. Writer-origin tags occur too
late, at ESTree emission. Neither supplies the missing formal provenance.
Existing `deferred-function-body` and `sourceGenfuncMarks` demonstrate a
small private WeakMap/WeakSet handoff, but their facts should not acquire
unrelated authority by implication. A single internal source-execution fact
helper, with immutable Callable/Formal facts and explicit copy support, is
justified. Do not export marker constructors through package public APIs.

## Exact hooks

1. `createExpansionEnvironment`, `extendEnv`, any object-spread environment
   construction: preserve a semantic execution region. Start whole-unit and
   fragment roots with module-style authority; entering an actual source
   callable replaces it with Sync/Async. Formal and class-field regions
   restrict direct suspension, while independently nested async callables
   establish their own body authority.
2. `expandExprInner`: respect the lexical-reference gate, surface dispatch
   precedence and user-macro fixed point. Diagnose an await/for-await-of
   only when that operator dispatch actually wins. Macro replacements and
   array/spliced outputs reenter `expandAt` under the same call-site region.
   Ordinary calls named async/await must not be mistaken for operators.
3. Give unshadowed `async` a **targeted single-payload callable modifier**.
   It survives expansion of a macro in that payload, then is consumed at
   the resulting callable. Clear it on ordinary structural descent; it must
   not become blanket inherited authority. Preserve existing wrapper arity/
   shape diagnostics and actual inline-export routes.
4. In the source classifier branch before `emitSurfaceForm`, inspect the
   original callable's selected layout and identify its source formal
   expressions. Attach their Formal facts before parameter lowering, not
   only after pass2. Source-origin callable facts must be attached by the
   emitter to the **actual callable root**, before its sanctioned-kernel
   rewalk. Avoid a search for the first function somewhere in emitted output.
5. `expandFunctionRegions`: use a real-source callable fact to establish
   body authority, then existing parameter/default/body scope traversal.
   Unannotated compiler-generated callable wrappers inherit semantic Source
   authority; they are transparent to this policy. Explicit kernel escapes
   must acquire a source callable fact **before prefix stripping/markKernel**,
   so user-written sync functions cannot exploit that transparency.
6. `expandClassRegions`/`expandClassMember`: carry surrounding authority into
   admitted bases/key expressions, independent method authority into bodies,
   Formal into parameter expressions and Field into initializers. Public
   method names currently must be atoms; do not add computed-class syntax or
   suppress existing unsupported-shape errors in the name of parity.

## Source emitter attachment inventory

- `classifier.js` `case Fn`: all three return paths, including its deferred
  tail-try arrow, identify one source callable.
- `case Func`: shorthand normal/deferred roots and single-clause/multi-clause
  roots. Thread source facts through `buildSingleClauseFunc` and
  `buildMultiClauseFunc`, including the latter's one-clause fast path.
- `case GenFn` and `emitGenfuncMacro`/`case GenFunc`: source generator roots.
  Preserve the existing sourceGenfunc staging distinction instead of losing
  it when introducing more general callable provenance.
- Source `kernel:function`, `kernel:function*`, `kernel:=>`, `kernel:lambda`
  stripping, and admitted raw callable forms at the expansion boundary.
- Class members use their structural region layout; their bodies need not
  pretend to be ordinary function AST nodes to receive authority.

Do **not** mark the arrows generated for scoped-let/conditional binding,
match values, contracts, type setup or yield checking as source callables.
An async synthetic wrapper does not legalize an illegal source await, and
a sync synthetic wrapper does not make a legal Source await a user error.

## Formal provenance: the important early-lowering case

Single-clause `prepareTypedParam` retains most defaults in parameter patterns,
but this is insufficient as the general strategy. `buildMultiClauseFunc`
sorts clauses and calls `prepareMultiClauseParam` or
`prepareMultiClauseIteratorParams`, which emit destructuring/default work as
clause-body initializers before `expandFunctionRegions` sees the function.
Later `stageOrdinaryFormals`/`stageCallable`/`stageGeneratorCallable` can move
more work. A post-pass2 formal-path walk therefore misses actual source
formal expressions even if it runs before that last staging pass.

Keep Formal facts on the original selected expression occurrences through
`prepareObjectSimpleField`, nested/object/array `prepareTypedParam`,
`projectObjectFields`, `prepareMultiClauseParam` and iterator parameter
preparation. These helpers mostly reuse `defaultValue` nodes; preserve that
identity or copy the fact when they rebuild it. A Formal fact is consumed
when that source occurrence is expanded, even if its emitted position is a
const initializer in an async clause body. No extra macro evaluation occurs.

Formal facts also need the correct **source binding visibility**, not just a
prohibition flag. The native formal walk collects the source parameters
before visiting their executable expressions. A generated multi-clause
`...args` signature and sequential consts cannot reconstruct that source
parameter environment reliably. Derive any needed formal binding overlay
from the existing per-clause layout/binder helpers; do not combine all
clauses' names or classify a parameter-shadowed async call as a wrapper.
The overlay concerns resolution/expansion; preserve actual runtime TDZ,
lazy default, iterator selection and evaluation order.

Copy facts through `cloneOccurrenceSyntax`, `cloneDeferredOccurrenceSyntax`
and rebuilt roots/heads at `expandAt`. Reuse the latter clone's explicit
capability-copy pattern (`copyOrdinarySelectorMark`) without conflating
execution facts with selector identity. Deferred body/check expansion must
keep the enclosing callable context. Audit `replaceArrayPath`, rewritten
formal patterns and clause iterator settlement for expression replacement;
do not try to recover lost facts from generated identifier spelling.

## Entry-point policy and delivery sequence

First freeze strict whole Source and browser behavior, fragment root
module-style admission with validated nested callables, and the actual lax
expansion contract. The native CLI's lax mode still validates await; a
public `strict:false` expansion path should not become an accidental blanket
policy bypass. If a physical-kernel/coherence exception is necessary, record
it explicitly with exact controls. Keep direct raw `compile`/`compileExpr`
writer APIs separate; they do not have Source preparation provenance.

Implement in this order:

1. Region state and existing raw callable/class/layout tests, with explicit
   escape and bound-head precedence controls.
2. Source callable/formal facts at the emitter handoffs above; clone and
   deferred/iterator/multi-clause transport controls before general rejection.
3. Effective operator diagnostics and targeted async-payload handling,
   including direct/imported/surface macro-produced callables and suspension.
4. Strict/browser/fragment/lax contract tests, native accepted parity matrix,
   package/mirror/cold delivery and canonical gates.

Discriminate async outer/sync inner, sync creator/async callback, direct and
macro-produced formal await, nested async formal value, multi-clause nested
default moved to body, iterator/default staging, computed formal key,
parameter-shadowed async, static await object key and quoted data. Assert
macro invocation count, selected clause scope and actual runtime order.
Replay S28 scoped-let/try/contract promise and generator controls unchanged.

The separately witnessed typed-generator yield(await) synchronous check-IIFE,
native ungrouped awaited class base and quoted-data emission defects are not
lexical policy negatives. Retain their exact native/public outcomes and
Project03 routing rather than repairing codegen or rejecting legal source
to make this validator's output look clean.
