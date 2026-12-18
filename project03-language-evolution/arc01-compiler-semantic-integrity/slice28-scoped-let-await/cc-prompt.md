# Scoped let await completion assignment

Luna 6 High CC; Sol 6.1 High independently reviews after source
and command leases return. Source home
`.worktrees/contract-predicate-lowering`, branch
`codex/scoped-let-await`, exact `be18fd3427eb476ef2dc6e8fcb2fd93e3353c8cc`,
tree `c3d547aafc7a23353cb1738ec787a71382dd5823`.
Root owns Git mutations and planning. Read AGENTS.md, Lykn skill
and scoped-let/async guide, Rust and JS/Deno domain guidelines,
testing and actual existing code. No Python execution is
permitted. All research, automation, orchestration, validation
and evidence-processing helpers use Lykn. Shell is for direct
commands and filesystem lifecycle. Preserve exact failed attempts
and frozen oracles under ignored target/.

## Baseline and contract

Read target/s28-scoped-let-baseline/, eight exact Source/route
families generated on the actual accepted release. All are valid
under the existing scoped-let contract. The original statement
and nested conditional print 8 and [6,[4,7]] natively; public and
browser emit a synchronous IIFE containing await. Early return
prints9 natively and fails public. The value operand should
print9, Promise-tail should print[true,9], destructuring default
should print9, typed return tail should print8; the released
native generates invalid sync IIFEs and the public either does
too or rejects typed tail as a statement-only let. Deferred
callback ["function",7,["before-await"]] is green in both.
Keep all prior prepared Source/receipts unchanged.

Binding decisions: maintain sequential, exactly-once initializers
and defaults, hygienic staged names and body visibility,
direct source return/break/continue where currently supported,
checked result/post behavior, and raw/escaped kernel declarations.
True async value regions preserve explicit suspension and exact
Promise-valued tails using the existing boxed async mechanism.
Nested async functions/callbacks alone must not make their
creator suspend. No grammar/API/dependency/Book change.

## Recommended implementation

Public packages/lang/expander-core.js expandScopedLet distinguishes
Statement/DirectStatement and Assign/ReturnOperand, but the
Protected and Legacy roles have the old manually generated sync
arrow. Protected checked functions deliberately carry the same
role through statements and result slots. Do not blindly treat
every Protected occurrence as statement or direct return.

Prefer an ordinary compiler-owned position-sensitive do region
for the fallback: declare a private completion temporary, stage
the lexical blocks as today, lower the body tail to Assign of
that exact identity using expandResultClause, then use that
temporary as the do tail. This uses compiler.js's existing
statement/plain-block and expression/boxed async IIFE handling,
rather than introducing public syntax or string rewrite. Preserve
known direct statement and direct result branches. A direct
statement with no consumed value should keep the original
function/loop target and avoid an async wrapper/microtask hop.
Check real compiler expression positions, generated identity
transport and direct completion (including early return and
postconditions). If a tighter role-aware existing path can
achieve the same semantics, use it and explain the choice.

Public surface-helpers.js isStatementOnlyForm currently includes
bare let in its name-based statement set. Recognize the actual
unmarked surface scoped-let shape and semantic form head as
value-capable; preserve marked/raw kernel declarations and
existing escape/loop compatibility. This is necessary for
valid checked returned scoped-let values. Do not change the
general contract of unrelated statements or raw kernel dialect.

Native crates/lykn-lang/src/emitter/forms.rs emit_let stages the
lexical region then wraps a sync arrow even when it has current
await. Reuse the direct consumed body/result machinery and
existing any_current_await, box_current_scope_returns,
wrap_iife_async and unbox_awaited_value to implement one
suspension-aware value carrier around the staged region.
Avoid nesting an unnecessary additional async body IIFE and
thus extra suspension. Keep statement and direct result path
unchanged where already correct. Reuse existing generated-name
and pattern validation paths. Mirror public production changes
byte-identically into crates/lykn-lang/embedded/packages/lang/.

## Proof and boundaries

Add the eight frozen Source families to the existing
async-expression-values integration tests (native, public,
browser), with proper fixed denominators and existing E1..E5
and A6..A11 retained. Add a concise sync typed-tail scoped-let
control, direct statement source return and a discriminating
effect/timing/Promise identity control (including nested
callback construction and a selected rejection). Extend
scoped-let existing tests if needed for exact kernel declaration,
empty scope, macro/shadow/error behavior. Avoid changes to
unrelated generator cold fixture membership. Test new sources
through actual native checked/stripped, public/browser, native
KJSON writer and fresh embedded routes. Root/independent
reviewer will repeat the prior S27/S14 controls. Any wider
async, type system, control-flow or public printer finding
is separately recorded if outside this bounded let repair.
Do not patch emitted JS or weaken an oracle.

Use focused gates first, then canonical make check with a unique
precreated absolute M6 receipt directory, and DD-37. Preserve
exact path scope, attempted results, actual counts and lease
return. Return source lease when frozen and command/build lease
after tests. No Git remotes or tracked planning edits.
