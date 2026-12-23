# Correction 01 · consumer replay

Task branch `codex/p11-a04-unused` at `7afe1df860a98ea9a8662dbc85f36fc8eae4a3b4`
in `lang/.worktrees/p11-a04-unused` with Book main `9c769baf`.
The [first review](README.md) remains a release failure. This is a
private correction. [CC's focused checks](correction-01/report.md) and
[CDC's independent replay](independent/README.md) cover the narrow
implementation. The canonical and embedded module change together.
The existing L1 test asserting leakage of two flat names now requires
their absence and still requires the separate ordinary Pair function.
Seven added runnable scenarios on each strict JS entry check both
empty and populated cases, one or both owners used, and preservation
of an independently declared or exported binding and a legacy owner.

The first `make check`, dist, pinned browser build and size gate passed.
The final patch comparison exited 1. CC completed two test edits while
the compiler was building, before those tests ran. The production delta
was identical. Both affected tests passed by name. The pre-run, mid-run
and post-run diffs are preserved. The latter two match the committed
four-file delta with SHA-256
`2bf8d326b0afb11747413f198c249f933a7dd505a7b34973638a56ca3cdb5324`.

The second run started and finished clean on the committed pin. Both
full gates passed build, lint, cited paths, Rust, 1,889 JS/Lykn tests
with 121 steps and 496 documentation tests. Dist, pinned browser build
and official size passed again. All six hashes matched the first pass,
including the reviewed CLI, classic bundle and four compiler copies.
The [raw packet](candidate.tar.gz) includes both gate logs and diffs,
replay inputs and observations. SHA-256
`b4af4f6f374968bf424df559a3aaf094e1a5294548680ea3644110a4bc65642e`.

## Coordinator observations

| Check | Outcome |
| --- | --- |
| PT-06 plus branch and ABI controls | 34 sources, 204 observations, 92 actual executions. The [comparison](cc/compare.lykn) found no discrepancy with the promoted PT-06 results. |
| Selected payload sequence | 140 checks per stage plus 28 shared classic, 168/168 on each. |
| Retained match and alias cases | 230 per stage plus 46 shared classic, 276/276 on each. All 60 Public/browser output pairs were byte-identical. |
| Nested evidence | 60 per stage plus 12 shared classic, 72/72 on each. Both retained suites produced identical build and dist JSON. |
| Erasure | All four local identity runs matched the promoted log. The 17 scripts from the application cost test matched the accepted hashes. The browser compiler measured 104,395 gzip bytes on pinned Deno 2.7.7, up 20 with 6,197 bytes left. |
| Package | 11 compiler controls, nine audits, eight runtime checks, stripped consumer and declaration parity passed. Strict TS accepted the intended consumer and rejected the write and second evaluated owner with TS2540 and TS2322. |
| Teaching | All 24 teaching cases and 50 examples in eight sections passed, plus five in §10.2. Four and one blocks respectively were explicitly skipped. §10.2 and §10.8 teach qualified constructors and shared singleton identities. The correction restores that published behavior without changing the reader's spelling. The [rendered review](../../../../project03-language-evolution/arc14-applied-adt-matching/artifacts/acceptance/publication.md) is for this same Book. |

## Reproduction

Use the [Project03 replay protocol](../../../../project03-language-evolution/arc14-applied-adt-matching/artifacts/typed-prefix/replay.md)
with this compiler root, separate clean scratch and the retained inputs.
Use the final verifiers only. Each matrix includes classic once per stage
for comparison. Count each shared classic run only once overall.
Warnings about bindings used inside loops appeared while compiling the
Lykn verifiers. The verifiers ran to completion. Repeat [the ABI and
identity checks](README.md) with the candidate CLI.

For PT-06, in the packet's `pt06` directory, compile each of
`target/verify-candidate.lykn`, `target/compile-public.lykn` and
`target/compare.lykn` to its adjacent `.js` with the candidate.
Preserve the retained JSON before replay. Follow the [CC command](cc/report.md)
with the absolute candidate root and label `candidate`. Compare the
decompressed promoted observations with the candidate observations
using `deno run --no-config --allow-read=. target/compare.js old.json target/acceptance/candidate/observations.json`.
For the identical-script check follow the [cost protocol](../../../../project03-language-evolution/arc14-applied-adt-matching/artifacts/acceptance/cost/README.md)
with native esbuild 0.27.4. Run `shasum -a 256 -c previous.sha256`
in the resulting cost directory.
