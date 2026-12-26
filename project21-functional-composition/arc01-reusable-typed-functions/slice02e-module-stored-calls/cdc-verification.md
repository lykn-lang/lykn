# S02e independent verification — accepted at 72d9a31c

Sol 6.1 High CDC independently reviews Luna 6 High CC. **All four S02e rows are
accepted at `72d9a31c11f9f20fe49f2b92927ad72bfa254110`.** Final independent
execution, source review and committed/full/composition receipts agree. Earlier
failed freezes below remain historical failures. Final assignment is
[iteration06](cc-prompt-iteration06.md), substantive correction 4. No source
repair was implemented by CDC. Higher-scale recording and Operator gates remain
with lead and Duncan.

## First frozen candidate and ownership

Reviewed task `lang/.worktrees/p21-a01-callbacks` on callbacks branch, baseline
`48c6660eb73dc6b3134e1c3124115dc7ea485945` plus dirty patch
`ce5d5492ed1aad4864148d4122303c24bc4dac91f80924db1c28209fc42a7371`.
The four changed paths are native analysis, public expander, generated embedded
expander and `test/forms/parametric-callables.test.js`.

| Independently checked component | SHA-256 |
| --- | --- |
| Native analysis | `91e78b835dd89637f64df37e3c58cefc3d2050679478b2ae9ad5a585fc2a1900` |
| Public, embedded and staged expander | `f93e8fd861df3fd2136d8b99abc0e209d3db8541b9f894bcb7d1a83d3caa8198` |
| Product JS test | `d028f056179e2ae6b53fa40b1e4f2f7b1bfc06b34cfb9c76486e1fbccd387832` |
| Fresh task CLI | `677ea1ead53dab6dea19b9830b94ec52c054f4e5dfbd00bd2bf16936d71826eb` |

CC stopped all task Cargo/staging/replay sessions at freeze. CDC copied CLI and
whole stage to private ignored `target/p21-cdc/s02e`, checked these digests and
returned shared build ownership to lead before private execution. CDC made no
source edit, Git mutation, Cargo invocation or shared build. Lead later reopened
that window for correction 3; CC owns it until a new freeze. The copies above
remain immutable first-freeze inputs.

## Fresh independent first-freeze results

All following logs, Surface helpers, configs, inputs and outputs live under
private `target/p21-cdc/s02e`, pending lead's durable close archive. Input copies
match frozen lead populations. Own absolute XDG/DENO_DIR and private copied
stage/CLI prevent shared builds and cache writes. Deno is 2.9.6 on aarch64 macOS.
All new processing/orchestration is Surface Lykn; executed helper JS is generated.

| Population | Actual CDC result | Raw evidence |
| --- | --- | --- |
| Original 25, paired contrast 40, ordered/effect 15 sources | **320 route rows, 80 distinct native checks: 134 executions, 184 intended rejections, 2 retained grouped-scalar JS limitations, zero failures.** Original 25 are 20/80 and check 5 accepts/20 rejects. | `data/{baseline,contrast,ordered}/observations.json`, logs, `score.lykn`, `score.json`, `score.log` |
| Admission/quote/diagnostic preservation | **48/48 expectations, 12 unique checks.** Native diagnostic text/order is compared after path normalization; only the legitimate distinct new in-order 2:35 arity error is allowed after original 2:28 first error. | `data/admission/observations.json`, `admission.log`, `score-admission.lykn`, empty `admission-score.json` |
| Normal argument proof/fn-shadow pairs | **56/56 route expectations, 14 unique checks: 40 execute 42, 16 math/contextual-conflict rejections.** | `data/shapes/observations.json`, `shapes.log`, reused `score-shapes.lykn`, `shapes-score.log` |
| LS-06 teaching | **68/68 assertions**, four routes, original output/final eval array and bounded generic/input/result/Any/capture/TDZ controls. | existing relocated `observe-teaching.lykn`, `teaching/teaching.json`, empty failures JSON, `teaching.log` |
| Five existing focused JS files | **67 passed, zero failed/filtered/ignored**, private staged imports; parity subprocess uses copied candidate and own TMPDIR. | `focused.log`, copied forms tests and expander binding-walker-parity test |
| Guide/Book/skill teaching impact | **59/59 fences, zero skipped**: Guide 41, Book closures 2, Book values 3, skill 13 in its existing FS/named-options fixture layout. | `docs.log`, `skill.log` |
| Match clause/payload follow-up | **FAILED: 34 valid, 24 intended rejections, 14 misses /72**, unchanged scorer, 18 sources/checks. | `data/match/observations.json`, `match-first-freeze.log`, `score-match.lykn`, `match-score-first-freeze.log` (exit 1) |

Check results repeated in four rows are counted once per source. Populations
overlap and are not summed. The original lesson consumer overlaps the focused
67 and teaching assertions. Lead full Rust, whole Book, size and 1,560 records
are separate execution; CC's 84 native focused tests remain doer attestation.

## Failed lexical review and correction 3

Full frozen-source review found native use-only Match clears only `facts`,
not finite/provenance metadata, and erases already-proved payloads. JS has no
Match-pattern environment in its new walker. CDC sent concrete probes to lead;
lead reproduced failures and authorized consolidated correction 3. CDC then
independently reran all eighteen unchanged match/payload sources on private
first-freeze bytes, confirming exactly fourteen misses:

- Public/browser accept skipped direct, alias and guard invalid calls using an
  outer same-named number; selected guard-false also compiles and throws.
- Public/browser falsely reject skipped callee shadow.
- All four routes falsely reject skipped proved-number payload-positive.

Correction 3 must restore complete pattern lexical metadata, scope guard/body
before use, isolate clauses and skipped effects, and reuse existing proved
payload projection. Unknown subjects remain unproved; no general inference or
match admission policy is authorized. Native finite-capture risk remains a
named bounded callback-shaped check, not an asserted reproduced defect from
the unproved arithmetic control. Existing successful matrices cannot establish
MC-03 in the face of these failures.

## Independently reviewed historical quote delta

Lead's first-freeze historical comparison reports 1,556 unchanged and four
differences for `edges/quoted.lykn`:

```lisp
(bind (:function (:number) :number) step (fn (:number n) (+ n 2)))
(bind note (quote (step "tea"))) (console:log (step 40))
```

CDC read the exact source and compared private prior accepted CLI/stage with
frozen candidate: **8/8 before/after expectations met** (`quote-observe.lykn`,
`quote.json`, `quote.log`). Native check and both native compile modes move
1→0, correctly treating quoted call text as non-use. Old/new Public/browser
emitted JS is byte-identical; their report changes carry native check only.
All emitted programs still reach existing `ReferenceError: quote is not defined`.
This is an acceptable reviewed non-use/compilation delta, **not successful
runtime or an emitter repair**. Its applicability must be rechecked on new bytes.

## Preserved review history and reviewer attempts

Preview `92eecf5e` enrolled unrelated generic/owner/value checks and changed
host order despite intended matrices passing: substantive correction 1,
[iteration02](cc-prompt-iteration02.md). Narrowed preview `19908bcb` hand-rolled
argument proof and failed ten JS shapes: substantive correction 2. Its
[iteration03](cc-prompt-iteration03.md) was issued anticipatorily as a supplement;
original wording is preserved while plan/ledger count the reproduced regression.
First freeze's newly reproduced match failures now require correction 3.

CDC's first scorer compilation failed on parenthesized method receivers;
`score-compile-initial.log` retains it, followed by corrected Surface receivers.
Loop-capture unused-binding warnings are retained, not suppressed. They are
tooling attempts, not product repair rounds. A helper compile DENO_DIR typo
named a nonexistent sibling; non-macro compilation created no such directory.

First focused wrapper attempt failed `--allow-all conflicts with --allow-read`
because the existing wrapper supplies broad permission while CDC added narrow
grants (`focused-wrapper-conflict.log`). Direct Deno on the same five tests,
private project map, cached-only dependencies, narrow read/write/LYKN_BIN/run
and own TMPDIR then passed 67/67. No broader grant was added to make it pass.
Missing-path reads are retained in tool history and are no behavior evidence.

No final disposition, close, S03 or release authorization follows from this
record. Distinct first-freeze evidence remains pinned; new candidate execution
must be recorded separately after correction 3 returns its build window.

## Correction-3 freeze and inline hold

Second freeze patch `c5e4716bef39b03d2443aca182f83220ff5c36d1ae1ee043ee812a89f756ed52`
had native `c73484eeb4fe4cab5dbc4c9262f76773d42ee0b1817fa1ded8d051cf22dc1892`,
raw/embedded/staged expander
`01565fa26196c17f61f2792f46986d291cd500780ba7dd16c80ccdc98fde83e1`,
and tests `e24d39caca8e89f6fe48c0666845c1331b00e382c1bd8dcc603dfdc207b6ebf6`.
CDC copied and checked those bytes. CC disclosed its CLI build preceded final
rustfmt and native test-only edits, so CDC held final execution for a lead
rebuild, retaining preliminary copies separately as `review3/preformat-*`.
Lead rebuilt CLI `2bb743be051c3226fdc349751fe92ec4ff5de58c3a3f870555f0713bf31e6289`,
then its full gate failed a new Rust test's formatting. No CDC final acceptance
was issued on that build.

Frozen-source review found JS subject lookup used the narrow exact-use walker
instead of existing full constructor subject inference. CDC proposed the known
inline numeric payload counterpart; lead confirmed all four skipped routes
falsely reject while selected prints 42 and release preserves both. Lead
authorized correction 4, existing full subject inference on scratch facts,
paired string rejections and existing controls only. Inputs/candidate are
retained in lead `target/p21-lead/s02e/inline-hold`; no unrelated expansion.
All rows remain open. CC again owns the reopened task build window until the
next freeze, with formatting before final-source build/staging explicitly
required. Later successful candidate results will be a new dated section;
earlier results and failed review history remain unchanged.

## Final correction-4 independent run — 2026-12-26 UTC

Final dirty patch on the same baseline is
`a6b0486fe28f5bce54d700ff50f448e6e667820333d3923e8e2ffadec78b4e23`.
Only the four expected paths change. CC passed final format checking before
refresh/build/stage and made no subsequent product edits. All commands stopped
at freeze; lead received the task build window. CDC copied immutable final
inputs into `target/p21-cdc/s02e/review3` (prepared during correction 3, first
executed for this final candidate). Preliminary correction-3 copies are retained
as `preformat-*`, not relabelled as final execution.

| Final input | Independently verified SHA-256 |
| --- | --- |
| Native source | `ef715b2a306ef3d04df6062c4e9ba4ad316d2a591c4c45ebd9637a405e726b41` |
| Public/embedded/staged expander | `8bce5b7fc700b8c02d6fb8b66b82040508a8cfc5aabb67b3f4874bd3eb6e4fb3` |
| JS test | `016de65457f3bbb395fc08a8e344798b0a2ce76ef97b7c977bb80dc1aaff3654` |
| Final-source CLI | `343a699ae724a54fdd29ead7cc5c732761fbdb785487068f55b2663bc6e4a67a` |

All following commands exited zero. Each observer uses private final CLI/stage,
own XDG/cache/TMPDIR, cached-only dependencies and narrow permissions. Check
records are counted once per source. Failed earlier candidate data stays in
the parent scratch directory; final results are the separate `review3/` files.

| Final population | Reproduced outcome | `review3/` evidence |
| --- | --- | --- |
| Original/contrast/ordered | 320 routes/80 checks: 134 executions, 184 required rejections, 2 separately retained grouped-scalar JS limitations, zero failures | `score.log`, `score.json`, data JSON and logs |
| Admission and diagnostic preservation | 48/12, all preserved with only the approved distinct in-order diagnostic addition | `admission-score.log`, empty failure JSON |
| Normal argument proof/fn-shadow | 56/14: 40 executions and 16 relevant rejections | `shapes-score.log` |
| Match/payload | 72/18: 40 executions and 32 relevant rejections | `match-score.log` |
| General guard wrappers | 32/8: 8 executions and 24 relevant rejections | `guards-score.log` |
| Minimal inline number/string pairs | 16/4: 8 executions and 8 relevant rejections | `inline-score.log`, `data/inline-pairs/observations.json` |
| Supplemental inline prelude pair | 8/2: 8 executions | same score, `data/inline/observations.json` |
| Existing scope controls | 32/8: 4 executions and 28 relevant rejections; use supplied corrected v2 predicate, no new arithmetic inference | `scope-score.log` |
| Teaching contract | 68/68 assertions, including actual JSON/final array on four routes | `teaching.log`, JSON, empty failure JSON |
| Reviewed quote delta | 8/8 old/new expectations; JS emitted bytes unchanged and existing runtime ReferenceError explicitly retained | `quote.log`, `quote.json` |
| Focused existing tests | 70 passed, zero failed/filtered/ignored across five files, parity uses private final CLI | `focused.log` |
| Teaching fences | 59/59, zero skipped: 46 Guide/Book +13 skill in its existing fixture context | `docs.log`, `skill.log` |

The required route populations are **544 observations/136 distinct native
checks**, plus the separately reported prelude and scope controls. They are
not all runtime successes: required rejections and the two known JS limitations
retain their distinct meanings. Teaching/focused/fence populations overlap.

CDC inspected the complete final four-file diff and normal subject inference/
scratch restoration. Current match handling uses existing subject proof and
pattern projection/binders, resets complete lexical provenance, scopes guards
and clauses, and retains normal argument inference. JS guard-local tracking
replaces the temporary wrapper whitelist; native speculative state restores
flow plus non-flow proof catalogs/assertion markers. There is no end-fact
module replay, new generic/owner enrollment, emitter repair or extra product
path. Four substantive corrections are retained, not hidden as tool retries.
No further blocking finding was found within the authorized bounded scope.

Lead's same-candidate identity and 26-group comparison were read directly:
`target/p21-lead/s02e/candidate/{identities,compared.log,delta.log}` identify the
same CLI/expander, **1,556 unchanged plus four reviewed quote report differences
among 1,560 records**, no unexpected difference. These are reconciled lead
execution, not CDC's own 1,560 run. Fresh CDC quote replay confirms applicability
of the earlier delta assessment to final bytes. Remaining full/size/citation/
committed-pin receipts and explicit cumulative S02 disposition follow after
lead supplies them; no final slice close is implied by this candidate verdict.

## Committed gates and final row walk

Lead supplied the remaining gates. CDC independently queried clean callbacks
HEAD at `72d9a31c11f9f20fe49f2b92927ad72bfa254110`, inspected its exact four-file
commit and compared `git show --format= --binary` output with the tested patch:
`cmp` exits 0; both SHA-256 values are a6b0486f. Full receipt is
[S02e composition](../artifacts/s02e-composition.md); failed candidates and
reviewed deltas remain in [the review history](../artifacts/s02e-review.md).
CDC read these complete records and their underlying count/citation/size/
comparison/Book/skill/lesson logs, rather than accepting a passed label.

Reconciled lead execution on final bytes:

- `make check` passes build/lint, **2,473 Rust tests in 70 groups**, zero ignored
  or filtered; **1,985 suite tests with 121 steps**; **502 documentation tests**.
- Committed cited-path gate passes **66 documents**, **601 historical entries**.
- Pinned Deno 2.7.7 DD-37 gives **115,984 gzip bytes**, **6,896 below 122,880**,
  with no budget change. Its existing astring browser-condition warnings remain
  in the raw log and were not suppressed.
- Fresh same-candidate lead export agrees on **544 scored routes/136 unique
  native checks**, plus eight supplemental inline successes. Historical
  comparison remains **1,556 unchanged/4 explicitly reconciled quote reports**
  in 26 groups; it includes known failures and is not 1,560 successful programs.
- Lesson output is `[42,42,"42 g"]`; project-context Book passes **545 lisp
  fences**. Existing FS companion prints `Hello from Lykn.` and skill passes
  13 fences. Book standalone BK29 remains a separately recorded context limit.

These lead counts are reconciled attestation, not CDC execution. CDC's fresh
final results above are independent and overlap them. CC's final native 87
focused tests, mirror refresh and formatting/build order are doer attestation,
corroborated by lead's full tests and checked source identities. Earlier format/
build-window failures remain failures, not backfilled green runs.

| Row | Final independent disposition |
| --- | --- |
| MC-01 | **done** — frozen original 25 sources, before/after tool identities, full 100-route population and 25 separate native checks; baseline's 24 route/10 native misses retained. |
| MC-02 | **done** — original 20 executions/80 relevant rejections and five/twenty native check split reproduced; checked/stripped and both JS paths agree across nested, initializer and neighbour controls. |
| MC-03 | **done** — ordered/alias/quote/local/guard/match/payload/inline/effect controls and actual selected-value tests reproduce correct proof and state isolation. Source review finds canonical binder/projection reuse, no end-fact module replay, retained diagnostic order and distinct new-site diagnostic. Known unsupported profiles stay separate. |
| MC-04 | **done** — fresh CDC native/staged/focused/teaching checks plus final committed mirror/source, full/citation/pinned-size/Book and individually reviewed historical deltas reconcile at the same pin. |

One reviewer command used a duplicated relative `git -C` path from inside the
task and produced an empty redirected patch; that failed read-only attempt is
retained as `review3/committed-empty-attempt.patch`. The corrected direct Git
query produced the exact a6b0486f patch and successful comparison. No Git state
was changed and the failed query is not evidence for commit identity.

## Cumulative S02 independent disposition at 72d9a31c

**S02's six stored-signature criteria are now met within their recorded
contract; the former ST-02/D-2612-MCAL hold is resolved.** This is an explicit
new cumulative assessment, not an inference from a closed child. The earlier
[held S02 review](../slice02-stored-function-signatures/cdc-verification.md)
remains correct for its historical 48c6660e candidate. Lead owns updating parent
and arc ledgers/closing records; Duncan's readability/arc acceptance, release
integration and any subsequent assignment are still separate.

Retention is claim-specific. Prior S02a/S02b/LS-04/LS-05/S02d independent records
identify source, method, outcomes and limitations, including the 424 accepted
LS-05 observations. This compiler delta is not teaching-only, so their counts
are not relabelled fresh. CDC reviewed the actual changed analysis and affected
scope/effect paths, reran the final 68 teaching and 70 focused controls plus
current route populations, and reconciled the same-source 26-family historical
comparison. Unchanged older witnesses remain applicable where those current
checks/source dependencies agree; the newly affected module/match/guard/inline
claims have fresh proof and the quote behavior has an explicit changed outcome.
Unknown/Any/non-slot results, arbitrary numeric offsets, factory signatures and
legacy emitter/admission boundaries are not silently strengthened.

| Parent criterion | Independent cumulative disposition |
| --- | --- |
| ST-01 ordinary exact lambdas | **met** — current lesson's direct/alias/description values and final array, ordinary finite capture and generic-neighbour/callable positives pass on all four routes. One signature is retained; no automatic generalization. |
| ST-02 invalid/missing evidence | **met** — fresh original 80 required rejections and native source-check split close the 24/10 baseline misses; wrong result/input/arity, aliases, opaque/factory narrowing and erasure controls retain relevant diagnostics with/without stripping. Current guard/match/inline checks include both wrong and genuinely proved payloads. |
| ST-03 finite capture/lexical identity | **met** for the recorded proof profile — finite literal capture works; string/infinity/unknown/arbitrary-number/erasure and pattern-shadow controls remain rejected or explicitly unproved. Complete lexical metadata and clause/guard scopes are reviewed and tested. Quote text is non-use for analysis; QVAL's runtime emitter failure is not claimed fixed. |
| ST-04 local/ordinary results | **met** — retained six resolved local/scoped-let/Any/ordinary-result witnesses remain applicable with fresh targeted flow/return tests and unchanged historical outcomes. New module contexts are now repaired separately; precise returned-factory inference and legacy explicit-return emission remain outside the accepted claim. |
| ST-05 existing callables | **met** — broad factory callability, named generic direct/fixed uses, argument proof, C1/C2/S01 object callback and scope/effect profiles retain their recorded behavior under current focused and historical checks. EXBR widening policy and import/module authority do not change. |
| ST-06 delivery/teaching/size | **met** — exact committed source/mirror, usable unchanged teaching, fresh independent focused proof and reconciled full/citation/Book/pinned-size/replay gates all identify 72d9a31c. Original smaller-cap failures remain historical; temporary cap is not increased. |
| RF-02 stored signature agreement | **met** for this parent capability; no remaining S02e blocker. Lead owns formal arc recording. |

This cumulative verdict does not accept S03 factory proof, close Arc01/Project21,
change other projects' ownership or authorize release/push/publication.

## Bubble-up and archival check

All four opening rows appear once in the final row walk; none was softened,
dropped or silently deferred. [Closing report](closing-report.md) accounts for
implementation, preservation and artifact ownership. The repair delivers the
assigned parent module-call piece and returns the previously held S02 criterion.
No new product slice or design expansion is needed; lead must record the parent/
arc disposition before planning against it. GRPF grouped scalar proof, QVAL quote
runtime emission, EXBR widening, NE-C05 and Book BK29 remain separately owned
boundaries, not hidden S02e successes. [Retrospective](cdc-retrospective.md)
records four corrections, intake/build provenance difficulties and concrete
follow-through without substituting process compliance for independent proof.

Durable lead capsules and CC execution are linked from composition/review.
Distinct CDC first-freeze failures and final `review3/` replay are to be retained
under the owning slice's evidence archive before the planning close commit;
caches, executables and staged package copies are execution substrate. The
source pin and verdict do not depend on a new untracked planning tree.
