---
project: project09-htmx-port
arc: arc08-consl
slice: slice05-docs-and-examples
status: closed
version: "1.17"
planned-release: null
depends-on: [slice01-standard-console-package, slice02-live-host-members, slice03-iterable-log-helpers]
related: [project10-surface-examples, project08-maintenance]
---

# Roll out consl in Lykn documentation and examples

## Final reconciled close

All four original CD rows close at independently accepted language aba88478
and Book f6fc842. See [closing report](closing-report.md),
[CDC verification](cdc-verification.md) and [retrospective](cdc-retrospective.md).
Root separately promoted language7fb021a3 with successful exact CI; Book remains
a verified local task branch without main/push authority. Final source gates
pass1711/76steps and485 docs, Book440/0 and original-config HTML+EPUB builds/
archive checks pass. Four conservative actual corrective cycles resolved;
initial plus iterations01–13 remain preserved. S04/actual htmx composition and
formal Arc08 close remain blocked on the accepted real logging caller. Earlier
execution-cutoff paragraphs below retain their history rather than superseding
this final disposition.

Teach `consl` as the Lykn console vocabulary once the staged package
supports all standard methods, live host extras and both line helpers.
The 2026-12-14 Operator decision covers the guides, Lykn book, new surface
examples, READMEs and related user-facing Lykn snippets. The same decision
starts Slice01; Slice05's implementation begins with its own source pins
and an accepted package. It can run alongside [htmx adoption](../arc-plan.md#slice-04-verification).

## Source homes and coverage

- The assigned Lykn source release/task worktree owns `docs/guides/`,
  `examples/surface/`, root and package READMEs and other maintained
  user-facing snippets. Inspect the selected tree and staged package
  documentation to derive the complete affected population.
- The separate Lykn book repository at `~/lab/lykn/book` owns its chapters
  under `src/` and book READMEs. Its current local baseline is
  `6fefa86`; pin the actual book branch and check its instructions at
  dispatch. Edit source chapters and let the existing book build emit
  the rendered book.
- [Project 10](../../../project10-surface-examples/project-plan.md)
  supplies new surface examples and proposed formatter reference layouts.
  The local source task `codex/project10-surface-examples` and
  [#10's golden plan](../../../project08-maintenance/slice05-formatter-layout/slice-plan.md)
  may differ from the release tree. Reconcile actual status before editing.
  Coordinate golden layout changes with both owners and record exact paths,
  revisions and checksums after the layout review.

Inventory `console:` occurrences in maintained Lykn prose, fenced samples and
programs, plus adjacent runs of log calls and the existing package-resolution
instructions. Record each site's migration or reason it remains a native
host specimen. Source fixtures teaching or testing the existing host API
and quoted historical inputs retain their original meaning. Files moved
between source homes require the current owner and exact pin.

## Migration rules

1. Add one explicit `@lykn/consl` root import per runnable Lykn module and
   use `consl:*` for its console operations. Keep examples runnable from
   their documented checkout or project, including no-network local
   resolution for the repository checks through the actual staged package.
2. Group adjacent runs of two or more equivalent one-value log calls with
   `consl:log-lines`. When one formatter is applied per line, use
   `consl:log-lines-with` with the callable and the ordered inputs.
   A lone log uses `consl:log`.
3. Preserve evaluation and logging order, output, error propagation, execution
   boundaries, argument formatting and native object inspection. In
   particular, building an eager array can move computation before a
   previous log, and a native variadic log is one console entry. Use a
   per-item formatter where it preserves the original sequence. Review
   cases whose grouping would change the teaching point or observable
   behavior, and record the reason for keeping direct calls or an approved
   rewrite.
4. Preserve each example's lesson, attribution, inputs and useful layout.
   Compare any accepted golden changes to the exact prior source, show
   representative layouts to the Operator, and reconcile the #10 oracle
   before handing off revised golden bytes.

## Verification and handoff

Use the accepted installed package from a real `lykn build` and
`lykn dist`. Record consumer imports and the package pin. Run affected
standalone Lykn examples from their usual invocation and compare stdout,
stderr and exits against the previous expectations. Retain one repeatable
check for literal runs, one for unary formatter runs, and one for an
effectful or variadic boundary. Verify runnable documentation through the
native guide/doc gate and `make check` for the changed source checkout.

In the book's own worktree, use its maintained book build and snippet checks
where available. Exercise changed runnable chapters against the same
staged API and verify generated pages by stable chapter anchors and visible
syntax. Review code block imports, prose, rendered links and navigation.
Keep the book and language changes in their respective repositories and
record both source revisions and the accepted package revision together.
The [ledger](ledger.md) defines the slice's exact exit checks.

## Current execution authority and refreshed inputs

On 2026-12-14 Duncan explicitly authorized the remaining Arc08 slices and formal
arc close in the same Autonomous Mode: Sol6.1/high CDC and the existing distinct
Luna6/high implementer/reviewer. Endpoint is Arc08, no other arc or publication.
Slice05 progresses independently of Slice04's real product-caller gate. CDC owns
planning/closure and source/book coordination, CC owns the two dedicated source
worktrees and generated outputs, the distinct reviewer owns isolated replay.
Root owns actual in-app observations and external baseline book build evidence.

The earlier book home/pin above is historical and superseded for this execution:
actual physical repository is `/Users/oubiwann/lab/cnbb/lykn`, clean main
`c76ab71`. Dedicated book worktree is `/Users/oubiwann/lab/cnbb/lykn-project09-arc08-slice05`,
branch `codex/project09-arc08-slice05-consl-docs`. Do not edit main or its existing
rendered book. Read this book's own AGENTS. Source chapters keep lisp fences.
CDC moved the unused task worktree outside the Book checkout and removed only
its empty created parent because that repository does not ignore .worktrees/;
Book main's original clean status is preserved without config/ignore changes.

Language worktree `.worktrees/project09-arc08-slice05`, same named branch in the
language repository, starts at committed release
`bed5ac784ad38b130d96a9cff38f3020570c314d`, excluding its four unrelated working
changes. Duncan specifically authorized cherry-picking only accepted consl
commits fa6441ea, 877c8cb8 and 6a823051 onto this new branch. CDC executed them
as 545852be, 0a1046ff and `dcfed09d` respectively. Only expected project.json
workspace/import conflict occurred; it was mechanically combined to retain BOTH
htmx and consl. At dcfed09d the accepted lib/consl and both package tests are
byte-identical to 6a823051; worktree is clean. No other integration/rebase or
release/main mutation is authorized. The task must preserve that module/API.

Later preflight observed release advanced cleanly to 904b13a5, committing the
four previously reported local example layout changes. Specific authority for
that additional cherry-pick is pending with the Operator. Until a preserved
follow-up resolves the pin, CC MUST hold edits to collection-folds.lykn,
in-memory-record-queries.lykn, message-channel.lykn and threading.lykn. Work on
Book, complete inventory, baseline build/tests and all other source sites proceeds
now; this prerequisite is not a reason to stop independent work. CDC coordinates
the index with CC before any specifically approved composition operation.

That hold is now superseded by [iteration02](cc-prompt-iteration02.md): Duncan
explicitly approved904b13a5. After CC's empty-index/held-files handoff, CDC
applied ONLY that commit as 946f61ab31b5a37150b95239f9683890fe0fdc3d, preserved
CC's contracts edit byte-for-byte and returned ownership. Four current layouts
are exact904b13a5; accepted consl remains exact6a823051. All four can now migrate;
no older baseline or silent golden repin is intended.

This clean current release includes all seventeen Project10 examples, scoped-let
revisions and the existing 19-example integration test. The older Project10 task
pin 7c61da5c remains historical. #10's `artifacts/scoped-let-golden-review.md`
records four old matching anchors, ten replacement candidates, three first-
adoption candidates and later reviewed alignment updates at 904b13a5. These
golden approvals are not silently repinned by this migration. Prepare exact
before/after layouts/hashes for Operator review, preserve notices and layout,
and leave formal golden adoption pending until that review. Do not run fmt
--write across the authored reference corpus; the existing formatter discards
comments and is itself a separate workstream.

## Current implementation recipe and boundaries

Inventory tracked maintained Lykn-facing console sites in language README,
docs/guides, examples (including HTML inline Lykn), package READMEs and source
skills, and book src/README. Use tracked-path queries and inspect each affected
code fence/module and its explanation; record site locations and dispositions
in artifacts/site-inventory.md. Retain explicit native-host/compiler quoted
specimens and protocol fixtures only with a concrete reason. Historical/design
records, actual compiler/tests and handwritten JavaScript host implementation
are not mass-renamed. Other maintained sites discovered by the tracked scan
must be accounted for, not silently excluded. No package runtime/compiler/Rust,
htmx or formatter implementation changes are authorized.

Add `(import "@lykn/consl" consl)` once per runnable module or independent
runnable fence using consl, after notices/before executable definitions. In
continuing fences, retain one binding per accumulated module. Update accompanying
colon-token tables, reader explanations and paired generated-JS samples to the
actual imported name/compiled result. Book first-program prose currently says
two lines and direct console.log: reconcile it with the explicit import and
facade contract rather than mechanically changing only the call. Do not claim
that a helper compiles into direct native calls at the call site.

Group adjacent single-value literal/value-only calls as
`(consl:log-lines #a(value1 value2))`. For a common unary formatter, use
`(consl:log-lines-with formatter values)`; contracts.lykn's exact format-value
string/number/bool calls become formatter-first over #a("hello" 42 true).
Do not use Array.map, join, spread or stringify to recreate console behavior.
An eager array must not move computation/effects/errors ahead of a preceding
log. For effectful adjacent one-value calculations, use a genuine lazy generator
that yields each expression at its original execution point, consumed by the
helper, or retain direct calls with the specific behavioral reason if the
generator would obscure the lesson. Preserve variadic calls as one consl:log
entry with original arguments; never turn arguments into multiple entries or
coerce native objects. Branch alternatives and callbacks are separate execution
boundaries. Do not combine them just because adjacent in text.

Document the explicit package import, all standard/native host forwarding and
both synchronous helpers in the appropriate existing guide/README/book first-use
sections, with concise empty/void/order/error semantics and actual local package
resolution. Add lib/consl/README.md if that is the clearest package-facing home.
Do not imply the package is already published or has useful default declarations.
Normal users invoke Lykn wrappers; contributor verification may inspect real
stage/graphs. In-repository local imports already resolve via project.json after
lykn build; external consumers derive maps from actual staged manifest exports.

## Real verification, preservation and author readiness

Before edits, build the actual composed CLI and stage package; run baseline
guide/docs and relevant examples, recording pre-existing legacy failures (notably
the older threading lesson's recorded str error). Preserve complete output and
compare changed deterministic examples/expected errors to actual baseline runs.
Use the existing 19-test ported-surface-examples test for the seventeen new
programs rather than new duplicate runner machinery. Execute other changed
standalone lessons with the same documented arguments and distinguish existing
failure from regression; route unrelated compiler/example repairs to CDC.

Root's untouched Book baseline c76ab71 passes HTML+EPUB with original config
under `/private/tmp/lykn-arc08-book-baseline.snbNbOvZ/toolchain/bin` (mdBook/EPUB
0.5.4, Mermaid0.17.1). Use this real supplied PATH and mdbook build -d
target/<owned-output> in the dedicated book worktree, with narrow managed access
for its unchanged CreativeCommons badge request. Default missing EPUB or blocked
badge failures remain separate observations, never reasons to edit book config.
Whole-book lisp fence gate is known to contain stale independent examples; run
the actual wrapper and preserve baseline/candidate distinctions. From the
language worktree, `./bin/lykn test --docs <absolute-book-src> --fence lisp`
uses the actual built language and project config; changed runnable excerpts
must also execute against fresh copied STAGED consl metadata mapping. No source
package-import bypass. Any unresolved regression blocks affected acceptance.

Root identified the existing doctest paired plain/text output route at
crates/lykn-cli/src/doctest.rs:473–492: it uses indirect eval and replaces
console.log. Static ESM imports cannot execute there, and that fake logger is
not acceptance evidence. For affected migrated examples, preserve the visible
documented output as prose/inline result while retaining the compiler check.
Record each intentional coverage change and execute EVERY changed formerly
paired-output example as a real module against staged consl, comparing native
stdout/exits. Existing paired javascript compile expectations remain exact
compiler comparisons. No hidden skip, changed expected value or compiler patch
is permitted.

Reuse accepted S03 real consumer/transport fixtures for representative literal,
exact unary formatter and effectful/variadic boundaries; no mocks/fake logger or
second implementation. Root can observe candidate rendered Book chapters and
real representative examples in-app once exact stage and build paths are ready.
Capture exact source/Book/package/client identities and compare outputs/exits.
Run focused source check/lint for edited runnable files, required source make
check with complete log, real book build/fence checks and rendered anchor/import/
prose review. Do not duplicate docs gate after make check unless diagnosing a
new failure. Run existing book tool checks only if their sources change (none
planned); do not add tests mirroring a reversible prose replacement.

CDC applied prompt-authoring, proportionate real validation, the source-only/
Lykn-wrapper philosophy, JS documentation ID-01/03/22 (intent/edge cases/stale
prose) and the actual helper for-of contract. Representative first-program,
contracts formatter, variadic threading and new Fetch/message lessons were
inspected. The concrete route distinguishes eager grouping/extra callback args,
native object coercion, unbound imports and stale paired output. Remaining
private wording/layout choices are local discretion. A discovered contract gap
or unavailable prerequisite returns to CDC before dependent work; it does not
hold independent supported work. No Python or authored JS helper is permitted.

Canonical evidence home is this planning slice's artifacts/. Preserve issued
cc-prompt.md, record intake/readback and actual migration/commands there, then
commit stable scoped source and book separately with physical trailers before
long gates finish so the independent reviewer can replay. CDC retains all four
CD rows; source/golden review and arc composition are separate acceptance gates.
Five corrective iterations maximum. No automatic source integration/release.

| Date | Assignment | Reason | Disposition |
| --- | --- | --- | --- |
| 2026-12-14 | cc-prompt.md | Operator authorized remaining Arc08; compose accepted helpers with current docs/examples and Book | continued by iteration01 |
| 2026-12-14 | cc-prompt-iteration01.md | Actual contracts baseline fails before formatter; authorize two supported guard spellings and exact corrected-native output comparison; refresh actual Book baseline439/0 | continued by iteration02 |
| 2026-12-14 | cc-prompt-iteration02.md | Explicitly approved904b13a5 composition at946f61ab releases four files, preserves current layouts and makes actual local first-program setup concrete | continued by iteration03 |
| 2026-12-14 | cc-prompt-iteration03.md | Actual browser shim rejects static imports; retain valid no-import shim and document/use supported staged compiled-ESM route without runtime changes | continued by iteration04 |
| 2026-12-14 | cc-prompt-iteration04.md | Duncan reviewed examples and requests both true threading double-log bodies use scalar log-lines; preserve branch boundaries, legacy failure and no #10 repin | retained by iteration05 |
| 2026-12-14 | cc-prompt-iteration05.md | Same-model parallel ordinary Book CC with exact sixteen-path ownership; main CC keeps language/nuanced Book and first-class LLM/public-guide authoring decisions | first16 returned45/0; continued by iteration06 |
| 2026-12-14 | cc-prompt-iteration06.md | Same Luna worker takes eight disjoint Part2 files; record root-only post-acceptance LANGUAGE promotion/push authority and separate Book boundary | both worker batches returned; retained by iteration07 |
| 2026-12-14 | cc-prompt-iteration07.md | Root-approved exact Book implicit-return prose/display correction and narrow supported SKILL Counter lesson fidelity disposition | retained by iteration08 |
| 2026-12-14 | cc-prompt-iteration08.md | First independent source review correction: two missed pure same-path helper groups in Guide00 and Guide06 | resolved ataba88478; language component accepted aftercycle1 of5, Book active |
| 2026-12-14 | cc-prompt-iteration09.md | Root corrects CDC's pre-review regex recipe: same unary digits:test function uses formatter-first helper, with exact native fence replay | Book active; language unchanged |
| 2026-12-14 | cc-prompt-iteration10.md | Distinct Book reviewer finds ordinary cell source still uses console despite existing consl import/display | active; corrective review cycle2 of5 |
| 2026-12-14 | cc-prompt-iteration11.md | Consolidate cycle2 browser instruction mismatch: actual page import map and separate Deno setup consumer | active within cycle2; final frozen Book gates follow both fixes |
| 2026-12-14 | cc-prompt-iteration12.md | Root actual fresh browser recipe fails without dist parent; add documented mkdir lifecycle step | active; conservative corrective review cycle3 of5 |
| 2026-12-14 | cc-prompt-iteration13.md | Actual baseline EPUB retains .md hrefs/no heading ids; root+reviewer agree six new references use named TOC navigation | active; conservative corrective review cycle4 of5 |

v1.1 refreshes the previously planned slice with actual source/book homes,
explicit cherry-pick authority, preservation/golden boundaries and executable
verification. The original migration rules above remain binding.

v1.2 preserves the initial assignment and adds the exact two-form contracts lesson
repair, actual original failure/corrected native oracle, per-row timestamp check,
actual passing439 Book baseline and lossless maintained/excluded census scope.
See [iteration01](cc-prompt-iteration01.md); no compiler expansion or golden
adoption is authorized. Four-file layout composition hold remains in effect.

v1.3 records the specifically approved single layout cherry-pick, protected index
handoff and preserved contracts edit, releases the four-file hold and supplies
verified staged package mapping for first-program onboarding. Corrects descriptive
emitted postcondition name to isNumber and selects actual18 example tests/484
source docs/439 Book fences. No scope or acceptance guarantee is reduced.

v1.4 records the real browser run/load eval boundary and paired native negative /
actual in-app compiled-ESM positive. [Iteration03](cc-prompt-iteration03.md) keeps
the no-import shim demonstration, resolves module package documentation and
preserves D-2612-BSMI as an open runtime design gap. The seventeen reviewed
layout candidate hashes are frozen pending Operator disposition; no #10 repin.

v1.5 records the Operator's positive example review and specific threading
refinement via [iteration04](cc-prompt-iteration04.md). Its two actual consecutive
bodies become complete scalar lines; if-let alternatives remain distinct. Other
reviewed layouts are approved in substance, and the seventeen exact hashes stay
frozen without #10 adoption. Root supplied all33 successful native source paired-
output baselines, including the documented macro continuation; Book compile-only
coverage remains separately characterized.

v1.6 records the root-authorized adapted staffing with an additional exact
GPT-6 Luna/high implementation context for sixteen disjoint ordinary Book files,
while the main Luna CC keeps language and nuanced Book work. The SAME distinct
reviewer yields preflight and resumes exact final acceptance after the worker
returns. Worker has no index/build/commit ownership; full book consolidation
stays main CC. [Iteration05](cc-prompt-iteration05.md) gives exact paths and an
isolated real focused-test route. This changes neither model/provider nor review
floor. It also makes Duncan's explicit LLM authoring-guidance request first-class
in source skill/public guide and the four-row walk. Numbered preserved input/
staffing/user updates are not mislabeled as failed candidate reviews; none has
occurred yet, and the five corrective-review-cycle limit remains intact.

v1.7 records first16 worker files returned with45/0 focused checks and the
immediate same-context eight-file Part2 handoff after main CC confirmed clean
ownership. [Iteration06](cc-prompt-iteration06.md) resolves exact scope/global/
closure streaming shapes and isolated native before/after proof. It also records
Duncan's NEW root-only authority to integrate/push accepted LANGUAGE after final
validation, pending root's separate upstream divergence reconciliation. All
earlier contributor no-remote restrictions remain; Book is a separate unpromoted
candidate. No source operation or remote action is delegated to this CDC/CC tree.

v1.8 preserves the returned worker's actual implicit-return discrepancy and
root-approved tiny touched-chapter correction via [iteration07](cc-prompt-iteration07.md).
It also attributes the source SKILL baseline8/3 and intermediate candidate
failures correctly, and requires exact supported Counter lesson/warning proof.
No compiler changes, unrelated repairs, new model settings or relaxed gates.

v1.9 preserves the distinct reviewer's actual CD-02 completeness finding at
candidate75665098 and exact two-guide repair via [iteration08](cc-prompt-iteration08.md).
This is the FIRST failed final source review cycle. Native outputs and all17
reviewed layouts remain invariant; two changed after-oracles must be replayed
and exact final source gates/reviewer acceptance remain pending. Book proceeds
independently; no scope or quality floor is reduced.

v1.10 records the assigned reviewer's exact language component acceptance at
aba88478 after the first correction. Both full source gates exit0 with1711
tests/76steps,485 docs/0 failures; corrected native comparisons replace two
after-oracles and31 unaffected cases are explicitly retained by identity.
The complete [source review](artifacts/source-review.md) and
[CDC reconciliation](artifacts/source-reconciliation.md) preserve the evidence
and all17 unchanged human-review hashes. This is a component handoff only:
Book remains on its separate task branch with final build/review pending, all
four CD rows and whole-S05 acceptance remain open. Root-only release composition
must independently validate its combined compiler compatibility and final tree;
it does not change this accepted task pin or authorize Book integration.

v1.11 preserves root's exact Book working-diff finding and corrects CDC's earlier
raw-array regex recipe via [iteration09](cc-prompt-iteration09.md). The same
unary function now formats/logs each input before the next; known property-value
groups remain raw helpers. This is attributed to CDC design advice, not hidden
as an implementer miss, and requires a real whole-fence native comparison. Book
is not yet a final independently reviewed candidate; source acceptance stands.

v1.12 records root's actual authorized language-only release/0.6.x promotion and
normal GitHub push at7fb021a3, exact final1711/76steps and485 docs/0 failures,
separate SKILL12/0 and byte-identical staged module. Original
[promotion receipt](artifacts/root-promotion/root-release-promotion.md) and full
logs are preserved; CI is pending at that cutoff. The independent combined
compiler compatibility review is separate from accepted task aba88478. Initial
Book candidate d6341d5f is not accepted; iteration09 correction/final Book gates
and same-reviewer replay continue. All four CD rows and whole-S05 remain open.

v1.13 preserves the actual independent remaining Book namespace finding at
d634/b5 via [iteration10](cc-prompt-iteration10.md): a one-token ordinary cell
example correction, real whole-fence native replay, focused/full final Book
gates and exact commit review. This is review cycle2 of5, not a new source
change or reduced retained-native policy. Book b5's440/0 gate remains attributed
to that pre-correction candidate; no mdbook build had dispatched at handoff.

v1.14 consolidates cycle2's second independent Book finding via
[iteration11](cc-prompt-iteration11.md): a concrete HTML import map using the
existing copied-stage route and an explicit Deno/browser configuration split.
The same candidate review now covers both namespace and browser instructions
before final aggregate gates; no new source/runtime scope or browser action gate.

v1.15 preserves root's actual fresh-consumer failure at submitted9e36f4c and
sole mkdir-before-compile repair via [iteration12](cc-prompt-iteration12.md).
The producer's earlier real consumer had an existing dist/ and did not prove
the fresh-directory precondition. Root's exact positive rerun already passes;
final rendered command/build/Book disposition remain pending. This new recipe
finding is conservatively cycle3 of5, without broad source or runtime changes.

v1.16 preserves the actual current/baseline EPUB reference limitation and
explicitly agreed shared-format fallback via [iteration13](cc-prompt-iteration13.md).
Only six new hyperlinks in five files become exact chapter/section prose;
all recipe/code/heading/config bytes stay unchanged. D-2612-BEIL remains open
for the systemic baseline link issue. This is conservative cycle4 of5; final
native/rendered/build evidence must identify the corrected Book commit. No
global EPUB-link correctness or backend fix is claimed.

v1.17 closes all four rows after actual independent final source/Book and root
reconciliation. Language promotion+terminal CI is complete; Book stays local.
Named TOC navigation, real fresh compile setup and all code/output preservation
are verified. CL-06 bubbles up done; actual htmx caller/composition gates and
formal arc close remain open, with no other arc dispatch or fake product caller.
