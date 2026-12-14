# Structural warning scope evidence — 2026-12-14

## Fresh implementation-intake replay at7a5db687

Root found published release advanced through four Arc04 S09 commits only;
native analysis/emitter, consl, Makefile and AGENTS are unchanged from115.
CDC created clean dedicated source `/private/tmp/lykn-p03-a01-s24-source` at
exact7a5db68775731931c081119860bc5557715a4cdc and built a fresh native CLI
with actual `cargo +1.97.0 build --offline --bin lykn`, exit0 (11.71s).
The preserved baseline binary is `target/s24-baseline/lykn`, SHA-256
8cf4873056b7b40ac0c26ac334aa789c1238f0aad67b1b7e6664f32ac9d8a3ef.
Build log and generated originals remain under target/s24-baseline/.

Before production or test edits, CDC compiled all seven exact programs below
with this fresh binary:7/7 compile exit0. Real Deno2.9.6 ran all seven outputs:
structural-wildcard `other`, matching `7`, null `other`, prior wildcard `first`,
nested prior `fallback`, nested current `first` (all exit0); structural-only
throws `match: no matching pattern` at JS line14 (exit1). Warning sites and
unrelated Envelope warning are exactly the historical table below. The new
candidate's generated JS must compare with these fresh7a5 originals, not
silently reuse115 binaries. Historical115 results remain unchanged below.

Author: Sol6.1 High CDC. Scope-only real replay, not candidate implementation
or an independent acceptance claim for new software. Source/Book were not
edited, and no implementation contributor was dispatched this turn.

## Pins and substrate

- Native source: promoted release115eb9a4f0bc14f697a977c67bf594ec0d8e7d44,
  read in `.worktrees/0.6.x`. Its unrelated dirty i18n guide/example paths
  were preserved; analysis/emitter files used here are unchanged at that pin.
- Book: main26267637b77ca84429738314f0c92c231f564b3f, initially clean;
  complete `src/part2/chapter10/5-structural.md` and Book AGENTS read.
- Real native CLI: `/private/tmp/lykn-p03-a01-s23-source/bin/lykn`, built and
  independently validated at the same115eb9a4 source during
  [S23 verification](../../slice23-guard-aware-match-usefulness/cdc-verification.md).
  SHA-25673d13c44f436ed2422d05c6ef180974698e4c2a5343eb657a9a16425708082f6.
  Current release checker SHA-256 remains
  967611c3a83b063a44962b19cb2e439cb79567d26b5e44629ff46398b85764f9.
- Real Deno2.9.6: `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`.
  No package import, network service, mock or second implementation is used
  in these native compiler specimens. Native console is intentional here;
  the proposed ordinary Book lesson uses explicit real consl.
- All generated files are under `/private/tmp/lykn-s24-scope/target/`.
  New input programs are the five exact Lykn files under fixtures/; frozen
  originals remain in their prior Project11 home, without duplicate copies.

## Actual observations

Each listed source was passed to the actual native CLI's `compile INPUT -o
/private/tmp/lykn-s24-scope/target/NAME.js`. Every compile exited0. Each actual
generated output was run with the real command:

```text
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --no-config --no-remote --cached-only --no-npm --deny-net --no-prompt OUTPUT
```

| Source | Compile diagnostic | Runtime exit and exact stdout/diagnostic | Desired future Warning change |
| --- | --- | --- | --- |
| [Frozen structural-wildcard](../../../../project11-adt-research/arc01-adt-capability-audit/slice02-exhaustiveness-audit/artifacts/cc/fixtures/structural-wildcard.lykn) | 3:3 unreachable Warning | 0, `other\n` | Remove false fallback Warning |
| [Frozen structural-only](../../../../project11-adt-research/arc01-adt-capability-audit/slice02-exhaustiveness-audit/artifacts/cc/fixtures/structural-only.lykn) | None | 1, `match: no matching pattern`, JS line14 | No change to acceptance/runtime |
| [Matching key](fixtures/structural-matching.lykn) | 3:3 unreachable Warning | 0, `7\n` | Remove false fallback Warning |
| [Null input](fixtures/structural-null.lykn) | 3:3 unreachable Warning | 0, `other\n` | Remove false fallback Warning |
| [Prior unconditional wildcard](fixtures/wildcard-before-structural.lykn) | 3:3 unreachable Warning | 0, `first\n` | Retain genuine current-object Warning |
| [Nested structural prior, two fields](fixtures/nested-structural-prior.lykn) | 4:3 and5:3 unreachable Warnings; unused Envelope1:7 | 0, `fallback\n` | Remove both false reachability Warnings; preserve unrelated unused warning |
| [Nested structural current, unrestricted prior](fixtures/nested-structural-current.lykn) | 4:3 unreachable Warning; unused Envelope1:7 | 0, `first\n` | Retain genuine current-object Warning |

Denominator:7 distinct real programs,7 successful compiles,7 runtime
observations (6 successes and1 expected throw). Both frozen programs also ran
through actual native `check`, each exit0 with `ok (1 top-level expressions)`;
that command does not display these Warnings. One repeated structural-only
compile was run separately to retain its exit0 distinct from runtime exit1.
Root separately reproduced the two frozen outcomes on the promoted source.

No full make, Book fence, renderer, new public/staged/browser analyzer matrix
or negative compile gate was run this scope-only turn. Those are future
implementation acceptance, not inferred from source inspection or these results.

## Source-derived cause and bounded recommendation

At115eb9a4, `analysis/pattern.rs::deconstruct_pattern` preserves object keys
as Structural and constructor fields recursively. `analysis/maranget.rs`
lines62–67 treats a queried Structural through default_matrix; lines187–203
also admit prior Structural rows as defaults. `is_exhaustive` and
`find_uncovered` share that algorithm. A global default change would therefore
alter acceptance, including the intentionally retained structural-only case.

S23's `analysis/match_check.rs` prior matrix excludes guarded rows but admits
every unguarded structural pattern. Restrict only that reachability matrix's
admission, recursively detecting Structural inside constructor fields. Keep
current queries checked against actual unconditional non-structural coverage.
The two-field controls make root-only detection or blanket current-object
suppression distinguishable from the intended conservative behavior.

The emitter's `compile_pattern_node` in `emitter/forms.rs:5212` checks typeof
object, non-null, each property's presence with `in`, then extracts/tests
fields. Nothing in this scope changes that execution. Object matching does
not imply own-property-only matching, and null is not a matching object.
No new getter/effect semantics or owner/ABI inference is proposed.

## Planning and parallel ownership check

Canonical planning at36b956db and published5cb9ba18 have S23 but no S24.
An initial sandboxed `git ls-remote github refs/heads/planning` failed DNS;
the same read-only command under normal approval succeeded and returned exact
5cb9ba188c5c22ff98c855ed5b2417e150ec4172. No fetch, rebase, merge or remote
mutation occurred. The stale local github/planning pointer remains untouched.

Published Project03 Arc04 S09 is closed atb6903e12, per its complete slice plan
read at5cb9ba18. S10–S13 and Arc06 retain typed/nominal/ABI/imported owners;
S24 does not edit or republish those records. Concurrent Project09 untracked
UI evidence in canonical planning is preserved outside the exact commit list.

Root reports promotion CI passed (release all six jobs and Book build/deploy),
and owns that hosted readback:
[release run](https://github.com/lykn-lang/lykn/actions/runs/49381977303),
[Book run](https://github.com/cnbbooks/lykn/actions/runs/49382385151).
Those reports corroborate promoted prerequisites, not S24 implementation.
