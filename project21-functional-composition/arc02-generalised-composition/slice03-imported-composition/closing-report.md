# GC-03 · Imported composition

[Ledger](ledger.md) · [Independent verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md) · [LC-03](../../../project03-language-evolution/arc21-lexical-composition/slice03-imported-owner-selection/closing-report.md)

Accepted locally at 87359a59 on codex/p21-a02-composition.
[One consumer](artifacts/three.lykn) imports three libraries that
implement the same operation. The consumer uses the same
operator for each owner. The imported step can be generic. A wrapper
followed by a concrete stage works with the [explicit signature](artifacts/forward.lykn)
or [without repeating it](artifacts/generic-saved.lykn).

The [trial](artifacts/module-trial.md) covers both the successful and
unsuccessful forms. Its 276 primary observations contain 146 executions
and 130 expected refusals. The supplement adds 32 checks including
unannotated composition. Some controls overlap. The separate local
regression replay retains all 184 outcomes. The native checked and
stripped consumers agree on 93 generated declaration files, which
also passed Deno check. Static typing rejects a lookalike function
where the owner's selected function is absent. Writer runs twice with
the notes in order. An absent Option skips the continuation. The two
Result failure sites stay distinguishable.

Fresh extraction reproduced the main scores, supplementary scores,
declaration checks and all 184 earlier outcomes. The compiler emitted
unused-binding warnings for research helpers. The four extra
unannotated forward-composition runs returned 6. The original 32-case
supplement exposed two failures before correction 02.

[Replay](artifacts/replay.md) · [Lead evidence](artifacts/modules.tar.gz)
with SHA-256
`f5b7992796df99968c9709ba0992e8c4d90a5fbc2fe5baa8321afe97361bb720`.
Paths in the replay instructions start at modules inside this archive.
The first gate and failed probes remain for comparison. Use final,
supplement and legacy for accepted runs. Compiler binaries and compiled
package copies are excluded. LC-03 holds the separate CC and CDC packet
and the complete gate disposition.

Keep the older native let initializer and export-before-match cases
visible in the [protocol](artifacts/replay.md). This slice demonstrates
checked source modules. GC-04 retains the application examples,
human review, Project11 handback and the dedicated Book section on
threading, forward composition and contextual composition. The real
Option and Result packages remain Project11 work.
