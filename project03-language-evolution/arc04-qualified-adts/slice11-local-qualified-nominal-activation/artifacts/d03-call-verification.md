# Slice 11 direct qualified call validation

Date: 2026-12-17. D03 follows [the issued assignment](../cc-prompt-iteration03.md)
and [baseline route controls](d03-baseline-controls.md). Native and public
contributors were Luna 6 High, with Sol 6.1 High as independent reviewer.
Root composed the two compiler changes and ran the real gate. No Python was
authored or executed.

Compiler `d7d7c61a771f7f92307a49c15ae1e2f4eb2f8b6f` (tree
`67cd72ebc87e9b81050ad815eca6828f69b0060e`) is committed locally on
`codex/s11-local-qualified-adt`. Book `b69fa88367614121f6db2d9cefadd8fedfce6f7f`
remains on `codex/s11-local-qualified-book`. Both are dedicated task
worktrees. The complete `make check` passed on the exact committed
compiler contents. Rust ran 2,198 tests across 60 result groups;
JS/Lykn ran 1,767 tests and 98 steps; documentation ran 487 tests.
The real copied-CLI and cold embedded gate passed, with 105 strict
public cases and six steps. Canonical and embedded module copies
matched. The exact full log SHA256 is
`68bc6c726399ddd9b16a7d174f661c42dca1610bc08420da243e9aebab63259c`.
All four Chapter 38 fences passed again on the optimized D03 binary,
with zero skips. The independent bounded review accompanies this receipt.
[Independent D03 review](d03-independent-review.md).

## Scope

D03 validates a strict Source call with an authenticated same-unit owner,
an exact direct case member, and a fixed payload count. An unknown case,
a call of a zero-field value, or a wrong fixed argument count now reports
the same diagnostic category and wording in both compilers. Both prepare
and check the actual expanded occurrence before assertion stripping.
Alias ownership follows the existing lexical scope. A builtin spelling
in the value role remains separate from the annotation keyword.

The native classifier retains an internal marker on an explicitly escaped
head. Ordinary Source operator inputs remain eligible for validation,
while recognized descendants of explicit escapes and generic or lax kernel
routes keep their prior behavior. The actual native `compile`, `check`,
`build` and compiled `dist` paths use the Source-aware analysis entry.
Native analysis and emission share one direct member spelling recognizer.

Public whole-unit compilation consumes requests after real expansion and
settlement. Direct-result and Legacy argument paths use the already
expanded operands. Raw/compiler/fragment, lax, ordinary and dynamically
computed roles preserve admission. Known fielded spread remains outside
fixed-arity checking. The first candidate mishandled unmarked bare spread
in the Legacy statement path. Independent review captured the counterexample;
the correction also distinguishes genuine bare and macro-produced spreads
from an ordinary call of a lexical binding named `spread`.

## Root exact route replays

- The [valid Source witness](witnesses/d03-call-valid.lykn) passes native check.
  Its checked/stripped native JavaScript, declarations and kernel JSON
  and two public/browser JavaScript outputs all match the D01 outputs
  byte for byte. The valid call still needs nominal namespace emission
  before it can be run as a qualified constructor.
- The [macro alias miss](witnesses/d03-call-invalid.lykn) expands twice
  in different lexical scopes. The real native entry rejects only the
  `Author` occurrence and emits
  `unknown case 'Text-case' for type 'Author'`. The macro-produced native
  node has a synthetic position reported as 0:0. The public focused
  test establishes the same owner and message.
- Native short and long fixed-arity cases fail checked/stripped compilation
  at the expected positions. The macro-free single-process public and browser
  replay compiled the ordinary fixture, rejected the strict long-call
  fixture, recompiled the ordinary fixture with unchanged bytes, and
  accepted that long-call fixture in lax mode.
- Native and public distinguish a [bare Source arithmetic operand](witnesses/d03-operator-nested.lykn)
  from [an operand within an explicit kernel escape](witnesses/d03-explicit-operator-nested.lykn).
  The former diagnoses the unknown case and the latter retains its old behavior. A local
  `Label:Text[0]` or a nested `Label:Text:call` remains ordinary.
- Both [explicit macro-spread](witnesses/d03-macro-spread.lykn)
  positions, including a function result and bind initializer, emit
  baseline-identical JS. [Bare spread](witnesses/d03-bare-spread-statement.lykn)
  and [macro-bare spread](witnesses/d03-macro-bare-spread.lykn) emit
  `Pair.Both(...[1, 2]);` in native, public and browser. A
  [lexical `spread` function](witnesses/d03-bound-spread-call.lykn)
  is an ordinary single operand and triggers the expected arity error.
  The reviewer's [effectful macro](witnesses/d03-counted-spread.lykn)
  and [Lykn driver](witnesses/d03-counted-compile-route.lykn) each
  report one macro expansion in the public and browser routes.
- The [normal package route proof](d03-baseline-controls.md#real-compiled-workspace-routes)
  used actual `build` and local `dist` on fresh owned fixtures. The
  valid ordinary package built and staged, and both emitted packages
  printed `42 42 42 42` with Deno. JavaScript and declarations matched
  the corresponding baseline artifact. The invalid fixed-arity member
  fails separately in both commands with the same diagnostic and source
  position. No package was published.

Full nominal activation still needs the owner namespace and token,
constructor representation, recursive matching, named guards, source
migrations and the corresponding Book lessons. The
[construction preflight](nominal-construction-preflight.md) records the
existing host-reference machinery and a real baseline failure caused
by flattened same-spelled cases. S12 still owns public ABI composition.
