# S03 independent verification — 2026-12-26

**Accepted at language `6e5a551336a356f23af1d52fc05c6b9244021138` and Book
`94d727e6f87ad82788c684ef71e85337cf682655`. All six RC rows are met within
the recorded direct-local returned-closure profile.** RF-03 is returned to the
lead for formal arc recording. No release, S04 or Operator arc acceptance is
implied.

Sol 6.1 High CDC directed and independently reviewed Luna 6 High CC. CDC authored
no product source or tests. The [CC report](artifacts/cc-execution.md) supplies
implementer attestation and a proposed row walk; this record supplies independent
source inspection, private execution and reconciliation. The lead owns Git,
full gates, size, broad historical comparison, Book rendering and higher plans.

## Exact source and execution boundary

Entry was clean `72d9a31c` after six green hosted jobs in run `51879535610`. Final
language task is `lang/.worktrees/p21-a01-callbacks` on
`codex/p21-a01-callbacks`; Book task is `.worktrees/p21-a01-book` on
`codex/p21-a01-book`. Both were clean at the final independent status queries.
The ten-path language commit has 679 insertions and 77 deletions. CDC inspected
the actual affected native analysis, three necessary emitter paths, public/
embedded expander, tests and teaching, and compared the committed nine tracked
paths byte for byte with the frozen tracked patch. The new example's identity
is checked separately; together they match the complete committed patch.
The one-path Book commit likewise matches the frozen rendered patch exactly.

| Identity | SHA-256 |
| --- | --- |
| Complete committed language patch | `0355ec21d79a7a2798931622c1e2a5c4564c950396c0cdf1e39820661f15adcb` |
| Frozen nine tracked paths | `5719220a5a733446ce9d12d3e2a9aca3d75de87cae9a7c643595df5db4b0dc12` |
| New returned-closures example | `4d1ab80f0f7824df2e67a547c72bc0b70784fb16fd2a10125750768592b0f32c` |
| Release-mode CLI | `e0216d81dc0929ec4fe02dd6027ecacae5cf84716d31d5cc6abfb9ed83c06a6b` |
| Public/embedded/staged expander | `47466f81b3a743e7718d6ea0156e42d3cf49bccf511e8dbd7b1ed24c6248f500` |
| Book committed/frozen patch | `c51473c10c29490073c36a82fdccf27145057e485545d8fdf96c41eafad40207` |
| Book chapter and independently tested copy | `b5b70f51e9df4e8ab0ec60dc82ba35e47b8e28b9e12421b9f60452fdd2081c55` |

CDC waited for lead's release build, then copied the CLI and fresh stage into
ignored `target/p21-cdc/s03/final`. Both copies match the supplied final bytes.
It uses a CDC-owned copied Deno cache (shared only between this CDC's baseline
and final scratch), private XDG and TMPDIR, cached-only Deno 2.9.6 and private
project imports. No shared build/stage/cache, source, Book, Cargo, Make or Git
state was written by CDC. All new observers, fixtures, scorers and orchestration
are Surface Lykn; generated JS is unmodified compiler output. The browser route
is its compiler API executed in Deno, not a graphical-browser/DOM observation.

## Independent before-state and falsifiable oracle

`target/p21-cdc/s03/baseline` retains the accepted `72d9a31c` CLI/stage and 42 independently
authored sources/168 routes with 42 separate native checks. It exposes plain
native input/arity/result/computed/skipped misses and rejected exact/generic
positives. The final contract scorer was also run on this before-state and
correctly exits 1: 24 executions, 36 relevant rejections, 100 failures over the 160
required routes, plus eight explicitly separate boundary rows. Parse/list or
unsupported-fn rejections cannot satisfy its relevant-error predicate. This
expected red is not relabelled as a product regression introduced by S03.

One initial mutable fixture directly writes a known Parcel and is rejected by
frozen-outer enforcement before capture lifetime. It is retained but excluded
as lifetime proof. A replacement typed-Parcel alias without the forbidden write
requires the stable-scalar capture diagnostic. The other excluded source uses
`capture packet:value`: native lacks A inference and JS lacks argument evidence.
It remains a separately observed payload-inference boundary; no widening was
authorized to make it positive. These two source exclusions are explicit and
unchanged between the before-state and final oracle, not post-result omissions.

## Fresh final execution

All final replay commands are recorded by Surface `replay.lykn` in
`target/p21-cdc/s03/final/steps.json`; twenty steps finish with zero failures.
Individual observations, emitted programs and meaningful diagnostics remain
in their family directories. All four routes are executed independently:
native checked, native stripped, Public and browser. Each source's native
`check` is counted once even though its result appears in four route records.

| Fresh CDC population | Routes | Distinct native checks | Observed result |
| --- | ---: | ---: | --- |
| S03 core/lifetime required | 160 | 40 | 60 executions and 100 relevant compile rejections; zero failures |
| Two retained boundary specimens | 8 | 2 | Four frozen-write rejections and four missing projected-argument proof rejections; not credited as required success |
| Greeter, phase/effect, zero/false and counter supplements | 28 | 7 | 20 executions and eight relevant rejections; zero failures |
| New runnable returned-closures lesson | 4 | 1 | Every route prints `42 5` then `42 tea 42` |
| Affected S02e original/contrast/order controls | 320 | 80 | 134 executions, 184 relevant rejections, two retained JS grouped-scalar limits; zero failures |
| Existing stored-signature teaching observer | 68 | not separately checked | 68/68 expected observations, including prior lesson print and evaluated `[42,42,"42 g"]` |

This is 520 route observations with 130 distinct native checks, plus 68 teaching
observations. Of the S03 required 192 routes, 84 execute and 108 reject relevantly.
Do not add overlapping lead/CC observations to these denominators. Required
negatives demand source-level type/arity/evidence diagnostics and no emitted
execution; a runtime throw or syntax rejection cannot stand in for them.

The supplementary counter input evaluates one effect as a factory argument,
then reuses original and alias. True gives `42 5 1`; false gives `40 3 1`.
Greeter prints `Hi Duncan` and rejects a numeric captured argument. Calls
remain checked after console effects, and zero/false survive capture and keep.
Main fixtures cover local plain/exact slots, aliases, computed/skipped calls,
normal return arms, wrong ordinary results, rigid A/B/literal/let-shadow
failures, broad erasure, mutable cell/alias and arbitrary/Infinity offsets.
Broad finite guard controls still print `42 Infinity` or raise the expected
RangeError under all four routes, including stripping.

CDC also copied the current product test file and ran it against the private
stage with cached-only Deno and read permission only: **27/27 tests**, no filters.
Fresh private CLI documentation tests pass **Guide 06 42/42** and **4/4 Book
closure fences**, with zero skipped fences. The skill changes prose only; its
unchanged fences have fresh lead coverage below. The final helper compile first
stopped on a reviewer-authored extra parenthesis before any program replay.
Its source, compile failure, replay and steps are retained as attempt01;
the corrected helper compiled and the complete replay passed. False unused
binding warnings in helpers remain visible, without suppression. One helper
compile used a mistyped nonexistent TMPDIR; it exited 0, the path was verified
absent, and the actual replay used the correct private TMPDIR throughout.

## Source review and preservation

Native reuses Function and owner-qualified rigid terms, normal positional
invocation checks, lexical initializers and flow restoration. Returned-result
proof is scoped; abstract generic values are not globally made stable. Capture
instantiation is restricted at direct, named and exact-specialization paths.
Computed targets and local plain factory results reach the existing use checks;
normal returned-function arms receive construction-result proof. Ordinary
non-function producer evidence retains its policy. Necessary nested generic
annotation erasure is scoped around emission and restored; the nominal A guard
control is retained in source/tests and final broad native checks.

JS activates the new exact result profile deliberately, uses existing parser,
substitution/invocation and metadata-aware environments, and retains proved
immutable callable signatures across effects while invalidating mutable payload
facts. Primitive factory formals, rigid lexical lets and local result contexts
are checked. Deferred closure-body proof is separated from construction-time
effect rejection. The new eager closure result checks and native generic-
neighbour exemption were narrowed to this profile after preview2; they no longer
change unrelated callback diagnostics or applied-ADT admission.

Current changed-path tests/source review and the same-source broad historical
comparison support retaining older S01/S02e accepted behavior. Older counts
remain identified at their original pins; they are not all fresh CDC runs.
The 320 affected S02e routes, 68 old teaching observations and all 27 current JS
tests are fresh. Lead's whole native suite and 2,112-route comparison cover
additional affected profiles. Any broader untested inference remains unclaimed.

## Reconciled lead gates on the same source

CDC read the full [composition receipt](../artifacts/s03-composition.md), its
count/citation/identity/bundle/historical/score logs, relevant full-check and
Book/skill/lesson summaries, and the actual historical and warning comparator
Surface sources. These are attributed lead executions, not additional CDC runs:

- `make check`: build/lint, **2,476 Rust tests/70 suites**, zero ignored or
  filtered; **1,990 suite tests/121 steps**; **503 documentation tests**.
  Committed citations: **66 documents/601 historical entries**. The initial
  precommit cited-path stop is retained: the new example was not yet at HEAD;
  committing the same frozen bytes resolved that prerequisite, not a code patch.
- Pinned Deno 2.7.7 DD-37 measures **116,709 gzip bytes**, 725 above the 115,984
  entry and 6,171 below the unchanged 122,880 cap. Raw DD-37 also compares its
  original `4b9546cd` reference; that is not the entry-release size. Existing
  astring browser-condition warnings remain in the log.
- Historical 2,112 routes/36 families: **2,106 unchanged**, four generic-return
  successes printing 42, two typed-return JS diagnostic changes. That original
  unrestricted-number factory remains correctly rejected. Seven other raw
  report differences are exact permutations of known unused-warning blocks.
  Strict and warning-normalized comparators retain exit 1; the separate explicit
  classifier accepts only the intended six changes. No error ordering or broad
  diagnostic normalization was used. These observations include known failures,
  not 2,112 successful programs.
- Lead's 84-source/336-route population: 124 exact executions, 148 relevant
  rejections and 64 explicitly inspected boundaries; the lesson adds four runs.
  CDC read the concrete classification and boundary dispositions.
- Book project-context **547/547**; standalone **546/547** reproduces only
  D-2612-BK29 (entry 544/545). Both modes pass all four changed chapter fences.
  Book `make test-build`, 15 protocol tests, HTML/EPUB render/link/ZIP inspection
  pass. Fresh FS companion prints `Hello from Lykn.` and 13 skill fences pass.
- Additional publishing regression selection reports 836 tests/54 suites,
  zero ignored and 91 filtered; this separate selection is not the full Rust
  gate's zero-filter population and authorizes no actual publication.

## Six-row disposition and bubble-up

| Row | Independent final disposition |
| --- | --- |
| RC-01 | **done** — direct finite-2 closure and returned exact local slot retain 42/5 through plain/explicit/alias/local/computed paths. Construction argument counter proves single evaluation and reuse on all routes. |
| RC-02 | **done** — rigid definition errors, independent scalar instances, fixed stored use and exact alias mismatch are freshly checked. Mutable typed alias requires stable-scalar rejection rather than an unrelated frozen write. |
| RC-03 | **done** — wrong source/result/input/arity, ordinary results, computed/skipped invocation and both normal return arms reject relevantly, including stripping; standalone and generic-neighbour controls agree. |
| RC-04 | **done** within the explicitly bounded profile — lexical/capture/effect controls pass, Infinity/arbitrary-number and precise finite-guard proof remain rejected, broad guard behavior stays usable, and module/terminal/construction boundaries are explicitly dispositioned. |
| RC-05 | **done** — useful source lesson, Guide06/skill and named Book changes agree; broad/stateful teaching remains. Fresh affected examples/fences/tests and reconciled historical evidence preserve earlier capability. |
| RC-06 | **done** — committed/frozen identities, fresh private release-mode execution, public/embedded/stage parity and all lead full/citation/size/historical/Book gates reconcile. |

Six opening rows appear once; none is dropped or softened. S03 supplies the
arc's direct local precise returned-closure capability and **RF-03 is met for
that profile**. RF-05 is met for this increment; its whole-arc/readability
acceptance remains open. Source and Book are local task commits only.

[D-2612-FXCT](../../../backlog/discoveries.md#d-2612-fxct--factory-construction-effects-differ-across-compilers)
records ordinary factory forwarding and mutation during construction that
native accepts and Public/browser conservatively reject. The argument-effect
witness proves the assigned lifecycle property without claiming those broader
forms. Module-level capture, static finite refinement, NE-C05 explicit terminal
emission, projected-argument inference, grouped scalar proof, QVAL runtime
emission, EXBR widening and standalone BK29 remain separately owned limits.
No new API/grammar/general arithmetic/import authority or budget was added.
Lead must carry FXCT into the arc before planning S04 against wrapper support;
this verification does not authorize that next work or release integration.

## Evidence limits, retrospective and archive

CC's complete final report discloses some required planning/guidance truncation
recovery after freeze and corrective source edits before the durable iteration02
read (following live guidance). The earlier preflight summary cannot establish
that all required content arrived before dependent edits. Early CC replay JSON
was overwritten by the second run; logs survive, and the third 324-route run has
separate outputs. Do not reconstruct or invent missing first-run data. Independent
final execution and lead immutable snapshots provide the acceptance evidence;
these process/history limits remain explicit in the [retrospective](cdc-retrospective.md).

CDC ignored baseline/final evidence is stable at `target/p21-cdc/s03`. Lead's
[composition capsule](../artifacts/s03-composition.md) includes both runs, root
scorers, failures and receipts; its SHA-256 is
`72ef72dc3e054fd430ab16b38d8646a5f7713516f6f0f1713af49bfca97968e4`.
Lead independently reran the three CDC scorers after extraction and reproduced
their JSON and logs exactly. Executables, build/package copies, cache/XDG and
tmp are substrate. Lead owns higher records and the subsequent planning
commit. The [closing report](closing-report.md) assembles CC's row walk and this
independent disposition with that attribution intact.
