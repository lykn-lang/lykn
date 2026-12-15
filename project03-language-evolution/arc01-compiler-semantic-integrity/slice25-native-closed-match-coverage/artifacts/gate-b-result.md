# S25 Gate B — CC proposed result

Status: CC proposed delivery for independent CDC disposition. It proposes all
eight NC rows for closure; the CDC verdict and owning ledger record the final
status. This report is not an integration, release, or human-acceptance claim.

## Exact product pins

- Source branch `codex/p03-a01-s25-native-coverage`, worktree
  `/private/tmp/lykn-p03-a01-s25-source`: clean commit
  `b58e10eba4cf4a5b70843ad383d02fbe0fa417f7`, parent
  `ad8281de716d80f6c6b4ddfce88092e3db11d773`. It changes exactly
  `analysis/{mod,match_subject,match_check}.rs` and
  `crates/lykn-cli/tests/native_semantic_preparation.rs`. The first local
  message-only commit `a8edb68664ab3dd3cf1a720af701a3982c25ed2f` had separated
  trailers; its tree and parent equal the corrected commit's tree and parent.
  Final raw message has adjacent required trailers. No source integration or
  push occurred.
- Book branch `codex/p03-a01-s25-native-book`, worktree
  `/private/tmp/lykn-p03-a01-s25-book`: clean commit
  `2c90f1a8df4e7d0c03d03c0ff33f1fd4841decd5`, parent
  `6461a26dfd4dca82125de40a8637c9a8397e626d`, adjacent required trailers and
  exactly the six authorized chapters. Their SHA256 values, in prompt order,
  are `4b4263f0e693abbd3248d1c5ce0a425fd107dd180d1c1f908d27de62d5f572f9`,
  `17f6d154d06a14fc92a8175951ccf304eb7afa8f650af646e566cc0bbd461aa7`,
  `1f3d435e5f596d5d38b16acbc8f814bc4efd2c78533ae969a142dc8fd528553d`,
  `a7a30e45bf731ab2d880c39b5f46510365e3003715f245e704c6615182b37806`,
  `5d08ae08c3661b331ac54076962a3a02c206eb0075929ecdba0d237af46dfd67`,
  `ddb0c11aa0be2ff5394ee8a0cfdf906831b8d9ab500975b7172d8ef394eb0dbe`.
- Candidate debug CLI SHA256 is
  `9d0ec7e8ee63ef8b2d21dfeabb62342edd5a07bc9c8c4e19970094774c7a5b12`;
  the canonical release/bin CLI SHA256 is
  `ea052ca97e72776364da188c402dbe112e68e2937d4256fc2ef1eb5d49653afe`.
  Gate A sealed baseline e4 CLI SHA256 is
  `011761c8b12953b84c126c9a06538fc1bb0a12b065871b97e80a7ff7bdc2b557`.

## Proposed NC row evidence

| Row | Proposed evidence and limit |
| --- | --- |
| NC-01 — subject evidence | Gate A's private producer/owner/case proof and 17 focused observer regressions are now the final native diagnostic path. Targeted finalization controls retain old acceptance for direct eval, actual default destructuring writes, later local producer shadowing and inherited/prototype observation. Sealed e4 and final candidate were independently compared by CDC/root. Aliases, arbitrary values, tag collisions and zero-field subjects remain outside this proof. |
| NC-02 — full-family coverage | The canonical 17-position complete module remains accepted and prints `85`; its paired incomplete module produces 17 unique missing-`Empty` diagnostics, including the sibling even for fresh `Filled`. A proved wrong-owner arm has one primary error without a missing-case cascade; no unguarded rows, constrained payload rows and literal-true guarded rows remain incomplete. Existing wildcard/redundancy/warning policy is retained. |
| NC-03 — occurrence positions | Final analysis visits real classified executable match positions once, including nested/conditional/function/contract/class-value and expanded macro sites, retaining per-occurrence paths/spans. The canonical 17-site pair and separate direct-root/macro controls exercise position-specific behavior. Quote, pattern, annotation, bound-head and unretained raw-default spellings are not newly certified. Root-class field matches remain statically visited; their existing malformed field writer is a disclosed runtime boundary. |
| NC-04 — legacy compatibility | CDC replayed six frozen S23/S24 controls through sealed e4 and final release CLIs: 24 native compiles and 10 actual Deno executions, with matching compile categories, full JS and diagnostic-line multisets. Authentic warnings/suggestions remain; previously fixed false structural warnings remain absent; structural-only unmatched runtime failure remains. Root's separate final guard/package controls are attributed distinctly. This is independent replay, not a CC-authored second checker. |
| NC-05 — consumer routes | Ordinary check, ordinary/stripped compile, actual `run`, clean and warm build, and dist are exercised. The CC isolated route under `target/s25-cc-package-route/` used the sealed e4 CLI SHA above to seed both complete/partial workspaces, then the exact candidate debug CLI. Baseline build/dist both exit 0; candidate complete build/dist exit 0; candidate partial build/dist exit 1 at `unit/mod.lykn:3:3`, missing `Empty`. The partial warm JS is retained at SHA256 `0fe24506ca5c5bc738e20cdb5d14faa9d1985e9be2e2b8b771e2612b0314f62a`; candidate partial dist has zero files. Root separately verified the warm JS hash remained unchanged across candidate build and source SHA `c679d304999993ba2a7a41e1df1fb06b897068167006d3ef379abad8219d6166` was unchanged. No shared output tree was cleared. |
| NC-06 — migrations and canonical gate | Gate A's actual CLI census covered 265 source files and 928 compiler document units from 31 source Markdown and 376 Book Markdown files. Its recorded actual CLI partitions are 259/265 source accepted, docs 895 ordinary/continue success and 17 reject, and compile-fail annotated docs 2 success/14 reject. Final committed replay has 4 source and 6 document stage failures, all already rejected by CLI; projected new invalid callers are zero. The unmodified canonical `make check` passed at b58e10eb: 1,329 language tests, 267 CLI binary tests, 114 CLI library tests, 1,732 public/Lykn tests (80 steps), and 485 docs with 15 existing skips; 104 Lykn test files compiled. No migration was required. |
| NC-07 — learner delivery | All six scoped Book chapters were revised. The two full positive lisp modules compile/run in checked and stripped native modes (4/4); outputs are `filled 7` and three separate lines `7`, `17`, `17`. Three incomplete native examples reject under check, ordinary compile and stripped compile (9/9). The real six-file lisp fence gate passed 2/2 with zero skips; generated assertions are public compile-string assertions only. Actual configured HTML/EPUB build and archive inspection passed; final EPUB SHA256 is `b4814745329db621b696e80ccc2290e47512534186b066ee4bbeb6f5f3bcf270`. Root's AI in-app read covered six pages before the final link-only/prose delta; CDC inspected final rendered HTML/EPUB links. |
| NC-08 — independent closure | Exact source and Book commits are clean, scoped and locally committed with required trailers. CDC independently reran canonical `make check`, final pair/control suites and Book checks; root independently replayed package/run routes and read the Book. Detailed receipts and ownership attribution are in [CDC verification](cdc-verification.md). CDC still owns the final verdict, ledger/plan updates, row walk, bubble-up, retrospective and closing report. |

## Gate and boundary notes

CC's canonical `make check` initially had two real sandbox failures at the
loopback plugin test (`Deno.listen` permission denied, 266/267 CLI tests).
The unchanged command passed after justified escalation; no permission grant,
test, or recipe was weakened. Book rendering likewise preserved the initial
network/loopback sandbox failures and the successful escalated real-tool run.
The existing mermaid version warning and optional Mycelium path skip are
disclosed in [CDC verification](cdc-verification.md). The source commit's
message-only trailer correction is provenance, not a tree change.

The isolated route was first attempted with the baseline build command twice
from the complete workspace because of a work-directory selection mistake;
the partial baseline build and each intended route were then rerun from their
correct owned workspace before candidate results were read. This later
duplicate CC replay is supplementary; root's earlier independent warm replay
and CDC's acceptance remain separately attributed.

The proof is deliberately not a Boolean/open-type, arbitrary alias, imported
or nominal membership guarantee. Every guard remains partial. Raw parameter
defaults are not retained surface matches although their executable effects
are tracked. Root-class fields are statically checked but their current writer
can emit malformed JS; value-context class/class-expression fields work. The
public JS/Deno/browser compiler path has not gained native closed-family
diagnostics. No integration, push, hosted CI, human acceptance, edition or
release action is claimed.

The detailed chronology and actual commands are appended to
[CC execution](cc-execution.md); the Gate A census, interim observations and
independent control receipts remain in [Gate A result](gate-a-result.md) and
[CDC verification](cdc-verification.md). This is a proposed CC handoff only.
