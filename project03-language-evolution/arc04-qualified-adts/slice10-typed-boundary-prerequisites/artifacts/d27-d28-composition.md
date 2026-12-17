# D27–D29 compiler and Book composition

This is the historical local D31 verification. See the
[promotion receipt](d28-promotion.md) for the final published compiler
and Book pins and their hosted verification.

2026-12-17. Local candidate accepted in Autonomous Mode with Luna 6 High
implementing and Sol 6.1 High independently reviewing. The compiler and
paired Book are ready for a promotion decision. All new executable
research helpers used Lykn. No Python was used.

| Ref | Commit | Tree or relationship |
| --- | --- | --- |
| Published compiler `release/0.6.x` | `2f15f7cb3345cebacde99f05312463bc775d14de` | D29, with parent D27 `5c53f3f7721961c0f46778e9b4232b2d7e202aa9` |
| Compiler `codex/s10-d28-over-released-d29` | `04e89752b1b0fa517665731d75d209c429f30e41` | Tree `10ef0cc97b9b7e3f3610e6f80992463633a7bf0a`, sole parent exactly the published pin |
| Published Book `main` | `8fa1a55dc674a17c0eeb6069ce3cb2b8faed0199` | Includes the two earlier `:void` sections |
| Book `codex/s10-d28-book-composition` | `1161cce6ca3f29926ef32b8105f6f0a61c9dec3c` | Tree `cea8e3c090047bdc00124f2994f659fbc39eceb2`, two linear commits above Book `main` |

Compiler and Book worktrees are the `source` and `book` directories
under `/private/tmp/lykn-s10-final-composition`. Both were clean at the
verified pins. The original D28 compiler commit was `7c939a36` and the
original §21.3 Book commit was `7f130e1`. The Book candidate also replays
the already accepted §§10.2 and 14.3 lessons from `dad3b23de`, which had
yet to reach Book `main`. All three replayed lesson bodies match the
accepted source. The local Book default branch was briefly advanced by
the initial replay and restored after preserving the exact commit on
the task branch.

[D30](../cc-prompt-iteration30.md) verified `a17c9570` on D27
`5c53f3f7` before the published release advanced. The same Book pin
passed on that candidate. [D31](../cc-prompt-iteration31.md) replayed the
resolved D28 patch onto released D29 and reran the compiler and
compiler-linked Book gates. D27 still covers an ordinary single clause.
D29 enables a single typed discard in the winning clause, after
dispatch, with private binding identity and immutable source locals.
D28 enables exactly two distinct static selections only in a named
synchronous generator. Each route keeps its own selection count and
discard allowance.

## Compiler verification on the successor

| Gate | Result |
| --- | --- |
| `make check` | Exit 0. 2,181 Rust tests across 59 result groups, 1,765 JavaScript/Lykn tests with 98 steps and 486 compiler documentation blocks. Build, lint and cited-path checks passed. |
| M6 materialized compiler | Six populations passed and 20 files compared byte-for-byte. Strict copied CLI 103 tests/6 steps, builtin 1/2, nested clause 1/2, ordinary formals 6/8, async formals 3/2, generator formals 5/8. |
| Cold kernel writer | A fresh Deno cache and XDG root passed `cargo test --locked -p lykn-cli --test contract_predicate_lowering generator_formal_boundaries_survive_native_and_kernel_writer -- --exact --nocapture` (1/1, exit 0). The real pinned Astring dependency was used. |
| Standalone embedded Source | Each of the three fixtures ran from a separately copied, real optimized CLI with a cold XDG cache and a Lykn macro trigger. Each result after the trigger marker matched native checked stdout. Each materialized helper and classifier matched canonical bytes. |
| DD-37 | `make bundle-size-check` exited 0. Browser bundle gzip was 78,691 bytes against an 81,920-byte budget. The existing Astring export-condition warning was emitted. |
| Independent review | 2 Rust tests, including the 26-fixture transport test with 104 runtime evaluations. The documented public/browser tests passed 12 tests and 18 steps. The frozen D29 packet passed 24 evaluations across six compiler routes, including winning-clause isolation, mutation rejection and preserved effect ordering. Held-case controls retained their previous lowering. |

The optimized executable SHA-256 was
`77d0e7824758145d350fdf86eebed7b50b3215f7816e096762a4273df4efd542`
using Deno 2.9.6. Root compiled and ran the ordinary discard fixture,
the [frozen D28 witness](two-selections-one-iterator-baseline.lykn), and
the selected-clause discard fixture, each through native checked,
native stripped, actual public Source, browser compiler, and actual
native kernel JSON followed by the public writer in both modes.
All 18 evaluations exited zero. Public, browser and checked kernel
stdout matched native checked. Stripped kernel stdout matched native
stripped. Runtime stderr was empty. The frozen D28 input SHA-256 was
`d1d7b11c191a9476f82ec3c98d8c1c55c8d9dcf29fb0ed3e870ff9c39c90a84a`.

| Fixture | Checked stdout SHA-256 | Stripped stdout SHA-256 |
| --- | --- | --- |
| Ordinary typed discard (D27) | `882c4b0ca9afe471f96745b036a5a5e2b427d0ad524fee5a1af5c3bc49847f18` | `614729ed759d9e0655077d1877f86f594be8f9c3970b6471db534ca4f356c933` |
| Two selections (D28) | `bb5f858c1580e3566ee6dfe7065ba1ed0fb08fe6ecf1b245be5b3cd4ffeadf9b` | `9c9410b5bb46177f586a752ff55f515c5c67ba4d29a0875dfb81f2da4902f640` |
| Selected-clause discard (D29) | `8fb50a3c1c628645a1f597abd3dfd60fb3d48956b6ea2dccec04002495a17bef` | `43734169676126343a6aef9648b678fa941dfb19af9274137bab6b0c882f3c9e` |

## Book verification with the successor

`lykn test --fence lisp` with one `--docs` argument per page generated
five test files and passed 22 blocks, with no failures or skips.
The pages are §§5.2 and 7.1 for `:void`, §10.2 for a typed ADT field,
§14.3 for nested typed patterns, and §21.3 for generator setup and resume.

Root executed four exact Book examples in native checked, native
stripped, and public Source modes. All 12 executions passed and matched
the corresponding first-composition stdout. The explicit return example
prints `undefined 42`. The checked constructor rejects the invalid
field, and the checked nested pattern rejects the invalid leaf while
showing the selection order. The checked generator example performs
setup and closes the iterator at call time. It rejects the invalid
selected parent at its first resume, before the body. Stripped output
demonstrates the intended behavior with assertions removed.

The exact Book candidate passed its `make test-build` gate including
15 protocol tests and rendered successfully with the configured HTML
and EPUB builders. The EPUB archive passed `unzip -tq`, and the new
section headings were inspected in both rendered formats. Rendering
reported the existing Mermaid preprocessor version warning.

The first fence invocations did not select the Book's `lisp` blocks.
The corrected invocation above measured all 22. One D27 comparison
initially used the old wrong output filename. The corrected comparison
matched the original checked and stripped oracles. The
[independent review](d27-d28-independent-review.md) records its own
attempts, isolation controls and known warnings.

The [verification logs](d27-d28-composition-logs.tar.gz) retain the
canonical output, focused cold and Book gate output, and fixture stdout.
The [slice close](../closing-report.md) records which behavior S11 can
use and how Arc04 handles the unproved remainder.
