# Implement the first three Lykn surface examples

Implement a local source candidate for Project 10 through layout review.
Source worktree is the managed `lykn-project10-surface-examples/lang` on
`codex/project10-surface-examples`, base
`641618012a3fe7b9f3d097431be9963ff621d2e6`. Own only the three new
`examples/surface/` files listed below. Other worktrees have active owners.
Leave planning, existing examples, formatter and dependency files to their
owners. No new infrastructure or dependency, external action or Git identity
change. No mocks, fake harnesses or second runtime implementations. Use Lykn
for all authored helper, validation, evidence-processing and orchestration
logic. Shell is for direct commands and simple lifecycle. No Python execution.

## Intake before edits

- Read this assignment, sibling slice plan and ledger, and source `AGENTS.md`
  in full. Check exact branch, clean scope and source pin first.
- Read the parent project plan's scope and current authorization, and the
  four corresponding inventory rows (FizzBuzz, Church and the two scripts)
  in the planning worktree under `project10-surface-examples/`. Read those four
  files from `~/lab/lfe/lfe` in full at
  `0aa820e93bb592a821fe0a50b1db7e8926e56b30`; check per-file notices. Keep
  origin path(s), commit, attribution, applicable notice and a short statement
  that this is a Lykn adaptation. Write comments as meaningful example prose.
- Read the source `skills/lykn/SKILL.md` and its relevant guides. In
  `docs/guides/09-anti-patterns.md` read the kernel, types, equality and state
  rules. In `00-lykn-surface-forms.md` read Functions, Types & Pattern Matching,
  and array literals. Read `06-functions-closures.md` ID-01, ID-02 and ID-09,
  `05-type-discipline.md` ID-14 and ID-15, `12-deno/12-01-runtime-basics.md`
  ID-09 and `15-lykn-cli.md` run, check, lint and fmt. Those establish surface
  forms, typed parameters, real CLI arguments and exact arithmetic. Return
  brief intake facts and immediately proceed if coherent.

## Implementation and behavior

1. `fizzbuzz.lykn` ports the mapping and ordered remainder patterns,
   including the source's 3 → Buzz and 5 → Fizz convention. A named typed
   function maps one number and a named typed range function builds the
   sequence with native array operations. Use pattern clauses for both,
   just 3, just 5 and ordinary numbers, in that order. Require a positive
   integer within the demo's stated bound if a guard is needed to make its
   range contract clear. A no-argument run prints exactly one JSON line
   `[1,2,"Buzz",4,"Fizz","Buzz",7,8,"Buzz","Fizz",11,"Buzz",13,14,"FizzBuzz"]`.
2. `church-numerals.lykn` defines a zero numeral, successor, a bounded
   construction and conversion to an integer by applying an increment
   function starting at zero. Preserve the curried closure concept, with
   descriptive names and native surface `fn` for anonymous functions.
   Use the supported type syntax for higher-order boundaries with an
   explanatory comment if the callable shape needs a general annotation.
   A no-argument run prints one JSON line `[0,3,5,25]`. Compute the values
   through the numeral functions, so the examples test the actual closures.
3. `factorial-cli.lykn` consolidates the two LFE scripts. Separate argument
   validation from factorial arithmetic. Use `Deno:args` and exact BigInt
   accumulator or bounded recursive result. Accept exactly one argument of
   nonempty ASCII decimal digits with numeric value 0–100 inclusive. Check
   shape before conversion. Reject missing, extra, nondecimal, negative,
   fractional, whitespace-bearing or out-of-range input with exit 2, empty
   stdout and one stderr usage line
   `Usage: lykn run examples/surface/factorial-cli.lykn <integer 0–100>`.
   Success exits zero with one stdout line `factorial N = VALUE`, normalized
   decimal for N and plain decimal BigInt result. Examples 0 → 1,
   12 → 479001600, 25 → 15511210043330985984000000. Explain the limit
   as a deliberate bound for this teaching program. Use no recursion or
   conversion behavior that implies unbounded stack or integer support.
4. Hand-format the source. Use compact short forms, function names on the
   opening line, aligned keyword/value pairs when they fit, and indentation
   that exposes nested matches, calls and closures. Keep layout purposeful
   for readers, with the current compiler's semantics and no new formatter
   rule. The three real source files will be presented as proposed layouts.

## Verification and return

Use Rust 1.97.0 and Deno 2.9.6 from
`/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime` on PATH. The pinned
real CLI `/private/tmp/lykn-issue11.f0pKl7cX/baseline-lykn` is available for
focused checks, with a private DENO_DIR. Run `lykn check`, `lykn lint`, and the
actual documented `lykn run` commands. Verify factorial 0, 12 and 25, the upper
boundary 100, and invalid examples no args, two args, `-1`, `1.5`, `12x`,
`101`, and a whitespace-bearing argument. Capture statuses and stderr/stdout.
Use `lykn fmt FILE` in stdout mode for each example and identify meaningful
diffs from authored source. Check `lykn fmt --check` status explicitly, and
validate source hashes or an equivalent Git byte check before and after.
Record a baseline mismatch as evidence, without updating the expected files
from formatter output. Inspect emitted JS where useful with `lykn compile`.
Report and stop if a port needs infrastructure. Documentation discovery only
covers Markdown and HTML, so source examples need their direct run commands.

Run `git diff --check`. Commit only the three source files locally on the task
branch with the repository's two contiguous co-author trailers, without
changing identity. Send the exact candidate SHA promptly so CDC can start the
source worktree's `make check` and the independent reviewer can run it from
a pinned snapshot. CDC owns running `make check` and closing records. Include
the precise reproduction matrix, before/after layout observations and proposed
ST-01–ST-04 dispositions. Mark the Operator layout gate as pending.
