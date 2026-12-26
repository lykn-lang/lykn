# S04 CDC verification — 2026-12-26

**Current verdict: ACCEPTED locally; SC-01–12 are independently closed.** This is the current
review of language `ab1706abdd3a8cd8ba32b1c606db06c8a06ba738` and Book
`bf316209b6f28d79e959cf0849319338074c300b`, on their dedicated task branches.
It does not authorize integration, release, publication, a public API or Arc02.

OpenAI Sol 6.1 High CDC independently reviewed and replayed Luna 6 High CC's
implementation. CDC authored guidance and verification tooling, not product
compiler/source repairs. Lead independently checked composition and owns Git,
full gates, history, committed citations, publishing/size and Book builds.
[CC's attestation](artifacts/cc-execution.md) is distinguished from this review.
[Lead composition](../artifacts/s04-composition.md) carries its own observations;
the [closing report](closing-report.md) walks the same twelve rows.

## Identity and source review

Source is `lang/.worktrees/p21-a01-callbacks` on `codex/p21-a01-callbacks`, from
accepted 6e5a5513. Book is `.worktrees/p21-a01-book` on `codex/p21-a01-book`, from
accepted 94d727e6. CDC checked clean task homes after the final commits. Lead's
linear candidate sequence is bc8d8538 → 154f9fca → ab1706ab; Book is bf316209.
The planning reference is the commit containing this report; no self-referential
commit placeholder is required.

| Identity | Independently checked SHA-256 |
| --- | --- |
| Optimized CLI copied from isolated lead export | 66cb5cf1fdf951e60843c5ccce263efb2f03e5f422abbd94646efd627fa6b05c |
| Source/embedded/staged expander | 4015f809b6be03652a9fd073bdfdf954ae1509354680a28a9059863a8ac3eb63 |
| Cumulative source patch from 6e5a5513 | a24dd7ae6e02fb6ae20d374f109b104a81022c4fd07fe80360b1a5ec3e5f8340 |
| Book patch from 94d727e6 | 5b307bdf13d62978426abf2ff42c4894e50f2f31f2a1640a871cdf14788b557f |
| Final saved lesson | c7ca7b9c6467369ec02677cede2499780fbb6a8411565dcdd26729011b947198 |
| Last one-file test delta from 154f9fca | 2fe100c418c442262f2cd546b3604661b9a713fa6d4319956209c13a11d6bb46 |

Reviewed all changed product hunks, final runnable source, generated checked and
stripped JS, affected Guide00/Guide06/skill and four Book chapter changes. Native
proof is in existing infer_expr callable paths; JS proof is in inferExpression's
resolved primitive block, mirrored to embedded delivery. No reader/type grammar,
emitter, package/API, import authority, effect system or general arithmetic change
landed. The new local pipe is source-defined and unexported; declaration/import
capability is unchanged, rather than a newly proven published helper API.

Native new operator gates are exact-callback-only. Both multiplier orders require
a parsed finite nonzero literal with magnitude ≤9007199254740991 and an existing
number fact. Equality is binary with matching proved number/string/boolean parts.
Operands are inferred in written order and normal effects invalidate facts.
Resolved lexical heads cannot borrow builtin proof. Uniform precise String/template
inference requires primitive number/string/boolean/bigint parts; the ordinary
template path and direct rigid-generic policy are retained. Native-only exact
unknown coercion acceptance is intentionally tightened, per lead decision.

## Independent execution and retention decision

CDC used separate ignored `target/p21-cdc/s04/{baseline,preview01,preview02,final,post05}`
directories, private cache/tmp and copied CLI/staged packages. All new generators,
observers, scorers and orchestration are Surface Lykn. No shared build/staging,
cache, product or Git writes were performed by CDC. Public/browser entrypoints
execute under Deno; this is compiler-entry testing, not browser UI automation.

| CDC population | Observed programs / routes | Result |
| --- | --- | --- |
| S04 core/context | 45 / 180 | 84 executions, 96 relevant static rejections |
| String/template operands and rigid boundary | 9 / 36 | 10 executions, 26 relevant static rejections |
| Retained S03 matrix | 42 / 168 | 60 executions, 100 relevant rejections, 8 explicit boundary rows |
| S03 scalar/effect extras and returned lesson | 8 / 32 | 24 executions, 8 relevant rejections |
| Final S04 saved/threading lessons | 2 / 8 | Complete exact stdout on all routes |
| Correction05 contextual Result controls | 8 / 32 | 12 executions, 20 relevant static rejections |

Combined: **114 programs, 456 route observations, 114 distinct native checks
observed; 198 executions, 250 relevant rejections, eight preserved boundary
observations, zero missing or discrepancies**. Of the sources, 112 carry contract
assertions and two are uncredited S03 boundaries. A syntax/runtime failure cannot
stand in for the required static diagnostic. Unsupported JS stripping is not
claimed. Do not add overlapping lead/CC observations as distinct source cases.

The pre05 final capture is retained at 154f9fca: correction05 changes only one
test file, not compiler, stage, lessons, guides or Book. CDC verified that exact
delta and independently ran the old file (4 pass / 1 fail, Expected function to
throw) and final committed copy (**5/5, no filters**). The new 32-route contextual
matrix proves actual +1/−1/×1 results 7/5/6 and preserves all five negatives,
including ×0. This is an approved arithmetic-contract update, not a concealed
compiler regression. The unchanged 424 routes remain applicable without a
mechanically repeated capture. Separate SCORE.md files document dependency-free
scoring and the distinction between scoring raw data and executing the product.

The generated helper is `value => second(first(value))`; the explicit closure
is `n => twice(addTwo(n))`. Actual source and outputs establish construction A,B
once, no stage execution then, f,g,f,g on two calls, 10/20 versus reversed 8/18,
changed intermediate true/false, nested/alias use, partial positions and 0/false,
fixed versus live reads, original error identity, receiver wrapper and array-map
use. The helper forwards one argument to each stage and inserts no receiver,
catch or await. The lesson's comparison rename preserves 8/5/100; dedicated
lexical shadow controls remain. Four real threading forms retain conditional
binding examples, observable data-last insertion and nil-only short circuit.

## Lead reproduction and final gates

Lead independently reports 115×4 original routes (196 executions, 208 rejections,
56 inspected), 15×4 temperature/endpoints (32/28), 26×4 operand controls (32/72),
52 changed teaching expectations, eight full lesson routes, and nine contextual
Result controls (16/20). Every scored group conforms. Its 2,112 pre-S03 records
retain only five swaps of already known complete unused-binding warning blocks;
the strict comparison preserves those differences. All 340 S03 comparisons match
exactly. Authorized native coercion shifts are disclosed separately, with ordinary
and rigid controls preserved; they are not called historical byte equality.

Book bf316209 passed project-context **551/551** fences, standalone **550/551**
with the unchanged chapter29 testing-import boundary, test-build **15/15**, HTML,
EPUB integrity and actual expected contents. Lead refreshed the filesystem
companion and passed 13 skill checks. These are attributed lead reproductions,
not CDC executions. Source documentation separately passed **502/502**, down one
redundant unbound ID25 excerpt while retaining its self-contained replacement.

The first full gate stopped at the lesson's intentional snapshot shadow; correction04
renamed only the comparison and matching expected label. The second ran all
**2,478 Rust tests** and reached **1,994 JS/Lykn passes plus 121 steps**, with
the one obsolete ×1 rejection failing. Correction05 fixes that sole assertion.
CC reports affected tests 5/5 and nearby 32/32. The repeated final canonical make
check at ab1706ab passed **2,478 Rust tests in 70 suites, none ignored or filtered;
1,995 language tests and 121 steps; 502 docs**. Committed citations passed
**66 documents / 601 historical citations**. Publishing tests passed **836 in
54 groups, 91 filtered by that gate's stated scope**. Pinned Deno **2.7.7** DD-37
is **116866 gzip bytes**, +157 from S03 and **6014 bytes below the unchanged
122880 cap**. Final CLI/expander identities are unchanged. All ten source paths
match an exact Git archive of the final commit.

The emitted threading declaration hash starts 77fedf8e and matches release and
stripped output. The local saved lesson has no emitted public declaration. The
existing generated_declarations_typecheck_real_discard_default_rest_and_pattern_inputs
consumer check passes. Lead's fresh filesystem sample and all 13 skill checks
pass; no new package/API or import surface is asserted.

Raw Deno lint flags the unchanged jsr import line; raw fmt flags both the old
and new contextual test layout. CC's additional lint run excluding the two import
rules is disclosed and not credited as a full product gate. No suppression or
config change landed. The repository's required gates remain binding.

## Archive and supplementary authority check

The [sealed composition packet](../artifacts/s04-composition.tar.gz) has SHA-256
**1db3d6fbbf7ee989b329a0d30bca3095e0ff4ed9468941e3f094bfb4fe233b9a**.
Lead verified a fresh extraction's **12 scorer outputs**: five lead logs and
seven independent JSON results, plus exact committed source/Book patches.

Two supplementary macro-overridden operator programs add **eight clean relevant
static rejections**, separate from the primary 456-route population. Replacing
`*` or `=` with a string-returning macro cannot borrow builtin numeric/boolean proof.
The first shared-process observer's two browser records were duplicate-definition
contamination after Public compilation; they remain explicitly uncredited. A fresh
browser-only process produced both proper callback-proof rejections. The packet's
override-check/SCORE.md and scorer require six clean original records plus those
two fresh records, zero failures, and preserve the two excluded rows. No product
edit or sixth correction occurred. No browser UI testing is claimed.

The fixed raw final/post05 receipts predate the final broad-gate receipt; their
pending-closure statements are historical capture status. This canonical record
supersedes that status without changing their raw observations or provenance.

## Corrections, evidence integrity and boundaries

Five preserved prompts account for five substantive corrections: callback-only
native scope; uniform precise text operands; discriminating threading/receiver
teaching; lesson lint; stale arithmetic test. Initial red/green and later failures
remain distinct. CC's intake/readback records required extents and recovered
truncation before dependent work. The live label finding preceded its durable
correction02 paragraph and is explicitly disclosed, not backdated as an issued
instruction. Reading receipts are attestation, not proof of comprehension.

CDC's baseline helper failures, diagnostic-matcher omissions and score-only
repairs are recorded without changing raw observations. The stale 9f3037f5 lesson
hash was verified as attempt11; actual formatted attempt12/initial commit was
607136a9, and correction04 produced final c7ca7b9c. A truncated CC Book per-file
hash was corrected with an explicit receipt note; actual Book patch/pin matched.
An empty first Git diff query after lead committed is not used as source proof.

The uncredited S03 mutable-alias fixture and scalar-projection gap stay explicit.
FXCT, THAR, LNUM/NUMI, GLCB, LBLR, OBST and BK29 retain their separate owners and
re-entry conditions in the discovery register. No whole-module replay, imported
proof, general coercion/refinement, holes, automatic currying or new public API
was smuggled into this slice. No broader fix is inferred from a teaching workaround.

## Bubble-up and readability disposition

S04 delivers the saved local rank-one scalar composition/partial-application
piece assigned by RF-04 and FP-03. The original local helper already worked;
the two narrow result-proof gaps and exact text wrapper issue are now addressed.
There is no need to add a helper builtin or package to demonstrate the capability.
The source comparison supports teaching the explicit closure first for a fixed
sequence and using the binary local helper when stages arrive independently or
nest. Immediate threading is for a current value. This is a concrete recommendation
for Duncan's readability/API review, not an implicit API decision.

Scope-as-specified versus delivered is accounted for in all twelve rows. Bounds
and separate discoveries remain explicit rather than silent drops. Lead owns
the higher-scale arc/project update and composition acceptance. All twelve ledger
rows are closed against the committed candidate, final gates and sealed replayable
evidence. No next work or release action is opened by this record. Lead retains
higher-scale composition and Duncan's API/readability decisions.
