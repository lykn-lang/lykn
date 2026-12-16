# Consl language promotion to release/0.6.x

Observed 2026-12-14 CST. Duncan authorized local release promotion and a
GitHub push after validation, then explicitly approved combining the divergent
histories and carrying all fourteen local-only release commits in the push.
Book is a separate repository and candidate. Arc08 Slice04 still requires
the actual Lykn htmx logging caller.

## Accepted source and verified release candidate

- Language component `aba8847831bc2bb230711e8a1414549263c335cf`,
  tree `2979d8a7257fe84d2ff4f72713de87f20cd962ac`, accepted by the distinct
  Luna reviewer under the Slice05 source-only verdict. The task worktree
  remained at that accepted commit.
- Original local `release/0.6.x` `904b13a5a8564793f2c248461407a534db5e0a64`
  was clean. Common base `fede5999b6b40bc4e35637e7edf95ae759445345`.
- Fresh GitHub `release/0.6.x`
  `1435a8065dedfec3105a372af7f638969e54e775` already held the newly advanced
  published upstream history, with green
  [GitHub CI](https://github.com/lykn-lang/lykn/actions/runs/49348910737).
- In the isolated clone at `/private/tmp/lykn-consl-release-github-baseline.kUTpFMvz/source`, all fourteen local
  commits were rebased onto the live GitHub tip, yielding
  `fec7d1582decd285d121d0d1199731f3cbd51bee`. The single textual conflict was
  a concurrent Rust test insertion; both sides' observer regressions survived.
- That new combined compiler required the `ScopePlan::ScopedLet` case in the
  native lexical-owner observer. Separate integration fix
  `3ecc070dcb141a35ddf290b1c7bd00162675eb61`, tree
  `daab1c9e5fabe7a3a19b473a7a033e0674ac406c`, retains the resolver's
  sequential initializer and local-body scopes and the outer sibling scope.
  Actual focused implementation gates passed (26 owner, 39 binding, 41
  resolver tests, format and diff check), as did independent Luna Rust review
  with the new and escaped-kernel-let test individually, six scoped-let
  tests, formatting and diff check. The reviewer identified let-pattern
  default closure observation as possible follow-up coverage without a
  demonstrated production loss. The initial scratch fix commit
  `e217668cd40d6df9729f7970e6326ff848b568f8` was amended only to make both
  coauthor trailers contiguous and parseable; its source tree is identical.
- Rebase of the accepted Consl stack onto that tested combined baseline
  dropped only the redundant example layout commit already replayed in the
  fourteen. It retained five Consl package/docs commits. The whole Consl
  delta's stable patch ID is
  `bcca7661e07dafc2606a2aaa9add9362be0b6c57`, identical to the delta between
  original local release and the accepted language candidate. All touched
  package, guide, skill, and example source bytes compared exactly. README
  additionally retains the six already published upstream plugin lines.
- Exact verified/pushed tip `7fb021a320762b9cfc7059081071ae29d6b7d015`,
  tree `d0bbd81ca2581805ab7e59bcb8faedde2d5334b5`. The range above the prior
  GitHub tip has zero merge commits. No CI workflow changed.

## Gate receipts and promotion

The combined baseline canonical `make check` exited 0 with 1,694 JS/Lykn
tests (76 steps), 484 documentation tests, and passing Rust suites. The exact
final release canonical `make check`, using Rust 1.97.0 and Deno 2.9.6, exited 0
with 1,711 JS/Lykn tests (76 steps), 485 documentation tests, and passing
Rust suites. The separate Lykn authoring skill fence check passed 12/12.
`lykn dist` succeeded and its real Consl module
`cabc519aaadb41d64d067c3b693023b433bf28971de6d0d51a90a3af48aa468f` compared
byte-identically to the staged module executed in Deno and the in-app browser.
The complete logs are retained in `/private/tmp/lykn-consl-release-github-baseline.kUTpFMvz`:
`combined-baseline-make-check.log`, `release-final-make-check.log`,
`release-final-skill.log`, and `release-final-dist.log`.

In the exact clean release checkout, root preserved recovery ref
`codex/consl-release-0.6.x-pre-integration` at the original `904b13a5`.
Root imported the verified branch, adopted the preserved rebased baseline
with explicit rebase from the prior tip, then used `git merge --ff-only`
to the final candidate. A standard non-force
`git push github refs/heads/release/0.6.x:refs/heads/release/0.6.x` exited 0.
A fresh GitHub remote-ref read and local verification both returned exactly
`7fb021a320762b9cfc7059081071ae29d6b7d015`; the release worktree is clean.
[Exact GitHub CI run](https://github.com/lykn-lang/lykn/actions/runs/49358274476)
was in progress immediately after push.
