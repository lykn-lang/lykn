# Implement scoped surface let on the native and JavaScript paths

## Intake and ownership

Source branch `codex/scoped-let` in `~/lab/lykn/lang/.worktrees/scoped-let`,
clean at `0ad9890341de5350f9da662a52d8a9bd0f91ac70`. Planning lives in
`~/lab/lykn/lang/.worktrees/planning`, branch `planning`. Read this file,
[slice plan](slice-plan.md), [ledger](ledger.md), [design](../artifacts/scoped-let-design.md),
and source AGENTS.md in full. Consult the repo's `skills/lykn/SKILL.md`
and guides 00, 01, 04 and 09 at the binding, scope, values and mutation
sections. Load the collaboration-framework v3.2.0, Rust guidelines and
anti-patterns, JavaScript/Deno core binding/mutation guidance and testing
discipline through the installed catalog. Read the implementation
symbols listed below at the pinned source. Report exact reading extents
and evidence scope, with your readback of binding visibility, reserved
names, kernel dispatch, shadowing and ownership before dependent edits.

You own the scoped form across `crates/lykn-lang/src/` and `packages/lang/`,
the exact corresponding tracked `crates/lykn-lang/embedded/packages/lang/`
mirrors, focused existing test suites or narrowly scoped new regression
fixtures, `docs/guides/00-lykn-surface-forms.md`,
`docs/guides/01-core-idioms.md` and `skills/lykn/SKILL.md`. Touch only
files required by those responsibilities. No public API expansion apart
from the source form, general source-binding refactor, reader changes,
book edits, example/golden batch, new dependency or new infrastructure.
Other work exists in the repository. Preserve it. If a critical fix
needs broader ownership, return evidence and scope before applying it.
The exact revision, evidence and verification belong to the local task
branch and this slice's planning records.

## Design route and trade-offs

The form is `(let (pattern initializer ...) body ...)`. Typed entries
use `:type name initializer` and untyped patterns reuse `bind`, including
aliases, rest, defaults and discards. A list can be empty. A body needs
one or more forms. Reject incomplete entries, invalid binding patterns
and same-source duplicates in one list. Each initializer runs once in
the incoming scope plus earlier pairs. Introduce the current target
after it evaluates. The final body value is the expression result and
names stay local. Reuse DD-60 reserved identifiers and legal value/macro
shadowing, and link associated style diagnostics to existing rules.
Preserve the explicit `kernel:let` escape and raw kernel declaration
consumers, including existing loop forms that use that kernel grammar.
Name the existing escape in actionable legacy-shape diagnostics.

- **Native intake:** `classifier/{dispatch,forms}.rs` separates kernel
  names and classifies grouped binds. Introduce one explicit scoped
  form and reuse binding-slot/target/duplicate checks where compatible.
  In `binding.rs`, project lexical targets with their real occurrences;
  include defaults and discard behavior. Update `resolver.rs`
  scope planning and `expander/pass2.rs` scoped walk together. Binding
  children are syntax. Expand initializer code, pattern defaults and
  body code in their proper regions. Do not expand the binding list as
  a call. Follow the existing bound-head and macro-produced form dispatch.
- **Emission:** reuse the existing bind emitter and the `do`/completion
  machinery where viable. A naive flat desugaring emits
  `const x = x + 1` for a legal initializer reading outer `x`.
  The worked shape for shadow-safe lowering is logically equivalent to
  `{ const $init = outerX + 1; { const x = $init; ... } }`.
  Stage an initializer before the new target's lexical region or use
  proven source-binding identity to emit distinct physical names.
  Extend this ordering pair by pair and use the source scope for the
  final region. Reuse generated-name allocation and name-hygiene tools
  instead of ad hoc prefixes or string replacement. Do not move
  initializer side effects or runtime type guards across a boundary.
  Preserve current compile-time diagnostics for directly incompatible
  typed literals. Use the source completion contract at statement,
  returned and consumed positions so there is no new synthetic target.
  Inspect `emitter/forms.rs` around `emit_bind_group`, `emit_do` and
  consumed bind completion, and `emitter/runtime_names.rs` for
  existing identity and emitted-name machinery.
- **Public JavaScript:** the peers are `classifier.js`, `binding.js`,
  `expander-core.js`, `kernel-forms.js` and any applicable
  `surface-ast.js` or compiler consumers. Align parsed binding/lexical
  roles, reserved validation, typed/default checks, direct/ordinary
  result lowering and existing macro behavior. Prefer the same
  ownership/order approach, with deterministic backend-specific
  machinery as needed. Update corresponding tracked embedded mirrors
  from the accepted JS sources and compare each changed pair.
- **Docs:** update surface guide, core binding idioms and repo skill so
  an immutable name is distinguished from its object's contents.
  `let` and `bind` both bind immutably; `let` supplies the local body.
  Show `cell` as the controlled mutation boundary and `kernel:let`
  as the JS declaration escape. The book sidebar is specified in the
  design for the later book increment.

These implementation shapes are recommendations, and the syntax,
scope, runtime ordering, kernel behavior and verification are binding.
Use source-based CC judgment to choose the smallest implementation
that preserves the contract. Report significant deviations and why.

## Evidence to produce

- On both backends, verify an outer `x = 41`, a local
  `(let (x (+ x 1)) x)` yielding `42`, and a subsequent outer read
  of `41`. Verify ordered sibling initialization and a closure that
  captures the intended local after exit, a nested `let` with a legal
  outer shadow, and source names mapping to the same emitted spelling.
- Exercise object aliases/defaults, array rest/discard and the use of
  their bound names in a later initializer. Runtime observable effects
  prove exactly-once initializers and required defaults. A typed literal
  and typed computed value witness existing success and error behavior.
  Check missing body/incomplete pair, bad target, prohibited identifiers,
  and duplicates including destructured leaves. Verify no lexical leak.
- Pin DD-60 with a legal local named `array` or `bind` whose
  initializer still resolves incoming syntax, and whose call in the
  body resolves the local. Include a macro-produced scoped form.
  Include a representative `if` and consumed bind, early return and
  loop transfer in the source positions already supported by the
  completion pipeline, and async final value where the existing host
  supports it. Leave raw-kernel `let` and `kernel:let` controls and
  regular scalar, grouped, typed and destructuring `bind` behavior intact.
- Use actual native CLI and public JS execution, with existing
  cross-compiler and repository-native fixtures. Test CLI checking and
  linting, the executable docs sample and applicable mirror consumers.
  Run the canonical `make check` once the exact candidate is ready.
  Return commands, actual exits/counts, any diagnostics and failures,
  and per-row disposition. The real Deno 2.9.6 is at
  `/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime` on PATH.
  Use an isolated Deno cache, or the already populated local gate
  cache for offline preflight. Use ordinary project flags and no new
  Deno grants. If sandbox gates require escalation, use scoped local
  approval and disclose attempts and outcomes.

Commit only relevant source/test/doc files with `git commit --only`,
normal hooks and existing Git identity. Use trailers
`Co-authored-by: Codex <noreply@openai.com>` and
`Co-authored-by: Billo AI <ai-engineering@billo.systems>`. Send the exact
SHA promptly for the separate Luna/high review. No merge, rebase, push,
remote CI or release action is authorized. Keep generated output ignored.

Use Lykn for any authored research helper, script, orchestration,
validator, evidence processing, JSON logic, or command-construction
logic. Shell is for direct commands and simple filesystem lifecycle.
No Python execution, fake/substitute substrate, Git identity change
or safety-bypass flag is authorized.
