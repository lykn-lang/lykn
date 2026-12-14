# Current package outputs closing report

Luna/high implementation attestation, recorded by CDC on 2026-12-13.
The scoped local candidate on `codex/lykn-live-dist-outputs` is
`02070b35bc0585b864402203924635104a281df0` with tree
`924aec64662aa47364ea005844109efdc795430f`, based on the published #11
The final head is `bd47c3e9e46823e4e49c9e8ca3050356a859028f` after a
guide copy edit. The independent reviewer accepted the final wording,
and the full exact-head gate passed.
merge `f0504067`.

| Row | Implementation disposition | Evidence |
| --- | --- | --- |
| LD-01 | Done | A real warm runtime build followed by source removal and direct dist excludes the stale JS and its declaration stub. Current JS and Lykn outputs still execute. |
| LD-02 | Done | Tooling uses the runtime filter. Macro staging independently filters warm generated artifacts and retains its current source. The real publishing package-kind, plugin-project and plugin-package-dist suites passed. |
| LD-03 | Done | A current authored JS file replaced a previously compiled output with a newer cached timestamp. Source bytes reached build and dist, and the stage passed real Deno checks. The CLI guide records the current-source staging contract. |

The [implementation assignment](cc-prompt.md), [independent review](cdc-verification.md),
and [retrospective](cdc-retrospective.md) record scope and acceptance.
The [reproduction and verification evidence](artifacts/reproduction-and-verification.md)
is the sole supporting artifact.

## Bubble-up to Project 08

Runtime, tooling and macro dist now select staged module output by the
current input paths of the member. The declared plugin assets and working
package exports continue through their normal routes. Cached files from
deleted inputs can remain in the local build tree, which also supports
explicit compile output. The staged package is the corrected deliverable.
The separate local candidate has its own release decision.
