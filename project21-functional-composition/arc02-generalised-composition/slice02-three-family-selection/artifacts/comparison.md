# Three families and a non-leading payload

[GC-02 checks](../ledger.md) · [Owner proposal](../../../../project03-language-evolution/arc21-lexical-composition/slice02-local-owner-selection/artifacts/owner-review.md)

## Current compilers

[Evidence packet](review-inputs.tar.gz) SHA-256
`b0eb4e8bddb269dbe44041b153150fbfc6d493e734dd2a583a9cc907076a6504`.
[Independent review](../../../../project03-language-evolution/arc21-lexical-composition/slice02-local-owner-selection/artifacts/owner-selection-interim-verification.md)
covered 16 native outcomes. After extraction the lead rebuilt the two
Lykn scoring programs and reproduced both reports from the saved rows.

These results are about named functions. The public clause and automatic
selection remain proposals. The lead refreshed the dedicated checkout
at d0ef1e3d with `make fresh-artifacts`. The CLI hash starts d0c35801.
Four routes mean native checked, native stripped, Public and default
browser. Tests used Deno 2.9.6 with local packages.

- The staged [named joins](three-families.lykn) give seven lines on all
  four routes. An explicit [saved Option step](saved-option.lykn) adds
  two more. The programs use distinct implementation bindings, distinguish
  an early error from a later one and concatenate Writer notes as fg.
  The checks do not assert identity of a rebuilt Result wrapper.
- Both [Decision bind](decision.lykn) and [saved composition](derived.lykn)
  print true and early. Reason comes first and Value comes second.
  The generic function preserves Reason even when changing Value
  from number to boolean. The first trial put a computed boolean inside
  the constructor. The native checker could not establish its payload.
  Choosing a complete constructor in each branch worked.
- A [deliberately lossy function](lossy.lykn) is a valid ordinary
  function on all four routes. It turns an early string reason into 42.
  Its signature changes a second slot and must disqualify it as a
  generic bind implementation. Even a valid signature cannot prove
  that a library obeys its intended laws.
- The lead Decision matrix contains 12 exact successful executions and
  20 compile refusals. Changed reason, wrong payload, unrelated owner
  with equal case names, wrong second stage, and the proposed clause
  each fail on all four routes. The first wrong-stage control failed in
  the first stage itself. After correcting that body, the contradiction
  comes from pairing the two stages. The proposed clause is currently
  rejected as an extra declaration argument. This provides no evidence
  of an implementation-specific diagnostic.

## Order matters

The original CC programs pass natively. Public and browser reject
`join-option` with an unproved first argument. Recreating just the
reused input did not suffice. Staging the individual inputs repaired the
calls but left a delayed match without proof. The staged controls
therefore consume each result immediately. The original failures remain
in the packet. Two small pairs isolate the difference.

| Input under data/order/inputs | Checked and stripped | Public and browser |
| --- | --- | --- |
| forward | none | Missing proof for the second call’s first argument |
| near | none | none |
| delay-match | n=3 | Open subject requires a fallback |
| immediate-match | n=3 | n=3 |
| sequential | n=3, none | n=3, none |

Only the type declaration changed for the baseline. With ac262de0 CLI
dee54ec7 and package expander 45038d8a, all 20 observations matched
d0ef1e3d. Both the per-route outcomes and the complete textual report
agree. [D-2612-CORD](../../../../backlog/discoveries.md#d-2612-cord--two-local-joins-lose-evidence-on-public-and-browser)
tracks the difference. No choice of which compiler to change follows
from seeing them disagree.

## Replay

From the extracted lead owner-selection directory, copy the refreshed
CLI as candidate-lykn and the contents of target/lykn/build as build.
Use a clean copy for fresh execution. The baseline subdirectory needs
the corresponding ac262de0 CLI and packages. The packet contains inputs,
Lykn observers and captured outcomes. The compiled observers are generated
from Lykn. The archived initial scoring and generation attempts stay
separate from the final checks.

```sh
./candidate-lykn compile observe.lykn -o observe.js
deno run --config project.json --cached-only --allow-read=data --allow-write=data --allow-run=./candidate-lykn,deno observe.js selection
./candidate-lykn compile score.lykn -o score.js
deno run --no-config --allow-read=data score.js
./candidate-lykn compile compare.lykn -o compare.js
deno run --no-config --allow-read=data,previous/data compare.js
```

Repeat the observer invocation for families, reuse, staged and order
to refresh those rows. Run order from previous with its own dependencies
to replay the comparison. The comparison checks 20 rows per revision
and eight staged executions. Keep these separate from the Decision
matrix and independent CDC observations.
