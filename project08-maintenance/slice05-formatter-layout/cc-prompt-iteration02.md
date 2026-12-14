# Iteration 02 — formatter layout and configurable width

The Operator authorized this checkpoint in Autonomous Mode with Sol 6.1/high
CDC and distinct Luna 6/high implementation and independent review. Deliver
the remaining #10 layout/width behavior with the approved default of 88 display
columns, CLI > nearest `project.json` > default, and byte equality on all 17
pinned goldens. Local task commits only.

## Intake and owned paths

Exact clean source `0885e44976a65ef75ca85917d0df4cecf60b24fc` on
`codex/lykn-10-formatter-layout` in `/Users/oubiwann/lab/lykn/lang/.worktrees/issue10-formatter-layout`.
Do not edit release or planning. Other contributors share the repository.
You own `crates/lykn-cli/src/{formatter,config,main}.rs`,
`crates/lykn-cli/Cargo.toml`, the minimal related `Cargo.lock` change,
focused CLI integration tests under `crates/lykn-cli/tests/`, and the
`lykn fmt` section/command table in `docs/guides/15-lykn-cli.md`.
Keep the native lexer, compiler grammar, packaging behavior, and all
example/golden source bytes intact. Keep prior Rust formatter tests meaningful.

| Order | Required text or query | Why |
| --- | --- | --- |
| 1 | This complete prompt, source AGENTS.md, current slice plan layout/width and preflight sections, complete ledger, applicable sections of initial prompt and iteration 01 | Authority, source-preservation contract, gates |
| 2 | Collaboration-framework v3.2.0 Codex and Autonomous sections, engineering-methods required-reading and CC intake, testing validation gates, Rust guidelines CLI/configuration, OB-04 and EH-01, native Lykn skill function/literal/CLI sections | Work with actual source, errors and toolchain |
| 3 | Current production formatter, existing preservation tests, Fmt variant and dispatch in main.rs, ProjectConfig/finder and read_json_file, fmt section of guide 15 | Integrate at existing entrypoints |
| 4 | Baseline artifact current golden manifest and ICU section, prior checkpoint verification, source layout of the 17 pinned modules and recursive and i18n examples | Expected bytes and style variations |
| 5 | Exact Git status/HEAD, source worktree, and `rg` for format_source, format_exprs and ProjectConfig callers/literals. Compare the complete 17-file list to the frozen digests | Prevent scope/compatibility drift |

Record loaded extents and query coverage separately. Send a source-cited
readback before modifying source. Use actual Rust 1.97.0 and Deno 2.9.6.
No Python execution, fake substrate, alternate grammar, generated-output
edits, identity changes, external writes, or feature-branch integration.
Use Lykn for authored helper/script/orchestration/validation/evidence/JSON/
command-construction logic. Rust product tests stay Rust. Shell is for direct
invocations and simple filesystem lifecycle.

## Design decisions

**Preserve deliberate line breaks.** The authored 17 contain both compact and
explicitly expanded calls, aligned scoped-let pairs and thread stages, and
block `:body` and async forms. Keep fitting, already coherent authored
multiline structure. Use width to limit eligible output where the renderer
needs to pack or break lines. A wider override does not flatten an author's
deliberate multiline block solely because it now fits. This is a general
source-style rule. No paths, hashes, fixtures, word contents or golden
membership may influence formatting decisions. Prove actual transformations
on unformatted controls as well as stability of the 17 goldens.

**Preservation is binding.** Retain gaps between top-level forms and EOF,
token spellings and trivia checks from checkpoint one. Preserve semicolon
anchors, strings including complete multiline literal bytes, and opaque
reader bodies. Keep conservative CRLF/mixed behavior and rejection of
unsupported `#;` and `#|` with no write. Long indivisible tokens, protected
bodies, and useful attached headers can exceed a soft budget when splitting
would change them. Do not alter runtime behavior, package imports, parser
diagnostics, or broad source layout. Normal compiler reader and public AST
`format_exprs` behavior stay intact.

**Width and configuration.** Count standard Unicode display columns including
indent and delimiters. Recommend the cached `unicode-width` 0.2 crate with
default features disabled, using `UnicodeWidthStr::width` on each logical
line and tab stops of 8 for preserved tabs. It supplies the combining and
wide-character rules without maintaining Unicode tables here. It has no
transitive dependencies. Limit dependency/lockfile changes to this direct CLI
dependency. Saturate arithmetic as needed. Breaks are soft for opaque source.
Use `--line-width N`, parsed as a positive machine-representable integer
(e.g. `Option<NonZeroUsize>`). When present, use it without reading the
lower-priority setting. Otherwise find the nearest `project.json` upward
from invocation cwd with the existing finder. Read optional `fmt.lineWidth`
using the existing JSON reader on this path only. Missing config, missing
`fmt` or missing key gives 88. Present malformed JSON, a non-object fmt,
or a present key that's null, zero, negative, fractional, string, or out
of range gives a path/key diagnostic before touching any input. Keep
`project.local.json` import-only. Preserve combined write/check as read-only
check, existing output/exit behavior, and per-file operation.

## Worked source route

1. Thread one validated width from `Commands::Fmt` through `cmd_fmt` to the
   source-oriented renderer. Use a single exported formatter default constant
   and a width-aware source function (e.g. `format_source_with_width(source:
   &str, width: NonZeroUsize)`). Keep the pre-existing convenience
   `format_source` using the default and preserve raw source validation.
   A formatter-only config accessor can extract `fmt` locally through
   `util::read_json_file` without changing shared package/build config types.
2. Keep the canonical source ranges and known opaque boundaries. For
   ordinary lists on one line, decide compact fit using the current column
   plus both delimiters and the full rendered grouping. Normalize excessive
   spaces. For already fitting multiline forms, preserve authored breaks and
   aligned sibling indentation. Recognize clearly split function heads,
   split short metadata values and an inline named async wrapper as explicit
   layout corrections even in otherwise fitting multiline input. Consider
   nested forms inside fitting multiline parents by source span. For overwide
   eligible lines reflow ordinary child groups, carrying the real column and
   indentation into fit checks. Avoid interpreting string/comment text as
   syntax or treating arbitrary keywords as labels.
3. In a laid-out `func`, keep the name with `(func`. Group short
   `:args`, `:returns`, `:pre` and `:post` values with their labels when
   they fit, and preserve multiline nested values when needed. Keep each
   multi-clause argument/body group separate. Preserve authored `:body` block
   layout. When reconstructing an old exploded head or rendering a new
   multi-line function, a lone short body expression can share `:body`.
   Multiple expressions or overlong bodies start below it at body indent.
   In particular the old issue layout must become
   `(func json-response`, two-spaced `:args (:any data :number status)`,
   `:returns :any`, and `:body (return data))` on their respective lines.
   Put an `(async` wrapper around a named func on its own line with the
   complete function indented. Keep known pair units together where they fit
   in `obj` and typed args. Honor the authored scoped-let binding-list
   alignment, thread-stage alignment and `try`/`finally` sibling placement
   seen in the pinned corpus. Use at least one deliberately poorly laid-out
   newer form as a discriminating render control.
4. Update the real command guide with default, precedence, valid values,
   display width and long/opaque exceptions. Keep compiled JS policy accurate
   per source AGENTS.md and docs/philosophy.md. The user workflow is
   `lykn fmt` on source, with check/read-only semantics.

## Evidence and handoff

- Permanent real CLI tests at widths 60, 88 and 100. Use a fresh one-line
  splittable input to distinguish widths. Test exact boundary including
  indent and delimiters, tabs if supported, wide and combining characters.
  Test a nested cwd, nearest project, CLI override, ignored local overlay,
  bad config/flag and guard bytes in write mode, help, check exit status,
  multiple files and byte-idempotence.
- Prove byte-identical default preview/check on all **17 exact files** from
  the frozen corpus in addition to real transformations of the issue
  fixture, async and at least one newer layout. Prefer the existing tests
  and examples over duplicating raw expected files. Keep the recursion
  and ICU controls supplemental. Test protected spellings/comments,
  newline types, and a long literal whose internal bytes cannot change.
- Run focused Rust unit and real CLI tests, rustfmt, workspace check and
  diff check. Report the exact local commit with both contiguous trailers,
  source scope, test commands/counts/diagnostics and any style decision
  that needs user review. CDC separately runs full `make check`, verifies
  the exact 17 sources against the pinned hashes, and replays the 19
  integration cases and 12-line i18n output on formatted scratch copies.
  Independent Luna reviewer uses an isolated exact commit. If all 17
  do not match, report the actual mismatches and design conflict. A
  golden rewrite, special-case path or empty check cannot repair it.
