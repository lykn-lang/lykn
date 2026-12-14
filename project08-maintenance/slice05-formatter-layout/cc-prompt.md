# #10 checkpoint one — preserve source through the formatter

Operator authorized on 2026-12-14. Implement the source-preservation checkpoint
in Autonomous Mode. The approved future default is 88 display columns with
`--line-width` over `project.json` `fmt.lineWidth` over default. Width behavior
and form-specific layout are downstream. Verify and return this checkpoint
before that work is opened.

## Intake and ownership

Use `/Users/oubiwann/lab/lykn/lang/.worktrees/issue10-formatter-layout`, branch `codex/lykn-10-formatter-layout`, clean at
`9f0623ba2f389b4b49b2686851cc50c6523d775e`. This base includes the reviewed multiline ICU
example and guide. You own writes and Git operations only in this task
worktree for the listed implementation and test paths. Other contributors
share the repository. Preserve their changes and worktrees.

Required reading in order. Load the actual identified extents and record scope
and any unresolved gap in the return. Before edits, send CDC a concise
source-cited readback from the exact branch. Record observed text extents and
observable queries separately in your execution notes and return.

| Order | Required text or query | Reason |
| --- | --- | --- |
| 1 | This entire prompt, the active preflight and preservation checkpoint in `slice-plan.md`, the entire `ledger.md`, and source `AGENTS.md` | Authority, protected rows and repo rules |
| 2 | Collaboration-framework 3.2.0 Codex/Autonomous adapter, engineering-methods prompt author's CC intake section, testing validation gates, Rust guidance traits as needed and OB-04, OB-05, EH-01 | Bounded intake, real tests, borrowed source slices and recoverable errors |
| 3 | Source `skills/lykn/SKILL.md` document selection, functions/literal/CLI conventions and `docs/guides/17-template-and-i18n.md` section on multi-line ICU strings | Preserve authored syntax and compiled behavior |
| 4 | Complete lexer production code through the test module boundary, `reader/mod.rs`, parser class through its test module, `formatter.rs` production code, and `main.rs` Fmt variant and `cmd_fmt` | Reuse real lexical/parse rules and the current command |
| 5 | [Baseline observations](artifacts/release-formatter-baseline.md#observed-baseline) and [ICU control](artifacts/release-formatter-baseline.md#long-icu-template-specimen), then exact Git status/branch/HEAD and `rg` usage sites of `format_exprs`, `tokenize`, `SpannedToken` in the two crates | Establish the defects, preserved callers and current owner |

No Python execution is permitted. Use Lykn for any authored helper, script,
orchestration, validator, evidence processing, JSON or command-construction
logic. Rust tests in the actual Rust modules and CLI suite are product tests.
Shell is for direct real invocations and simple filesystem lifecycle.
Keep generated artifacts in ignored target paths or private temporary storage.
No fake substrate, alternate lexer/parser, dependencies, grammar changes,
Git identity change, external action, release integration or edits to approved
example/guide bytes. Rust 1.97.0 and real Deno 2.9.6 under
`/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime` are available.
Use absolute separate writable cache paths where needed.

## Binding behavior and worked implementation route

The command must never rewrite non-whitespace source material. Preserve raw
lexemes with Unicode, escaping, radix, signed zero, decimal spelling, quote
prefixes and `#a/#o`. Preserve semicolon comments exactly and their placement
relative to forms. Keep the canonical compiler reader and public
`format_exprs` behavior/API. Test failed inputs and mode behavior through real
`lykn fmt`. No compiler-wide retention or change to DD-62's scope.

1. In `crates/lykn-lang/src/reader/lexer.rs`, reuse the existing skip/scan
   and `next_token` paths to expose an opt-in formatter source view. Carry
   canonical tokens plus ranges into the original UTF-8 buffer and semicolon
   comment ranges. Use existing scanner positions mapped to byte boundaries
   or analogous shared scanning. Keep ordinary `tokenize`, `SpannedToken`
   and parser callers compatible. Do not infer comments by searching strings.
   Protect true `#;` and `#|` marker forms before formatting, including
   the parser's Hash+vertical-bar atom route. Report them explicitly where
   the native reader cannot safely handle them. A marker inside a quoted
   string or ordinary semicolon comment is ordinary source text.
2. In `crates/lykn-cli/src/formatter.rs`, add a source entrypoint driven by
   the same canonical parser. Recommended route is to use top-level spans for
   whitespace edits and copy all inter-form trivia, leading/trailing space,
   line endings and EOF state byte-for-byte. Within simple lists, retain
   useful current generic 80-budget/two-space reflow and render leaves from
   the original lexeme ranges. Preserve prefixed forms and dotted pairs as
   opaque source in this checkpoint. Leave a form containing comments or a
   multiline string unchanged; include a comment on the form's closing line
   in this protection. Conservatively retain CRLF/mixed-line-ending form
   bodies if needed to avoid introducing conflicting line endings. Plain
   ordinary lists still format and become byte-idempotent. This is a
   source-preservation checkpoint before deciding how to lay out those
   protected bodies. Treat gaps and raw token/comment byte equality as
   contracts. The internal range representation and renderer helper names
   are recommendations. Explain any evidence-grounded refinement.
3. Verify any emitted candidate with the shared lexing view. Compare the
   ordered raw token spellings and comment bytes/anchors, independent of
   offsets. Preserve the canonical reader's acceptance and fail closed if
   the planned edits change tokenization, lose source, or cannot establish
   a valid source mapping. Do not add a separate grammar. Expected input
   failures return an actionable `Result` diagnostic with source location,
   and `cmd_fmt` supplies the path. In `crates/lykn-cli/src/main.rs` switch
   only `cmd_fmt` to the source entrypoint. Reuse existing stdout/check/write
   flow, including check winning over simultaneous write. Fully read,
   validate and render each file before any write to that file. Leave the
   existing per-file error behavior and no-input errors in place.
4. Own only the three Rust production paths above and a focused new Rust CLI
   integration file under `crates/lykn-cli/tests/`. Inline lexer/formatter
   coverage belongs beside the code. Keep the release examples, guide,
   width/config surface and public compiler behavior protected.

Underlying constraint: this formatter should manipulate whitespace in source.
Printing a decoded AST, even after reader equivalence checks, still loses
comments, escaped spellings and numeric lexemes. Using borrowed ranges avoids
new grammar behavior. Use existing `LyknError::Read` or a small additive
formatter error mapping for genuine failure, with no panic on normal input.

## Oracles and return

- Show actual old and final CLI output for a plain list with excess spaces
  and one long ordinary list. Expected examples include
  `(  obj   :name   "lykn" )\n` to `(obj :name "lykn")\n`
  with equivalent escaping and a byte-stable second pass. Include a real
  lexer test for UTF-8-safe ranges across escapes and CRLF.
- Preserve terms such as `#a(#16rFF -0 1.00 "café")`, `#o`, quoted/quasiquoted
  and unquoted forms, a string with `;`, Unicode escapes, and dotted pairs.
  Check a notice, a trailing comment, inside-form comment, comment-only
  input, empty input, final comment without EOF newline, CRLF and a real
  multiline ICU-like literal. Demonstrate the formatter still formats an
  ordinary neighboring form while protecting authored comment bodies.
- Real CLI tests cover check 0/1, repeat writes, stdout, multi-file inputs,
  combined check/write with unchanged bytes, and unsupported/malformed
  inputs that leave their file intact. Cover true `#;` and `#|` and false
  positives in strings or comments. Use existing fixture/temp conventions.
- Run focused lexing/parser, formatter and real CLI tests with Rust format
  and diff checks. Return command/output and exact clean local commit
  promptly with both required trailers and explicit file ownership. CDC
  runs the candidate full `make check` and the runtime corpus on scratch
  formatted copies. The distinct reviewer inspects the exact committed
  delta and reproduces the preservation and command gates. FL-03 remains
  open for final composed width/layout acceptance.
