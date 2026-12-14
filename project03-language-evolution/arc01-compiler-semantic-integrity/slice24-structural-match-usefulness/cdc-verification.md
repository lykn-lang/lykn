# CDC verification — conservative structural usefulness

Date: 2026-12-14. Operator-selected Sol6.1 High CDC, separate from Luna6 High
CC. Two-Contributor Workflow in Autonomous Mode. Current assignment is
`cc-prompt-iteration02.md`; initial and iteration01 remain preserved. The five
opening SU rows are the unchanged contract. Accepted locally after the canonical
CC report, row walk and exact scoped product readback; no promotion is implied.

## Candidate identity and independent review

Source worktree `/private/tmp/lykn-p03-a01-s24-source`, branch
`codex/p03-a01-s24-structural-usefulness`, exact commit
`4725ad292fa201ba3919df007c2ee4cc6af0b1a4`, tree
`5fb43bbed3dfe48f2cb9f8b9d36a4baa4d4b0d0d`, parent
`7a5db68775731931c081119860bc5557715a4cdc`.
Only `crates/lykn-lang/src/analysis/match_check.rs` changed. SHA-256:
`1a3129e492e6012abe79a2fc42455be9b5dc7f0a8cfde59da75778c817d31a13`.

Book worktree `/private/tmp/lykn-p03-a01-s24-book`, branch
`codex/p03-a01-s24-structural-book`, exact commit
`6461a26dfd4dca82125de40a8637c9a8397e626d`, tree
`0692fd7641c34c54d8dc30c08d477cecfd1d94f6`, parent
`26267637b77ca84429738314f0c92c231f564b3f`.
Only `src/part2/chapter10/5-structural.md` changed. SHA-256:
`5d71cf27fa4f4a0efe93a91ca55be860e7749fef45065295a6a022c36692c7fa`.
Both dedicated worktrees are clean, product diffs pass whitespace checks, and
actual commit messages have contiguous required trailers.

Root authorized message-only correction of unpublished source
`6bf5a08343d4aa9517c796fbc320337ebb17ba65` to4725ad2 and Book
`56d29084e911f6e5f821d505c7be3f628ba8cd91` to6461a26. CDC compared the
actual trees and parents before/after: identical. Original messages had a blank
line between required trailers, despite CC's earlier inaccurate claim. No
identity edit or product-tree repair was used. Earlier test evidence stays at
its actual hash; the full independent source gate was rerun at corrected4725ad2.

CDC read the actual prior-matrix loop, private predicate, surrounding checker,
shared Maranget consumers, full source patch and all new tests. Every current
row is checked before admission. Only an unguarded row with no structural
constraint at any depth enters guaranteed prior coverage. The private borrowed,
exhaustive enum match walks every constructor field. Exact current-clause
severity/message/suggestion/span is retained. This excludes the whole opaque
prior row conservatively; it does not promise object-to-object subsumption.
Shared default/exhaustiveness handling, emitter, registry, public compiler,
traversal and dependencies are unchanged.

## Chronology and retained findings

Fresh7a5 baseline was built with real Rust1.97.0 before candidate conclusions;
it includes the four independently accepted public Arc04 S09 commits since115.
The historical115 results are not relabelled as7a5. CDC's baseline replay and
[baseline record](artifacts/baseline.md) cover all seven programs. Sealed native
baseline CLI SHA-256:
`8cf4873056b7b40ac0c26ac334aa789c1238f0aad67b1b7e6664f32ac9d8a3ef`.

CC edited two tests and the predicate before finishing mandatory intake. The
real initial selected21 result was19passed/2failed against old production,
then21/21 green. CDC interrupted, issued iteration01 and required the complete
readback/source reassessment. Root explicitly allowed continuation with actual
chronology preserved, not synthetic retiming. The later expanded selection was
24 tests:22passed/2failed from wrong expected end columns and inclusion of an
unrelated unused-Envelope warning. Correct source spans and the reachability
filter restored24/24 without changing production behavior. Later-field coverage
and exact warning payload tests are present. CC's detailed read manifest and
failures remain in [execution](artifacts/cc-execution.md) and
[gate log](artifacts/gate-log.md).

Other failures are preserved: first formatting attempt required rustfmt; that
raw file was overwritten by CC's subsequent run and is unavailable, though its
tool observation is disclosed. The sandboxed full gate denied a real ephemeral
loopback listener (CLI261passed/1failed); unchanged approved retry passed.
The Book fence initially lacked pinned Deno on PATH; configured render first
failed its existing external badge fetch. Correct absolute tool paths and
ordinary approved access resolved those setup gates; no skips or replacements.
Iteration02 supplies the missing canonical CC closing report and corrects
message provenance. These are recorded defects in execution/evidence handling,
not silently successful initial attempts.

## Independent canonical source gate

After source ownership transferred, CDC ran the unchanged `make check` at
4725ad2, with normal escalation for real ephemeral loopback tests:

```text
PATH=/Users/oubiwann/.cargo/bin:/private/tmp/lykn-p09-s01-tools.ehSZ5Z:$PATH
DENO_DIR=/private/tmp/lykn-s24-cdc/target/deno
XDG_CACHE_HOME=/private/tmp/lykn-s24-cdc/target/xdg
LYKN_TEST_DENO=/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno
```

Absolute isolated caches contain copied actual npm and remote data from
`/private/tmp/lykn-11-deno`. Real Rust1.97.0/Deno2.9.6; no substitute substrate.
Exit0, all build, dependency/citation, Clippy, format, syntax, lint, fresh
artifact and test stages passed. Actual populations:

- Rust:53 result reports,2073 total passed,0failed/ignored/filtered; includes
  CLI262 and lykn-lang1305, with all24 match-check tests.
- JS/Lykn corpus:1730 passed,76steps,0failed.
- Source documentation:485 passed,0failed; not redundantly rerun separately.
- Citation gate:64documents,601 historical citations retained by existing census.

Complete byte-preserved [independent transcript](artifacts/cdc-make-check-4725ad2.log),
SHA-256 `149d42339225271c783957297507c2c054708c5729240f8ffea384818543bd38`.
The independent gate before trailer correction remains separately named under
CDC target and is not this transcript. Final release CLI SHA-256:
`be260a44fc8b49fd88757f852eda33f90d885fc5eaceb71de3d475b4718cdc2f`;
debug CLI:
`88e172990275b510167a5e6c0a80feeb075780d554fb6bced3972f5e87995d75`.

## Independent exact native controls

CDC independently invoked final `bin/lykn check` and `compile` against the
original frozen Project11 fixture paths and the five committed S24 fixtures.
Generated files stay under `/private/tmp/lykn-s24-cdc/target/`. All seven check
and compile commands exit0. `check` reports ok and does not display compile
warnings; warning fidelity is observed from `compile` itself.

| Program | Candidate compile diagnostics | Real Deno runtime |
| --- | --- | --- |
| structural-wildcard | no warning; false3:3 removed | exit0, `other` |
| structural-only | none; still accepted | exit1, `match: no matching pattern`, emitted line14 |
| structural-matching | no warning; false3:3 removed | exit0, `7` |
| structural-null | no warning; false3:3 removed | exit0, `other` |
| wildcard-before-structural | genuine3:3 unreachable plus original suggestion | exit0, `first` |
| nested-structural-prior | false4:3/5:3 removed; Envelope1:7 unused remains | exit0, `fallback` |
| nested-structural-current | genuine4:3 unreachable/suggestion and Envelope1:7 remain | exit0, `first` |

Each runtime used the real pinned Deno with `run --no-config --no-remote
--cached-only --no-npm --deny-net --no-prompt OUTPUT`. All seven complete JS
outputs compare byte-identical (`cmp` exit0) to the fresh7a5 baseline. CDC
manually read every complete output: property presence/null checks, extraction,
matched flag, subsequent field constraints and defensive unmatched throw remain.
This is six successful runtime values and one expected throw, not seven passes
that erase the negative witness.

Retained S23 controls: guard-fallback check/compile0, no unreachable warning,
three original unused warnings, runtime0 exact `fallback`; duplicate
check/compile0, genuine4:3 unreachable/suggestion and original unused warnings,
runtime0 exact `first`. Both complete accepted JS outputs compare identical to
fresh7a5. Guard-only check/compile1, exact2:1 non-exhaustive missing `(Filled _)`
and wildcard/variant suggestion; no output was executed. Complete accepted
control JS was also read manually.

Root separately replayed named irrefutable-binding-before-object and nested
prior controls on final debug SHA88e17299: original3:3 warning/suggestion and
`first { key: 7 }`, versus only Envelope1:7 unused and `fallback`; complete JS
in both cases matches7a5. Root evidence remains at
`/private/tmp/lykn-s24-root-review/target/`. This is attributed supplemental
review, not substituted for CDC's seven-program reproduction.

## Paired Book proof

CDC read the full final chapter, compared its four complete fences with source
`target/s24-book-inputs/` and the documented response substitutions. Separate
native compile of all seven exact modules exits0. With actual project.json
resolution and Deno `run --config /private/tmp/lykn-p03-a01-s24-source/project.json
--cached-only --deny-net --no-prompt OUTPUT`, matching prints7; missing-key/null
printother; complete nested module prints `[ "Ada", "Grace" ]`; genuine `_`-first
control warns5:3 with original suggestion then printsfirst. Structural-only
missing-key and null each compile0 and runtime1 with `match: no matching pattern`
at emitted line17. No adapted body, fake package or output instrumentation.
Actual local consl module SHA-256:
`cabc519aaadb41d64d067c3b693023b433bf28971de6d0d51a90a3af48aa468f`.

CDC also ran final `bin/lykn test --docs /private/tmp/lykn-p03-a01-s24-book/src/part2/chapter10/5-structural.md --fence lisp`
with the absolute environment above:1generated test file,4blocks,0skipped,
4passed/0failed. CDC read the whole generated test: each asserts only
`typeof lykn(source) === "string"` through the public compiler. It proves those
compile-string assertions; native runtime/diagnostic evidence is separate.
The existing imported-output doctest limitation remains owned by Project09
Arc08 S05, as linked in S23's verification; no tooling change is opened.

CC's unchanged configured mdBook build passed with original HTML+EPUB renderers
after the normal badge-fetch approval. Existing Mermaid0.5.0-vs-mdBook0.5.4
warning is retained. CDC independently inspected the generated EPUB chapter
`OEBPS/part2/chapter10/5-structural.html` in full: complete modules, pinned setup
link, substitution table, exact outputs, fallback-body distinction and current
checker limit are present. `unzip -tq target/s24-book/epub/Lykn.epub` exits0.
Root separately ran actual `make test-build
BOOK_TOOL_TARGET_DIR=/private/tmp/lykn-s24-root-review/target/book-tools` at6461a26:
exit0, fmt, locked Clippy -D warnings and all15 real EPUB protocol tests.
No Book mutation. No Calibre/PDF or separate EPUB visual review is claimed.

Root's actual in-app reading of
`http://127.0.0.1:38124/part2/chapter10/5-structural.html` passed on exact
chapter SHA5d71cf27: heading/layout, previous Guards/next match-expression
navigation, pinned7a5 consl setup link,7/other/other table, nested array,
genuine warning/first, inline throw body and structural-only unmatched error.
This is agent reader evidence, distinct from designated human/edition acceptance.

## Final row walk and bubble-up

Five opening rows, five CC report rows and five ledger rows match. SU-01…05
are done with reproduced evidence: false-warning removal/recursive detection;
exact genuine diagnostic retention; unchanged acceptance/runtime/JS; paired
truthful lesson; full independent gates and exact scoped state. No row is
weakened, silently dropped or deferred into success. Current iteration02 is
reviewed as evidence-only; all three prompts retain their issued contracts.

The delivered capability is exactly Arc01's native warning component and Book
chapter10 §5, locally committed only. Broader coverage is not inferred. The
conservative exclusion can lose structural-to-structural redundancy precision;
that is the approved limit, not an undocumented implementation omission.
Structural-only still compiles and can throw, so Project11 explicit open-value
fallback enforcement, traversal/public parity, Boolean/payload-domain policy,
ABI and migration remain held under existing owners. Arc01 CI-04/05 and
Project03/11 parent rows remain open; edition and human gates remain separate.

The arc needs a status/ownership update, not a new structural roadmap choice.
Parent plans/ledgers and implementation-sequence are updated in this close to
record the warning pair as locally delivered. Source/Book integration, push,
hosted CI, next slice and library trial are not authorized or performed.
Concurrent Project09 planning and canonical release i18n work are preserved.
Supporting inventory is baseline.md, five exact Lykn fixtures, cc-execution.md,
gate-log.md and the independent raw Make transcript (nine files); first-class
plans, prompts and close/review/retrospective records are excluded.
CDC read the complete current CC closing report and its final iteration02
updates, including honest old/new message provenance, all five proposed rows,
attributed final independent gate and nine-file inventory. No unresolved repair
remains. Parent updates are status/handoff changes only, preserving prior
observations rather than rewriting them. The planning close commit is the
commit introducing this final record; its self-hash is reported in the handoff.
[CDC retrospective](cdc-retrospective.md) records the execution lessons.

Planning staging check: `git diff --cached --check` exits2 solely for the
byte-preserved raw independent Make transcript's final blank line at EOF,
line6703. No other staged whitespace issue is reported; both product diffs
pass. The execution transcript is preserved rather than edited to hide this
formatting observation.
