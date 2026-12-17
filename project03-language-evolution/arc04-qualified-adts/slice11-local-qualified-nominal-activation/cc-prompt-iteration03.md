# Slice 11 delivery 03 — validate direct qualified calls

Work on the named Slice 11 compiler task branch from Delivery 01
`c8a04caa935fd204d65bfac46937c9c304b0217c`. The native and public
assignments use Luna 6 High and the independent review uses Sol 6.1
High. The approved S01 contract requires
static call validation in checked and stripped Source. This task
starts with fixed-argument direct applications. The constructor
namespace, qualified value references, recursive matches, guard
membership, and final Book lesson remain separate acceptance evidence.
Treat this code as private to the task branch until those pieces
compose. Do not integrate or publish.

All research helpers, validators, and replay program logic must be
authored in Lykn. No Python execution or authoring is authorized.
Use native shell for direct invocations and simple lifecycle, and
keep generated outputs ignored. Use real project tools and tests.

## Intake and file ownership

Read the live Slice 11 plan, ledger,
[D01 receipt](artifacts/d01-d02-verification.md),
[occurrence recipe](artifacts/occurrence-preparation-design.md),
and the accepted S01 Source and runtime sections. Read the repository
Lykn skill plus the relevant Source, binding, and testing guides.
Native also reads the Rust guidance. Public reads the JavaScript/Deno
guidance. Return an explicit readback of the capture points and the
required value/diagnostic observations before editing.

Native owns the compiler's native semantic analysis and focused Rust
tests. Public owns the existing public Source expander/type-context
and relevant public tests. Maintain exact canonical/embedded pairs.
Root owns shared test inventory, branch commits, real route replay,
and cross-route integration. You are working alongside other
contributors. Preserve their edits, Git state, and build outputs.
Keep scratch test runs isolated. Discuss any required scope or file
expansion with the coordinator before editing.

## Source behavior

For direct applications with one Source member join, let the existing
lexical owner rules distinguish an authentic local ADT from an
ordinary receiver. Use actual expanded occurrences and exact Source
spelling. Immutable direct aliases keep the owner, even for a
builtin spelling in a value role. Shadows, ordinary receivers,
computed members, deeper joins, detached functions, and imported
values without local ownership retain their existing behavior.

For a known owner, an unknown spelling takes the unknown-case error
path. Calling a zero-field case is invalid. Fixed direct payload
lists must have exactly the declared field count. Use identical
native and public message bodies:

- `unknown case 'Missing' for type 'Label'`
- `zero-field case 'Label:Absent' is a value and cannot be called`
- `case 'Label:Text' expects 1 argument(s), got 2`

Report the actual occurrence when a compiler route provides a source
span. Use the raw type declaration name in messages, so success or
failure through an alias identifies the actual owner. Keep known
fielded spread calls in their current lane for now. Unknown or
zero-field cases remain invalid regardless of operands. Freeze
qualified spread policy and full enforcement before feature release.
Do not add a runtime arity guard or prematurely change emission.

## First proof and implementation

- Trace the real role before adding validation. Native has both
  classified `FunctionCall` and the nested resolver-selected call
  path in `analysis/lexical_owners.rs`. Root `KernelPassthrough` can
  reenter its traversal. Establish how explicit escape and an entire
  raw/lax unit are excluded without suppressing supported Source
  positions or changing unrelated native API callers. The case lookup
  must have the authenticated form set from that same unit and never
  accept arbitrary forms supplied by another consumer. Extend the
  existing owner walk and consume observations before stripping.
- Public `expandExprInner` returns earlier for explicit Kernel
  escape and the actual Source macro/dispatch paths. Use the real
  final call fallback before direct-result lifting. Retain one macro
  expansion, the existing exact owner frame, and settlement in the
  existing `prepareExpansionUnit` pipeline. Ensure the value role
  does not inherit builtin keyword precedence from annotation
  requests. Fragment, raw IR, and whole-unit lax controls keep
  their observed behavior.
- Review the capture boundary first. If the prepared role at a site
  cannot distinguish expanded Source from escaped or legacy kernel
  data, return the exact witness and an evidence-backed minimal
  repair. Avoid blanket policy changes to either classifier. If the
  boundary holds, implement within the established route.

Exercise real native check and both emit modes plus public Source and
browser. Include root and nested call, forward owner, valid and
absent exact hyphenated case spelling, lowercase and builtin-named
aliases, same short case across resolved lexical contexts, checked,
stripped and in-process failure/recovery. A macro expanded into two
different alias scopes should distinguish the owner on each reached
occurrence. Include ordinary shadow, detached callable with extra
arguments, computed/deeper member, and Kernel escape plus raw/lax
controls. Compare valid output to the baseline. A valid qualified
call still needs the later runtime namespace, so report current
execution limitations separately from compile results. Record any
remaining gaps with exact paths, routes, inputs and command results.

Native check accepted both [the valid baseline](artifacts/witnesses/d03-call-valid.lykn)
and [the macro alias miss](artifacts/witnesses/d03-call-invalid.lykn)
before activation. The second actual macro expansion requests
`Text-case` on `Author`, where it must be rejected. Its first
expansion uses `Label` and must remain accepted. Frozen valid
JavaScript SHA256 values:

| Route | SHA256 |
| --- | --- |
| Native checked | `1da79477500cdd0ad9ede98db602a983231b2c45a034429fa20f7a48a6eada97` |
| Native stripped | `f6d6fcf366c74cb126ebc8a1c96ad24d938a39dea354eeb5cd875161a211df0b` |
| Public Source and browser compiler | `65a6d513a4d123d33785bacbd59aaaad610744fd9c8847965ae8d45a90b099ce` |

## Native provenance/readback preflight

Static inspection completed before D01 acceptance on the assigned source home
`codex/s11-local-qualified-adt` at `124945c1fa4e97d4cd25981ed5a0ddd17e6d7afb`.
The worktree had unrelated/shared dirty paths at intake; none were edited. This
is preliminary evidence only; the owner walk must be rechecked at the exact
accepted D01 commit before implementation.

Read: the live S11 ledger and Slice 11 Delivery 01 prompt; the occurrence
preparation recipe; source `skills/lykn/SKILL.md`, Guides 05, 06, and 16; Rust
guidance plus its anti-patterns chapter; Testing Discipline; and the required
collaboration/implementation-prompt intake. The binding readback is the
Source/runtime contract above: exact local owner and case spelling govern
static diagnostics; immutable direct aliases retain owner identity, ordinary
shadows/detached callables/computed or deeper members stay on their existing
lanes; known owner plus absent case is an error; known fielded direct calls
are arity checked; zero-field cases are values; validation must precede
assertion stripping and must not add an emission/runtime guard.

Observed native points:

- `crates/lykn-lang/src/analysis/local_types.rs::LocalTypes::case_for_owner`
  is the owner-relative D01 lookup and `case_owner_name` recovers the
  declaration spelling. D01's lookup is unit-scoped and accepts the analyzed
  unit forms, so do not build another owner/case table.
- `crates/lykn-lang/src/analysis/lexical_owners.rs::LexicalOwners::observe_form`
  advances real top-level declaration and alias scope in source order, and
  `observe_expr` / `observe_raw_expression` follow the existing lexical
  regions and resolver `ScopePlan`. Classified `FunctionCall` children flow
  through `observe_surface_children`; raw calls are reached only where the
  resolver selects `ScopePlan::Call`. The locator is occurrence based
  (`source_ordinal` plus positional `FunctionPathStep`s), which can distinguish
  same-template macro output in separate expanded functions even when their
  synthetic spans are equal or zero.
- Raw-role caution is material: root `KernelPassthrough` deliberately re-enters
  the raw expression walker, and `observe_expr` uses `classify_nested_statement`
  (the lax classifier) for nested expressions. That traversal is necessary to
  find Source regions embedded in supported kernel forms, but it also means a
  new unconditional check in `observe_expr`/`ScopePlan::Call` would accept
  legacy raw/lax occurrences as Source. Explicit Kernel and whole-unit lax
  need an explicit provenance/role gate at the validation observation; the
  surface call shape alone is not evidence of strict Source.
- This mode evidence exists at the CLI boundary: `compile::prepare_source`
  receives `ClassifierOptions`; `check_strict` invokes it with
  `classifier_options_for(path)`. Normal `compile_source` and stripped
  compilation use the same prepare/analyze pipeline before `emitter::emit`,
  so stripping does not bypass analysis. `main::cmd_compile` selects
  `compile_source_lax` for `--no-strict` and `compile_source` otherwise;
  `--strip-assertions` is passed through either route. The safe integration
  point is before `AnalyzedUnit` is consumed by emission, with strict/lax
  provenance passed deliberately rather than inferred from a generic
  `FunctionCall`.
- Positional reporting is available for parsed direct calls: `SurfaceForm::FunctionCall`
  retains its `span`, `SExpr::span()` is the raw occurrence span, and
  `Diagnostic` carries that span. Macro-expanded syntax in the existing
  expansion model can carry synthetic/zero spans, so macro calls must be
  identity-keyed by the actual expanded occurrence locator; diagnostics may
  use only the span that occurrence actually provides (the invocation span is
  not automatically recovered by this walker).
- The frozen `d03-call-valid.lykn` exercises top-level direct calls, forward
  owner declaration, lowercase and builtin-named owner aliases, a macro call
  under local owner/shadow scopes, a detached function call, and computed
  access. The invalid witness gives two macro-expanded uses of the same
  qualifier/case spelling under distinct owner scopes, one accepted and one
  absent. They are suitable real-expansion scope checks; no test was run in
  this read-only preflight.

Decision to resolve at D03 issuance: route authentic Source intent from the
strict compiler preparation boundary into a private/native validation path,
and keep the raw walker able to observe Source children without granting
validation to its enclosing Kernel/raw role. Preserve public `analysis::analyze`
callers unless the issued contract explicitly authorizes an API change. If the
accepted D01 baseline still cannot carry this distinction at an occurrence,
return that exact witness and boundary evidence before modifying classifier
policy.
