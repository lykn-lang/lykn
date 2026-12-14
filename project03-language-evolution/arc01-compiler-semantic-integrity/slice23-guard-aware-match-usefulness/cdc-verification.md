# CDC verification — guard-aware native usefulness

Reviewer: distinct Operator-selected Sol6.1 High CDC context; implementation
by Luna6 High CC. Two-Contributor Workflow in Autonomous Mode. This record
does not attribute the implementer's evidence to the reviewer.

## In-progress review, 2026-12-14

Current assignment is `cc-prompt-iteration02.md`; initial and iteration01 are
preserved. Four opening rows, GU-01…04, remain the contract. No final slice
acceptance yet: full canonical source gate and paired Book proof are pending.

Reviewed source state: dedicated task at HEAD
`7fb021a320762b9cfc7059081071ae29d6b7d015` plus the sole allowlisted checker
delta. SHA-256 `match_check.rs`:
`967611c3a83b063a44962b19cb2e439cb79567d26b5e44629ff46398b85764f9`.
Candidate debug CLI SHA-256:
`5eacadd516ba8e608f7ed990bfe1c552d91ba536784c66808eedcb08171f67fa`.
The reviewer read the actual production loop, complete original checker/test
context and new tests. The matrix now contains only earlier unguarded rows;
every current row is checked before conditional append. Diagnostic payload and
clause index remain unchanged. No API, runtime lowering, registry, public
analyzer, dependency or grammar delta was found.

### Independent native replay

Reviewer invoked actual candidate `target/debug/lykn compile FIXTURE -o OUTPUT`
on the five original Project11 fixture paths (unchanged bytes), writing only
`/private/tmp/lykn-s23-cdc/target/`. No helper/second implementation or fake
substrate was authored. Real Deno2.9.6 ran accepted outputs with
`run --no-config --no-remote --cached-only --no-npm --deny-net --no-prompt`.

| Fixture | Candidate native compile | Independent runtime |
| --- | --- | --- |
| guard-fallback | exit0; no unreachable warning, three original unused-binding warnings remain | exit0, exact `fallback\n` |
| duplicate | exit0; original 4:3 unreachable warning/suggestion and unused warnings remain | exit0, exact `first\n` |
| guard-only | exit1; 2:1 non-exhaustive missing `(Filled _)`, original suggestion | not run; no accepted output |
| structural-wildcard | exit0; original 3:3 unreachable warning remains | exit0, exact `other\n` |
| structural-only | exit0; no diagnostics | exit1; `match: no matching pattern`, output line14 |

The reviewer manually read complete generated guard-fallback and duplicate JS:
subject evaluated once, matched flag/conditional guard and fallback preserved;
unguarded first arm still prevents duplicate runtime. This is 5 compile
observations and all4 accepted-output runtime observations, not public parity
or structural correctness acceptance. Earlier reviewer baseline invocations of
the frozen old CLI reproduced false4:3 for guard-fallback, genuine4:3 duplicate,
and guard-only missing Filled. `check` on the successful controls prints ok
without displaying warnings, so compile diagnostics are not inferred from it.

### Book and source-gate findings retained

Early Book draft put the positive match inside a bind, a known held native
traversal position. Iteration01 moves it to the directly checked boundary and
teaches prior-unguarded/current-guarded subsumption. This was a draft correction,
not a source algorithm failure. Initial author guidance should have named the
exact top-level placement rather than relying on the general native-scope limit.

CC then surfaced real docs eval/import failures with nearby text output fences.
Reviewer inspected source doctest.rs expected-output detection and indirect eval.
Root resolved iteration02: preserve explicit consl imports; readable observed
output in prose/blockquote; actual native package assertions prove output while
the unchanged lisp fence gate supplies compile-string checks only. Existing
owner is [Project09](../../../project09-htmx-port/project-plan.md). Its local
planning commit `bbe9a4e907cd653175d9088fd54027894e4c6025` retains the record at
`project09-htmx-port/arc08-consl/slice05-docs-and-examples/closing-report.md`,
lines 62–66, and its reproduction record, line 71. No tooling repair, exclusion
or dependency is opened.

Initial canonical make attempt exited2 at macro syntax checking with empty
Deno subprocess response; prior dependency/citation/release/Clippy/format stages
passed. CC's DENO_DIR/XDG roots were relative. Source expander/deno.rs changes
child cwd to the materialized compiler, making those relative cache roots a
credible setup cause. Root independently ran the unchanged candidate direct
check and exact first Make syntax pipeline (21 files) successfully with absolute
complete cache roots. Neither a particular missing file nor compiler defect is
claimed. Preserve initial failure and complete absolute-root retry; source
acceptance still requires the full canonical gate.

## Completed independent gates at committed candidates

Source: `115eb9a4f0bc14f697a977c67bf594ec0d8e7d44`, branch
`codex/p03-a01-s23-guard-usefulness`, clean; only match_check.rs changed.
Its checker SHA remains exactly the reviewed `967611c3…` above. The early
independent fixture observations therefore apply to this committed tree; no
source input or contract changed. Both required contiguous trailers are present.
Release/0.6.x remains `7fb021a3`; this candidate is task-only, not integrated.

Book: `28643306cee56cd3151fd4149928359ecc6abdbf`, branch
`codex/p03-a01-s23-guard-book`, clean; only chapter10/4-guards.md changed.
SHA-256: `830bef4bef2eda400f4759856f2e2b7e9b20514f12198a48ac3d9e7fdfd1092f`.
Reviewer read the complete final chapter and diff against c76ab71. Required
trailers and Book diff whitespace check pass. No source or Book promotion/push.

### Full source gate reproduced

After CC explicitly handed source ownership back, reviewer ran unchanged
`make check` at source commit115eb9a4 with approved escalation for the real
ephemeral loopback tests. Environment:

```text
PATH=/Users/oubiwann/.cargo/bin:/private/tmp/lykn-p09-s01-tools.ehSZ5Z:$PATH
DENO_DIR=/private/tmp/lykn-s23-cdc/target/deno
XDG_CACHE_HOME=/private/tmp/lykn-s23-cdc/target/xdg
LYKN_TEST_DENO=/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno
```

The isolated Deno cache was populated by direct copies of actual npm and remote
cache directories from `/private/tmp/lykn-11-deno`; no source/tool modifications.
Rust1.97.0 and Deno2.9.6. Exit0; all dependency/citation/build/Clippy/format/
syntax/lint/fresh-artifact/test stages pass. Complete independent raw output:
[gate log](artifacts/cdc-make-check-115eb9a4.log). The full capture supports
the actual selected populations rather than extrapolating from focused tests:

- Rust:53 result reports,2068 passed total,0 failed/ignored/filtered; includes
  CLI262/262 and lykn-lang1300/1300 with all three new regressions.
- Full JS/Lykn corpus:1711 passed with76 steps,0 failed.
- Source documentation:485 passed,0 failed.
- Cited paths:64 documents,601 historical citations retained by existing census.

Reviewer additionally ran native `bin/lykn check` on each of the five frozen
audit fixtures after this gate:4 successes and guard-only rejection at2:1,
missing Filled, matching compile outcomes. Earlier compile/runtime and manual
JS review remain applicable. Reviewer also independently compiled frozen old
guard-fallback/duplicate outputs and `cmp` against current generated JS: both
exit0. This is analysis-only preservation, not a new runtime implementation.

### Exact Book fences and real local package reproduced

The three complete current source fences were compared in full with the actual
native inputs at source `target/cc-evidence/guards-positive.lykn`,
`guards-only-negative.lykn`, and `guards-duplicate.lykn`; they match the Book
programs without adapted bodies. Generated output was written only under
reviewer-owned `/private/tmp/lykn-s23-cdc/target/`.

Reviewer commands, source cwd `/private/tmp/lykn-p03-a01-s23-source`:

```text
bin/lykn compile target/cc-evidence/guards-positive.lykn -o /private/tmp/lykn-s23-cdc/target/book-positive.js
bin/lykn compile target/cc-evidence/guards-duplicate.lykn -o /private/tmp/lykn-s23-cdc/target/book-duplicate.js
bin/lykn compile target/cc-evidence/guards-only-negative.lykn -o /private/tmp/lykn-s23-cdc/target/book-negative.js
bin/lykn check target/cc-evidence/guards-only-negative.lykn
```

Positive compile exit0 with no unreachable warning (existing unused Lunch
warning3:7 remains). Apple compile exit0, exact10:3 Warning and original
suggestion (unused Fruit warning3:7 also remains). Negative compile/check both
exit1 with6:1 non-exhaustive missing `(Filled _)` and original wildcard/variant
suggestion. Warning fidelity outside this slice was not suppressed.

For each accepted output, reviewer ran real Deno2.9.6 using:

```text
DENO_DIR=/private/tmp/lykn-s23-cdc/target/deno /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --config /private/tmp/lykn-p03-a01-s23-source/project.json --cached-only --deny-net --no-prompt OUTPUT
```

Both exit0: `book-positive.js` prints exact `fallback for tomato\n`;
`book-duplicate.js` prints exact `first gala\n`. The real project map at
project.json:13 resolves @lykn/consl to target/lykn/build/consl/mod.js,
SHA-256 `cabc519aaadb41d64d067c3b693023b433bf28971de6d0d51a90a3af48aa468f`.
Reviewer inspected that complete module: it has no transitive imports.
Native release CLI SHA-256:
`73d13c44f436ed2422d05c6ef180974698e4c2a5343eb657a9a16425708082f6`.
No implicit runtime grants or package substitutes were used.

The exact authored Lunch input was also compiled with the original pinned CLI:
old10:3 unreachable warning is present; `cmp` of old/current complete output
returns0. Thus the Book's example actually crosses the corrected native
analysis boundary without changing generated/runtime behavior.

With the same absolute environment listed for the full source gate, reviewer ran:

```text
bin/lykn test --docs /private/tmp/lykn-p03-a01-s23-book/src/part2/chapter10/4-guards.md --fence lisp
```

Exit0,1 generated test file,3 blocks,0 skipped,3 passed/0 failed. Reviewer read
the complete generated test module: all three assert only
`typeof lykn(source) === "string"`, including the native negative. This is
explicitly compile-string evidence; native output/diagnostics above supply
the separate real behavior proof. No output assertion was silently suppressed.

### Rendered reading and configured outputs

Root's separate actual in-app browser observation of
`http://127.0.0.1:38123/part2/chapter10/4-guards.html` confirmed heading,
pinned local-package setup link, Lunch fallback result, native Filled error,
Apple10:3 warning and first gala output. Three distinct examples and explanatory
text render cleanly. This is an attributed agent reader observation, not the
project's designated human/edition-wide acceptance.

CC's unchanged configured mdBook build passes after normal approval escalation
for its existing external badge fetch; original PATH/DNS failures and Mermaid
0.5.0-versus0.5.4 warning remain in the CC record. Reviewer independently
inspected built HTML existence and the actual EPUB guard chapter at
`OEBPS/part2/chapter10/4-guards.html`, including source/output/link accuracy;
`unzip -tq target/cc-book-build/epub/Lykn.epub` exits0. HTML readability is
independently observed; no separate EPUB visual or whole-book audit is claimed.

## Final verdict and bubble-up check

Accepted locally at source115eb9a4 and Book28643306. Four opening rows and
four closing-report rows match; GU-01…04 are all done with reproduced evidence.
No row was weakened, silently dropped or deferred into an apparent success.
CC's canonical report is now at the slice root with correct artifact links;
its initial wrong-home metadata was corrected before acceptance. The three
supporting artifacts are cc-execution.md, gate-log.md and the independent
make log; issued prompts and close/review/retrospective remain first-class.

The source correction and paired Book lesson deliver exactly this slice's
piece of Arc01: prior guarded rows cease to establish guaranteed reachability
coverage; current guarded rows remain checked. Existing runtime/error behavior
is retained. The Book formatting disposition and supported-native position
correction are recorded in two preserved refinement prompts; actual source
behavior and acceptance criteria were not expanded or softened.

Arc-plan status and the Project03/11 handoff must record this guard component
as task-only accepted while preserving structural usefulness/open fallback and
broader traversal/public/domain obligations. Those updates are included in
the planning close. CI-04/05, Project11 research/synthesis/library decisions,
Book edition and designated human gates remain open. No structural roadmap
choice or new source slice is authorized by this close. Source release remains
7fb021a3; Book main was not promoted. Parent acceptance is not inferred from
this bounded child. [CDC retrospective](cdc-retrospective.md) is complete.

Planning staging check: `git diff --cached --check` exits2 solely for the
independent raw make transcript's original final blank line at EOF (line6679).
It is byte-preserved as execution evidence; no other staged whitespace issue
was reported. This is not a source gate failure or a rewritten successful log.
