# LS-05 CC execution

**Current CC candidate is correction 02**. Native source `06220220` and
raw/embedded/staged expander `d67e1fbd` are the proposed freeze. The correction
02 table contains the full hashes. Earlier checkpoints below are superseded
history. Independent review and lead full gates determine acceptance.

## Intake and source readback

Source callbacks 0c440763, release CI 51542455111. Read the LS-05 prompt,
slice plan, ledger, source AGENTS and ls04-amended receipt, and the Rust,
JS/Deno, testing, collaboration and verification guidance and repository Lykn
reference. The source is the callbacks worktree, not the planning tree.

Native parametric_construction.rs:1545–1767 already visits local lexical
bindings and direct calls, but does not carry the ordinary return annotation.
At :1770–1905 the explicit-return pass saves/restores flow; :1907 checks
expected returns. At :2199–2226 let restores flow and discards its result.
At :3892–4020 direct proved Function facts already supply result and check
arguments; :4169 onward literal condition selection must remain unchanged.
Carry only proved slot results into ordinary return comparison. Preserve
unknown and Any, lexical masks and effects; inspect skipped host operands
structurally without executing effects twice.

JS expander-core.js:4105–4390 already provides exact local calls and bounded
scalar inference, while :5290–5428 checks value trees and lexical bindings.
At :5162 parseAppliedFunction handles applied signatures; :5440 onward
primitiveConsumers and output traversal retain ordinary function behavior.
Reuse existing facts, not a second signature registry. Keep literal branch
selection and inspect skipped uses separately. Nested functions own their
returns; abrupt prefixes cannot contribute normal tail evidence.

The lead's five-cases.lykn, five/inputs, edges/inputs, score-five-01.lykn
and baseline observations were inspected. Baseline five has 208 route rows
(64 pass, 32 intended reject, 16 separate, 96 fail); edges has 80
(44 pass, 4 intended reject, 8 separate, 24 fail). Each family includes
generic-neighbor variants and native checked/stripped, Public/browser.
The six original outstanding rows comprise four return contradictions and
two native skipped-host-argument rows. NE-C05's explicit-return output is
a legacy emitter failure, and ordinary non-slot literal/opaque returns and
unknown nested arithmetic retain their existing behavior. Lead owns the
fresh native CLI and full gates. No factory or teaching work is authorized.

## Red and implementation history

The two native reds and the JS return red are retained in
`target/p21-cc/s02b-ls05-red-{rust,js}.log`. The first focused Cargo attempt
failed on the stale embedded compiler mirror; `make refresh-embedded-compiler`
and a full `diff -qr` repaired the staging prerequisite. The next two native
tests passed. The first pinned size was 842419 / 388737 / 115053 bytes, exit 0
against 122880 (`s02b-ls05-size-first.log`). This was an intermediate source.

The native visitor carries only stable scalar ordinary-return context into
proved stored calls, with separate callable scopes and reachability. Native
let inference propagates only stable scalar tails under checked scalar context.
JS reuses exact callable alias facts, with explicit Any/function erasure and
literal branch selection preserved. The first broad native host-operand
candidate replayed selected paths and filtered duplicate diagnostics. CDC
review superseded it. Its results are retained in the earlier
`s02b-ls05-module-rust.log` receipt (81/81); the intermediate JS raw previews
and failed alias/reachability cases are recorded in `cdc-ls05.md`.

## Correction 01 and superseded proposed freeze

Read `cc-prompt-iteration04.md` and removed whole-expression replay/filtering.
The existing native literal-if selection now checks only the skipped arm under
saved flow during module host-operand checking. Selected and skipped diagnostics
retain source order; selected effects remain the outgoing state. A lexical
scalar-let regression and JS let-prefix reachability regression were repaired
from lead/CDC witnesses. Nested named and anonymous callables retain their own
return context. Permanent tests cover aliases, explicit erasure, normal and
abrupt paths, skipped uses, nested callable ownership and diagnostic multiplicity.

Final native module: 82 passed, 0 failed, 0 ignored
(`s02b-ls05-final-module-rust.log`). Four focused JS files: 63 passed,
0 failed (`s02b-ls05-final-js.log`). Strict focused Clippy passed
(`s02b-ls05-clippy.log`), and the embedded tree comparison passed after refresh.
Pinned final size: 843910 / 389491 / 115246 bytes, exit 0 against 122880
(`s02b-ls05-size-final.log`). The earlier size is not the final measurement.

| Superseded correction 01 path | SHA-256 |
| --- | --- |
| `crates/lykn-lang/src/analysis/parametric_construction.rs` | `80d8a203359b7721e2036bba2553288392307716f1c94883cb48c15be35af44a` |
| `packages/lang/expander-core.js` | `98da48dfa3cbb186eb3a108447390ef681d313ae857140564e79ce0a3f206300` |
| `crates/lykn-lang/embedded/packages/lang/expander-core.js` | `98da48dfa3cbb186eb3a108447390ef681d313ae857140564e79ce0a3f206300` |
| `test/forms/parametric-callables.test.js` | `bda09bb224881beda00fbdb047059e231349a3a8d9098e580bb6b715b37c3860` |

## Correction 02 and final CC freeze

Read `cc-prompt-iteration05.md`. The d87f diagnostic checkpoint still treated
an actual Any result as a contradiction. Lead's `any/inputs` and
`dynamic/inputs` receipts demonstrated the regression. Both implementations
now skip the new ordinary-return comparison for an actual Any result, while
specific mismatches remain checked. No earlier JS signature or argument
admission rules were changed.

The first JS positive used a concrete input for an Any parameter and hit the
preexisting JS exact-input limit (`s02b-ls05-any-js.log`). The corrected
positive uses the lead's typed-Any formal witness and passes
(`s02b-ls05-any-js-retry.log`). Native focused module 82/82, 0 ignored
(`s02b-ls05-any-module.log`); strict Clippy passed
(`s02b-ls05-any-clippy.log`). Mirror refresh and full tree comparison passed,
and raw, embedded and staged JS match. Pinned DD-37 returned 843930 / 389502 /
115242 bytes, exit 0 under 122880 (`s02b-ls05-size-any.log`).

| Current correction 02 path | SHA-256 |
| --- | --- |
| `crates/lykn-lang/src/analysis/parametric_construction.rs` | `06220220a3483eeb6fae3ec3e0e4c5aecf5fecfa9302613be2e8f1c0bb0ac7bf` |
| `packages/lang/expander-core.js` and its embedded mirror and staged copy | `d67e1fbdecf897bc923d30e772e862eb87edabe5a5cd3160a6416b151193309f` |
| `test/forms/parametric-callables.test.js` | `a786287648f07b6b98094e839a0ac88aca001e3ff2a77b1ae3ac7c1446c696d8` |

Product frozen for lead fresh CLI/full gates and independent CDC replay.

Staged expander matches the raw and embedded hashes. These are CC focused
results. Lead fresh CLI, full gates and independent CDC route replay remain
required for acceptance. No Git mutation or release build was performed.

## Diagnostic correction (historical step before correction 02)

The 80d8 native checkpoint above is superseded for diagnostic wording only.
After lead authorization, the stored-result comparison now emits the actual
and expected types in a stored-function result diagnostic. The negative test
asserts that wording. The JS and its mirror remain unchanged.

The focused Cargo test was inadvertently launched while the lead's full gate
was running. The instruction was misread. It had exited successfully before
the stop request was received. No further Cargo command was launched.
`s02b-ls05-diagnostic-module.log` records 82 passed, 0 failed, 0 ignored.
Strict Clippy passed on the preceding 80d8 checkpoint, not on this final
diagnostic-only delta. The lead owns the next full-gate validation.

| Superseded diagnostic checkpoint path | SHA-256 |
| --- | --- |
| `crates/lykn-lang/src/analysis/parametric_construction.rs` | `d87f3b006c76085f6b82fbd926ca245cbf6c0b04a68e08aa783bf7ee084e4ec3` |
| `packages/lang/expander-core.js` and its embedded mirror | `98da48dfa3cbb186eb3a108447390ef681d313ae857140564e79ce0a3f206300` |
| `test/forms/parametric-callables.test.js` | `bda09bb224881beda00fbdb047059e231349a3a8d9098e580bb6b715b37c3860` |
