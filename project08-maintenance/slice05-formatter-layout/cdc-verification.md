# Formatter source-preservation checkpoint verification

The corrected local source candidate is
`0885e44976a65ef75ca85917d0df4cecf60b24fc` on `codex/lykn-10-formatter-layout`.
Its release base `9f0623ba2f389b4b49b2686851cc50c6523d775e` is the separate
i18n change. The source change touches the native lexer, CLI formatter,
`cmd_fmt` dispatch and one CLI integration test file. Both task commits
have the required contiguous co-author trailers. The reviewer was a distinct
Luna/high context. The Sol/high CDC ran the full and composed gates independently.

## Initial candidate and correction

The Luna/high implementer produced `b1a71651f72e8998e4addb4c79478146aa825aa9`
in a dedicated worktree. The two commit trailers had a blank line
between them. CDC corrected the message at
`a6fa00b956f7f4a70fc9659319925f1a2589f619` and verified identical
trees, parents and diff. The distinct Luna/high reviewer remained
read-only throughout.

On the initial tree the implementer reported 16 lexer, 32 parser,
25 formatter and three real CLI tests passing, along with the
workspace build and format checks. The independent reviewer
reproduced one focused lexer case and all three CLI tests in a
private archive. A separate sandboxed full language test attempt
exited 101 with 1,281 passes and 20 failures. Its diagnostics showed
missing or denied Deno macro subprocesses. CDC's independent canonical
`make check` on that same tree exited zero using real Deno 2.9.6,
including 1,711 JS/Lykn tests with 76 steps and 485 doc tests. CDC
also formatted 19 scratch copies, verified repeat-write hashes
and ran 19 integration cases with zero failures. All 12 i18n output
lines matched the authored run.

CDC and the reviewer both found a real exception despite those green
checks. A single overlong form followed by CRLF gained LF inside the
form while retaining the CRLF suffix. The original CLI test for long
LF reflow also accepted any newline, including the unchanged terminal
newline. A separate suspected prefix problem was withdrawn after a
probe distinguished actual prefixed lists from ordinary sibling lists.

[Iteration 01](cc-prompt-iteration01.md) required compatible newline
behavior and an assertion for an internal break. The implementer
reproduced the original mixed endings and reported 25 formatter and
five CLI tests passing after the correction. The corrected code retains
a form if reflow would add LF breaks in input containing carriage
returns. Short same-line lists can still compact. This conservative
policy keeps current newline bytes and leaves the width policy to
the next checkpoint.

## Final disposition

| Row | Reproduced evidence |
| --- | --- |
| FL-P1 | Pass. The final source path keeps raw array, object, radix, signed-zero, decimal and escaped string spelling, and semicolon comments. An EOF comment-only probe preserved its bytes. Independent focused lexer proof carries forward because the lexer is byte-identical to the initially reviewed tree. A positive LF control genuinely reflows a long form. The final CRLF long-form control byte-matches input, and a short CRLF sibling still normalizes. |
| FL-P2 | Pass. The reviewer reran the five actual CLI integration tests at the final SHA, all exit zero. The tests exercise stdout, check and write behavior, combined flags, repeated writes, unsupported inputs, mixed endings and true long-list wrapping. A CDC CLI probe returned 1 for an unsupported block marker and left the input bytes intact. |

The reviewer inspected the exact correction delta and retained the initial
lexer range evidence and unaffected no-CR/opaque-source observations. Both the
previous CRLF defect and the weakened long-line assertion are resolved.
The reviewer reports no remaining correctness findings in this scope.
The initial denied macro subprocesses are preserved as that run's limitation.

CDC ran the exact final `make check` with Rust 1.97.0 and real Deno 2.9.6
in a clean space-free checkout. It exited 0. Rust, build, citation, lint and
format gates passed. The JS/Lykn suite passed 1,711 tests with 76 steps and
the doc suite passed 485 tests. All five formatter CLI tests ran in that gate.

In the disposable checkout CDC ran `lykn fmt --write` and `lykn fmt --check`
on all 17 ported examples plus the recursive and i18n files. A second write
produced the same SHA-256 values for every file. All 19 existing port and
recursive test cases passed on the formatted sources. The authored and
formatted i18n runs gave identical twelve-line stdout with the real staged
`@lykn/consl`. The disposable files were restored after the checks.

[The full layout ledger](ledger.md) retains FL-03 for composed source
preservation with the approved layout and width changes. The current
increment deliberately preserves authored bodies that contain comments,
multiline literals or opaque reader shapes. Width configuration stays
in the later implementation assignment.

## Checkpoint retrospective

The separate raw-token and runtime checks worked together. All existing
examples still worked after formatting, while a real CLI probe found a
mixed-line-ending regression that those examples could not expose.
The initial long-line assertion illustrates why an EOF newline is
insufficient as a wrap oracle. Carry exact wrap structure or internal
line breaks, CRLF and mixed endings, and real program output as separate
controls into the width increment.

## Native layout and width verification

The separate Luna/high reviewer accepted
`12f844a190bcad48e777af8337f8a4f67bfae4d2` on
`codex/lykn-10-native-formatter`, over the native release base
`d5dba507541ceca8a9615d9040c53ef8338bbe6b`. The Sol/high CDC
ran the canonical and runtime gates independently. The real release
CLI reproduced the split function with `(return data)` and lacked a
width flag. All 17 expected inputs matched the frozen hashes on release.

| Row | Reproduced result |
| --- | --- |
| FL-01 | The default is 88 display columns. `--line-width` takes precedence over `fmt.lineWidth` in the nearest `project.json` from the invocation directory. The test included input outside the project. Invalid settings failed before writes. `project.local.json` did not affect formatting. |
| FL-02 | All 17 default previews matched expected bytes and `--check` exited zero. Independent 100-column checks on all 17 also passed. Real CLI probes exercised function and async layout, nested local repair, trailing delimiters, combining and wide Unicode, display width across tabs and an emoji sequence. |
| FL-03 | Two actual writes matched on all 17 ports plus recursion and i18n at 88 and 60. All 19 real staged-package runtime cases passed after formatting at each width and the 12 i18n lines matched the authored output. Source tests covered raw spellings, comments, protected bodies, mixed line endings and errors before writing. |
| FL-04 | Guide 15 and native CLI help expose the accepted controls. All 14 formatter CLI tests and 4 native process tests passed. The native command works without Deno and retains caller-relative and non-UTF-8 paths. See the authoring handoff below. |

CDC ran `make check` at the final SHA with Rust 1.97.0 and Deno 2.9.6.
It exited zero including Rust tests, lint and format, citation, 1,732
JS/Lykn cases with 80 steps and 485 docs. Both example replays used
disposable inputs and the real staged packages. The i18n specimen came
from the separate local commit `9f0623ba`. It and the 17 goldens are
outside the code diff.

The initial iteration 02 candidate `9d231310` passed the default
corpus and runtime replay. Its canonical lint failed, and real
reviewer probes found closing-delimiter width, continuation-column
and local nested-layout failures. Those were corrected during the
[native transport](cc-prompt-iteration03.md) and
[placement repair](cc-prompt-iteration04.md). Native candidate
`adcff130` passed `make check` and the default corpus. The real
60-column corpus exposed second-pass instability in goal planning.
The final [fixed-point repair](cc-prompt-iteration05.md) rechecks all
17 at 60 as well as the exact default bytes. Independent review of
the final SHA found no remaining issues within the assigned scope.

### Authoring handoff

For Project 09, P07 and book editing, use the default 88 columns or
set a narrower width explicitly when needed. A split function
`(func\n  json-response\n  :args\n  (:any data :number status) ...)`
is regrouped into the authored layout below. Existing fitting
multiline forms retain their breaks.

```lykn
(func json-response
  :args (:any data :number status)
  :returns :any
  :body (return data))
```

Delivery record [pull request #14](https://github.com/lykn-lang/lykn/pull/14)
and [issue #10](https://github.com/lykn-lang/lykn/issues/10).

GitHub's Deno 2.3.1, 2.x and canary checks all passed on PR #14.
GitHub rebase-merged the PR and closed #10 as completed. The resulting
`release/0.6.x` head is `1f538e33443e1cbddd1355b0cfa7da295337d434`.
After fetching it into the verification checkout, CDC confirmed that
its tree exactly equals the independently accepted candidate tree.
There are two linear formatter commits on top of the inspected release
base and zero merge commits. The separate local release checkout's
i18n commit remains available at `9f0623ba`.

## Bind data layout follow-up

The Operator supplied the corrected browser-quote layout at
`b24735028477434f55c93561aad30c35a9e1e3c3` and approved the
`main.lykn` reformat after review. The formatter and regression tests
are at `f2da09b873e21a621ef454f7fc878d4d1dbf44c3` and the approved
example is at `60242f3445241274c3475007f3021f9755c56cf8` in the
local `release/0.6.x` worktree.

On the exact final tree, the coordinator ran the following real checks.

- `make check` passed with Rust 1.97.0 and Deno 2.9.6. It included
  the Rust suites, lint and format gates, 1,732 JS/Lykn cases with
  80 steps, and 485 documentation cases.
- The release-profile formatter passed `--line-width 88 --check`
  on all 26 tracked surface source files. Previewing the two previous
  source files from `53878963` produced the exact approved examples.
- Compiling the two before/after pairs with the same source context
  produced identical JavaScript bytes for each program. Both pairs
  emitted the same pre-existing unused-binding warning.
- The separate Luna/high reviewer accepted the exact final commit in
  a private build. All 16 formatter CLI tests passed, the 17 frozen
  golden hashes and default-width check matched, both previous
  examples reproduced the approved files, and two actual writes
  kept the approved `main.lykn` bytes intact.

FL-05 is complete at the local release commit. The follow-up fits
the existing formatter layout scope.
