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
