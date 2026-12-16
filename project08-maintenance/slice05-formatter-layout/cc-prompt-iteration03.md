# Iteration 03 — transport #10 to the current native formatter

On 2026-12-14 the Operator asked to check live issue #10 and close it
when fixed. GitHub reports it open. At the status check, the remote
default branch was `release/0.6.x` at
`d5dba507541ceca8a9615d9040c53ef8338bbe6b`. Its `af817e59` moved
formatter dispatch from the original task base's `main.rs::cmd_fmt`
into the registered native command at
`crates/lykn-cli/src/command_host/native/fmt.rs`. That handler still
uses `reader::read` plus `formatter::format_exprs`. It has no width
option and still has the ticket's behavior. All 17 golden sources
are the same bytes at this release base and the pinned revision.

## Intake and ownership

Read this prompt, the complete [layout assignment](cc-prompt-iteration02.md),
repo AGENTS and the active Rust, verification and review guidance.
Read the exact source commits, the native registration and invocation
context, `tests/native_fmt.rs`, the shared config finder and the
formatter CLI guide. Record current status, source/target SHAs and
the real command route before editing. You are the single named Luna/high
source writer. The separate Luna/high reviewer and CDC use private
read-only gates. Preserve concurrent work and user changes.

Reuse the task worktree only after its iteration 02 candidate is
committed and clean. Retain its local branch and exact SHA. In that
same worktree use `codex/lykn-10-native-formatter` on the verified
release revision. No changes to the local `release/0.6.x` branch, and
no push, merge or issue close by CC. Bring across only #10 source
preservation, layout/width, tests and guide behavior. The separate
i18n example/guide commit `9f0623ba` is an acceptance input for runtime
replay and stays outside the #10 source diff.

## Implementation

- Preserve the native lexer ranges and formatter from the accepted
  checkpoint, including CRLF guard, and carry the layout renderer,
  default width, direct Cargo dependency and focused CLI tests.
  Use existing Git history, explicit path selection, and a linear
  source commit. No side merges, source rewrite, generated changes or
  new test harness. Keep the previous task branch available.
- Add the typed flag to `FmtArgs` and wire the source-aware formatter
  through registered native `fmt`. Resolve explicit width first, then
  nearest `project.json` from `NativeInvocation.cwd`, then 88. Reuse the
  shared upward search/JSON reader. Preserve caller-relative and non-UTF8
  paths, operation without Deno, exit codes, multi-file behavior and
  existing registration, help and plugin collision behavior.
- Preserve source gaps and EOF line endings. Update native `fmt`
  assertions that previously expected an inserted EOF newline after
  an input with none, with matching exact source-retention assertions.
  Retain the existing process, stream and first-error checks.
  Invalid project config and flags fail before writes.
- Move only the #10 guidance into the current formatter section without
  losing the native Rust/projectless behavior documented upstream.
  Retain both contiguous required co-author trailers and normal hooks.

## Gates

Run the existing standalone native-process tests, exact real CLI
reproduction of the issue, conditional layout cases, the 88/60/100
width and configuration controls, and 17 frozen goldens. Review the
transport against the reality of the registered command path and its
invocation context. CDC independently runs exact-source `make check`,
compares all 17 bytes, verifies a second pass at 88 and 60, and
replays the 19 native staged-package cases and the 12-line i18n example
on disposable inputs. Any reviewer finding remains open until reproduced
and addressed. Only the accepted native release-compatible candidate
can satisfy the live issue's closure condition.
