---
project: project03-language-evolution
arc: arc05-binding-semantics-and-hygienic-emission
slice: slice07-native-exact-source-binding-emission
status: closed
version: "0.3"
depends-on: [slice04-discard-aware-declarations, slice05-native-generated-name-hygiene, slice10-native-threading-keyword-occupancy]
---

# Exact native source-binding identity

The 2026-11-19 operator opening authorizes local S07 implementation and
independent acceptance in Autonomous Mode. CC is Luna 6 High and independent
CDC is Sol 6.2 High. Root owns design, planning commits and integration of
findings. CC owns product edits and local commits in the existing task checkout.
The reviewer checks immutable source first and takes the build after CC hands
it back. The source baseline is `a170be580888198ec7da1a99c4731a1d177157a1`
on `codex/qualified-adt-core` in the existing `contract-predicate-lowering`
worktree. The separate release baseline is `82f1b65b`.

## Contract

On 2026-11-19, the operator selected a diagnostic for opaque JavaScript
interop whose binding access may change under a required physical rename.
Point to the affected source and suggest an explicit Lykn form where
available. Recognized executable references use exact lookup. Preserve
opaque output where its visible physical bindings can be preserved. See
[activation design](artifacts/root/activation-design.md).

Distinct Lykn spellings denote distinct lexical bindings. The compiler
resolves each value occurrence in the runtime region that owns it, then picks
JavaScript names that preserve the resolved references. A free occurrence
keeps its existing foreign target. Retain existing same-scope collision and
duplicate diagnostics, function hoisting, lexical TDZ, parameter-default
visibility, iteration lifetimes, source-facing diagnostics, property and
module API names, and separate label lookup. Existing discard behavior and
form-versus-call resolution are inputs to this work.

S07 covers the native complete-unit source path, including checked and
stripped modes, CLI, build, DTS correspondence and serialized kernel consumed
by the public compiler. The existing raw writer API renders supplied kernel
names literally. The one-form emitter only owns its supplied form. The public
Source backend is S08. Typed nominal owner/case identity remains Arc04 work.

## Baseline and implementation sequence

An optimized build from clean a170 succeeded. With the real CLI and offline
Deno, four fresh Source inputs compiled and executed. The earlier
`some-name`/parameter `someName` fixture printed `2` instead of `1`.
A string-keyed global `someName=41` beside `(bind some-name 1)` printed
`1 1` instead of `41 1`. An outer `alpha=1` with the distinct parameter
spelling `\u0061lpha` printed `2` instead of `1`. A function calling a
later-defined helper printed `41`, as required. All four runtime exits were
zero. See [baseline inputs and commands](artifacts/root/baseline.md).

Use a private per-unit plan over completed native kernel occurrences. The
[earlier writer/scope analysis](../../arc04-qualified-adts/slice03-local-qualified-nominal-core/artifacts/b2-native-runtime-name-plan.md)
is design input. Scope and role selection must follow the live writer.
The old analysis/binding and resolver walkers identify admitted binding sites
and chosen dispatch. Their sequential Source environment cannot substitute for
runtime hoist and TDZ regions. Reuse applicable lexical and property helpers
only where their actual slot rules agree with the writer.

The initial assignment develops the binding-plan core with executable kernel
proof while leaving production activation for the next assignment. Then wire
the complete writer role coverage, source and final-kernel protected-root
checks, transport and product entrypoints. Root and CDC will reconcile the
writer-role inventory before activation. All ledger criteria stay open until
final delivery. Initial and subsequent assignments record their checkpoints
here. Formal corrections to a failed assignment use the existing five-pass
limit and preserve issued prompts.

Store durable evidence under `artifacts/` when needed to preserve a failed
observation, the tested source, or a verification result. Use existing tests
and Make targets. The final slice gates include actual native CLI and
kernel-JSON consumers, `make check` with docs once, the existing materialized
consumer and comparisons, final citation and bundle-size checks, and
independent review and retrospective.

## Assignment history

- 2026-11-20. Correction06 `698a6ece` independently passes
  the three archived spread/rest pairs and the canonical full gate,
  materialized strict child, citations and size. Sol reviewed the
  closing metadata at `94750bfa`. All seven NI rows and BS-07 are done. See
  [verification](cdc-verification.md) and [retrospective](cdc-retrospective.md).

- 2026-11-20. The operator authorized one extra correction to the
  held catch `spread` role. Issue [correction06](cc-prompt-iteration06.md)
  from `c6baa989`. The explicit binding, executable default and
  shorthand cases use paired `rest` controls. Sol checks these on
  the immutable candidate before the full gate. All rows remain open.

- 2026-11-20. The fifth formal pass pinned `c6baa989`.
  The CC's canonical full, citations, size and materialized
  checks passed. Sol reproduced one remaining exact binding
  failure in canonical array catch `spread`. The emitted
  module executes with `8 8`; the paired `rest` and nested
  control produce `100 8`. All NI criteria remain open.
  [CC gates](artifacts/cc/correction05.md) and
  [independent HOLD](artifacts/cdc/correction05.md) preserve
  the pinned evidence. The recorded five-pass limit is
  reached, and root requested one further correction in
  the same role family.

- 2026-11-20. Correction04 `7ea1951d` passed all 17 CLI
  hygiene cases. Warm-cache `make check` then exposed a real
  `template` omission in the recursive package build.
  Independent replay confirmed contextual quoted brackets and
  canonical legacy object catches still fail outside the prior
  focused inputs. Issue the fifth formal pass
  `cc-prompt-iteration05.md`. See [CC evidence](artifacts/cc/correction04.md)
  and [independent reproduction](artifacts/cdc/correction04.md).
  All NI rows remain open.

- 2026-11-20. Correction03 `6842de1f` covered the earlier
  runtime reproducers and passed the scoped checks. A cold Deno
  child stopped the full gate until a warm-cache targeted replay.
  Independent execution still found exact interop, loop, module
  and protected-loop defects. The fourth formal pass is
  `cc-prompt-iteration04.md`. All NI rows remain open. See
  [CC evidence](artifacts/cc/correction03.md) and
  [independent reproduction](artifacts/cdc/correction03.md).

- 2026-11-19. Activation candidate `62229a8c` passed 57 focused
  tests. The canonical gate stopped at seven Clippy findings, and
  independent review reproduced remaining writer-role and scope
  failures. The source tree is clean at the held candidate. The third
  formal pass is `cc-prompt-iteration03.md`. It consolidates the
  independently reviewed corrections and the aggregate gate. All NI
  rows remain open. See the [CC activation report](artifacts/cc/activation.md)
  and [independent activation report](artifacts/cdc/activation.md).

- 2026-11-19. CC correction `44b158c9` passed the focused and exclusion
  checks, independently reproduced by Sol. The review found one remaining
  cardinality error introduced by the root prompt. A one-operand if reads
  its condition. This is admitted by the actual native compiler for both
  plain and escaped syntax. The preserved `cc-prompt-iteration02.md`
  corrects that finding and issues the planned activation work. Two
  formal passes counted. All NI rows remain open.

- 2026-11-19. CC test-only candidate `91e6df7b` reached five passing focused
  tests and production exclusion. Independent source review found missed
  implicit-if declaration and computed-callee roles plus incomplete operand
  cardinality. Issue `cc-prompt-iteration01.md` for the scoped repair.
  One formal refinement. Production activation and all final rows await
  completion. Earlier initial assignment and both observations are preserved.

- 2026-11-19. Initial `cc-prompt.md` prepares the private plan core from
  accepted a170. All S07 criteria remain open. Opening commit and dispatch
  record the handoff.
