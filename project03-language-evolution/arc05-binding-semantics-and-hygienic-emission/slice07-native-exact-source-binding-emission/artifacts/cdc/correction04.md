# S07 correction04 independent review

**HOLD.** Sol 6.2 High in the independent CDC role. Candidate
`7ea1951d4c14fc4d22e4bc09db9823ff25f41b2c`, tree
`6cbc91bf03d53d69de731e697940be1deb3b8136`, direct parent `6842de1f`.
The named source worktree was clean before and after. Inspected the pinned
correction03 and correction04 source and issued records while CC owned the
full gate. The earlier holds remain separate. Root reports that the warm
full gate exited 2 in `publishing_build_each_kind` with five passes and one
failed package build before corpus, docs and M6. CC owns that transcript.

## Direct independent execution

After explicit exclusive transfer, I copied the correction04 release binary
from the checkout's `target/release/lykn` to this directory as `lykn-7ea`.
SHA-256 is `19ab7d8267e265cbafed5bb01543ba05ffa64302aa8ac48159b8610cdd09fb1a`.
No new build or aggregate gate ran. The fixtures, exact output artifacts
and separate stdout and stderr streams are in this directory.

Working directory `/private/tmp/lykn-s07-cdc-7ea.Dihr0P`. For each fixture
the direct compile command was
`./lykn-7ea compile NAME.lykn -o NAME.mjs > NAME.compile.stdout 2> NAME.compile.stderr`.
The three successful outputs were executed with
`deno run --no-config --no-remote --cached-only --no-npm --deny-net --no-prompt NAME.mjs > NAME.run.stdout 2> NAME.run.stderr`.
None of the commands used a pipeline in place of recording the exit status.

| Input | Compile | Runtime or first compiler diagnostic | Required outcome |
| --- | --- | --- | --- |
| `quoted-open.lykn` | 0 | Deno 0, `41 0\n`, empty stderr | `7 0\n` from the free `flagBANG` index and separate local `flag-BANG` |
| `quoted-close.lykn` | 0 | Deno 0, `7 0\n`, empty stderr | Same. Negative control for the counted raw opening bracket |
| `catch-keyword.lykn` | 1 | `0:0: error: native binding plan: unsupported object binding pattern at [0, 2, 1, 1]` | Admit and print `8\n` |
| `catch-string.lykn` | 1 | Same exact binding-pattern diagnostic | Admit and print `8\n` |
| `catch-default.lykn` | 1 | Same exact binding-pattern diagnostic | Admit and print `8\n` from the default |
| `catch-object-discard.lykn` | 1 | Same exact binding-pattern diagnostic | Admit and print `9\n` with private discard storage |
| `catch-array-default.lykn` | 0 | Deno 0, `8\n`, empty stderr | Same. Array default control executes |
| `template.lykn` | 1 | `0:0: error: native binding plan: unsupported structural role \`template\` at [1, 1]` | Admit and print `hello Lykn\n` |

The failed compiles produced no `.mjs` artifact. The quoted-open module
contains `const flagBANG = 0` and reads `box["["][flagBANG]`. The
quoted-close module emits `const flagBANG__lyknName0 = 0` and preserves
the free index in `box["]"][flagBANG]`. The array-default control emits
`catch ([item = 8])`.

## Source proof and next discriminators

- **NI-04.** `runtime_names.rs:2910–2916` counts every opening bracket in the
  prefix before indexing the emitted quote-aware range list. The quoted
  `[` is data and is absent from that list, so the observed free physical
  read is lost. Carry the ordinal from the actual balanced scan through
  recognition, physical lookup and edits. Replay the paired controls above
  and the original bound bang, escaped, opaque, nested, and keyword witnesses.
  The balanced range stack itself fixes the original nested-offset
  corruption. The new issue is correspondence between scanned regions and
  the contextual free spelling. The actual native dot slot maps atom method
  text with `to_js_identifier`, while ordinary colon-member atoms use
  `emit_atom` and its segment rules. Keep that context in each position.
- **NI-02/05.** `runtime_names.rs:503–510,1699–1784,1880–1915` uses the
  ordinary pattern collector and default visitor for a catch binder. The
  writer uses legacy expression grammar at `codegen/emit.rs:1013–1020`.
  Its object-pair key slots are static for atom, keyword, string and number,
  or executable for a computed expression. The value owns the nested
  declaration and defaults. The canonical producer preserves that pair at
  `emitter/forms.rs:1095–1125` and constructs a real `(_ privateStorage)`
  pair for object discard at `:1098–1103`. Ordinary object pattern tuples
  are different. Keep expression-pair and array binder controls, a renamed
  shorthand with a nested default, and catch/var coupling. The checked raw
  writer now calls `emit_expr` again and a new executed product test
  exercises literal underscore and a keyword property pair while bypassing
  canonical planning. The observed defect is at the canonical entry.
- **NI-05.** The template witness reproduces the package failure's source
  role. The planner has no `template` arm before the unsupported-structural
  fallback at `runtime_names.rs:1130–1135`. The writer dispatches
  `template` at `codegen/emit.rs:314` and consumes interpolated values at
  `:1323–1342`, with separate ICU parsing. Cover ordinary concat values,
  real ICU operand slots, the tagged wrapper's actual operands and regex data
  roles where completing the writer dispatch inventory. The retained
  observed aggregate failure belongs to CC's prior run.
- **NI-05 source-only.** The tagged foreign `array` test marks the private
  callee, serializes the rewritten plain kernel and executes the public
  consumer with a genuine array-form control (`runtime_names.rs:3013–3047`).
  The broader condition at `:2009–2025` tests the Rust Surface classifier as
  if it were the public writer dispatch set. The public writer uses
  `macros[headName]` (`packages/lang/compiler.js:1890–1907`) and has no
  `->` entry. Its identifier mapping preserves `->` as physical
  `threadFirst` (`packages/lang/identifier.js:3–17`). Rust does the same
  through the whole-name macro override. `->!` misses that override and
  yields a different physical key, so the planner rejects an ordinary
  tagged foreign `->` head even though no transport alias is needed.
  A private tagged foreign `->` test with a harmless `threadFirst`
  initializer would distinguish the writer rule from the broader
  Surface rule. This path was inspected only.
- **NI-05 proof.** The JS-backed test route still uses per-expression
  strict/kernel-only preflight, then the public JS compiler owns public
  policy. Its product test now uses an object-backed local and normal replay.
  The native negative uses a different truly free file and its replay
  accepts any substring `9`. For a differential on the same binding shape,
  compile and check the identical object-backed `Reflect!` file through
  native exact mode and assert the public runtime's exact observation.

The inert-loop guard, loop default visitation, escaped protected binder
selection, named default class and async inline export fixes are present in
the pinned correction04 diff and have corresponding focused product
witnesses. This held-pin trial did not independently rerun that focused
population or aggregate suite. All NI criteria remain open.

All command sessions ended. No source, planning, or Git/index changes were
made. Exclusive source/build returned to root.


Root preserved the eight exact Source inputs in
[correction04-fixtures](correction04-fixtures/). The isolated review
directory retains emitted code and execution streams.
