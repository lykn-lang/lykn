# Independent await context preflight

Sol 6.1 High CDC performed a read-only preflight on immutable
release source 44630d6c93f9e0a162894435f075a72b386a495e while
Arc01 CC owned the task worktree. Existing copied compiler and
cached public inputs. The original probe sources and emitted
files are retained in await-baseline-probes.tar.gz. These are
preparation observations, not Arc02 acceptance.

| Witness | Native/Public current compile | Actual Deno execution |
| --- | --- | --- |
| Module-level await | succeeds | 41 |
| Explicit async typed function | succeeds | 41 |
| Ordinary sync function containing await | succeeds | SyntaxError |
| Sync function nested inside async function | succeeds | SyntaxError |
| Macro-produced await inside sync function | succeeds | SyntaxError |
| Sync function containing for-await-of | succeeds | SyntaxError |
| Static object property (object (await 5)) inside sync function | succeeds | {"await":5} |
| Existing direct async formal-default await | succeeds | SyntaxError |
| Existing nested-async default | succeeds | ["Ada",7] |

One scratch harness initially failed an existing method-on-expression
rule; binding its decoder corrected the harness. No product edits.

## Native design input

Native prepare_source in crates/lykn-cli/src/compile.rs resolves
expanded forms, invokes the validation group before classification
and is shared by check, checked compile and stripped compile.
Use resolved as_form_head, existing lexical_regions function_regions
and class_regions, and executable pattern-default projections.
A dedicated role-aware validation pass belongs before emission;
do not reuse the emitter's current-await scans as validators.

Module/async callable bodies admit executable await and for-await-of;
synchronous bodies (including nested callbacks/generators) reject.
Formal initializers reject current-region await, even in async
functions, while a nested async callable in a default establishes
its own execution context. Class methods, constructor/accessors,
field initializers, bases and computed keys need their actual lexical
region dispositions. Contracts use the actual callable context and
existing keyword/group rules. An async wrapper grants authority only
to its admitted callable, not arbitrary descendants. Ordinary calls,
static property names, binders, annotations, patterns and quoted
data remain distinct from executable suspension.

## Public design input

Shared public Source expander/finalizer must validate expanded
Source before stageOrdinaryFormals and Source binding transport,
because moving a formal default into a generated body could erase
the original prohibited context. At the pinned source, inspect
expander-core.js lines 3249 (whole) and 2322 (fragment). Use existing
role layouts and actual expansion result; do not expand macros
twice or infer async authority from generated wrappers. Include
browser Source, fragment and raw/lax kernel boundary dispositions.

## Historical admission test

crates/lykn-cli/tests/contract_predicate_lowering.rs
async_formal_await_and_directive_controls_keep_original_admission
deliberately asserts that a current-region await in an async
signature compiles and fails on Deno parsing. Retain original
baseline evidence, then update only this negative to require the
compile/check diagnostic and no emitted output. Preserve nested
async default, static object key and directive controls. Reproduce
S28 scoped-let/try, contract-order and returned-Promise/callback
behavior; context diagnosis must not alter existing valid codegen,
synthetic completion wrappers or evaluation order.

Baseline archive SHA-256: `f0af0d53bb91541f5f6cb8391aae46c67a60aa090428507c014234159f53f14a`.
