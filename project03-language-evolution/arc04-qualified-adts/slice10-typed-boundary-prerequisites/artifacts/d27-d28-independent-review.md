# Independent CDC successor review: D28 over released D29

Verdict: ACCEPT bounded local prerequisite composition at
`04e89752b1b0fa517665731d75d209c429f30e41`, tree
`10ef0cc97b9b7e3f3610e6f80992463633a7bf0a`, sole parent exact released D29
`2f15f7cb3345cebacde99f05312463bc775d14de`.
Book remains `1161cce6ca3f29926ef32b8105f6f0a61c9dec3c`.
Reviewer: independent assigned Sol 6.1 High CDC `/root/compose_s10_cdc`.

This record supplements, and does not rewrite, first-pass `cdc-review.md` at
accepted `a17c9570`. The release advanced while D30 was underway; root retained
that candidate and Luna replayed its resolved D28 patch onto exact D29. In this
successor, D29 is released and composed. The first-pass pending-integration
statement is historical, not a residual of this final candidate.

No source/planning edits, staging, commits or remote actions by this reviewer.
All authored executable research logic is Lykn; no Python. Final tracked Source
and Book states clean, exact pins unchanged during executed checks.

## Exact delta and static review

Inspected all changed production/test paths between first-pass `a17c9570` and
successor `04e89752`, and D29's original production delta. D29's native selected
arm opts into the bounded `(required_selections=1, allow_typed_discard=true)`
recognizer. Public winning-clause preparation, expanded settlement and private
pattern use one selection with typed discard enabled; private clause assignment
target retains its original discard marker. Dispatch precedes setup and original
source bindings are restored as const. D28 per-selector plan/captures coexist
with this without changing the selected lane to two selectors. D27 ordinary and
D28 generator route-specific options retain their prior modes. No material
source finding.

`git diff --check` passes. Canonical/embedded classifier and helper comparisons
pass; after root's build refresh their materialized files also match canonical.
Frozen D28 fixture still matches original SHA-256
`d1d7b11c191a9476f82ec3c98d8c1c55c8d9dcf29fb0ed3e870ff9c39c90a84a`.

## Independently reproduced evidence

Real Deno is `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`; existing cache is
`/private/tmp/lykn-p03-a01-s26-source/target/s26-cache/deno`. Isolated Cargo target
is `/private/tmp/lykn-s10-compose-cdc/target/cargo`.

1. From pinned Source, host execution of
   `cargo test --locked --offline -p lykn-cli --test contract_predicate_lowering generator -- --nocapture`
   exited 0: 2 passed, 0 failed, 13 filtered (`successor-native.log`). The same
   real test required host execution in first-pass review, so that known sandbox
   restriction was not repeated. The transport population is now 26 fixtures x
   checked/stripped x native/public-writer output = 104 actual runtime
   evaluations, including D27, D28 and D29, plus the strict binding negative.
   Dedicated D28 native checked/stripped witness also passes.
2. From pinned Source, after confirming actual build mirror equality,
   `deno test --config project.json -A test/forms/nested-clause-boundaries.test.js test/forms/ordinary-formal-boundaries.test.js test/forms/generator-formal-boundaries.test.js`
   exited 0: 12 tests, 18 steps, 0 failed (`successor-public-browser.log`). This
   includes real public/browser D29 selected before/after discard, private
   identity, selected-parent check, before/after numeric error ordering,
   :any read, actual elision, getter/close identity, exhaustion, selected
   tail-try/finally/post, alternate/no-match isolation, immutable locals and
   current two-discard hold, alongside D27 and D28 cases.
3. Extracted immutable original D29 replay packet from preflight planning ref
   into `target/d29-original`. Copied its four exact Sources, exact expected
   oracle and audit unchanged into `target/successor-replay`. Only replay
   driver's compiler executable path changed to isolated successor binary.
   Compiled replay, expected and audit Lykn with that successor.
   The actual canonical Source replay uses a small Lykn-generated scratch import
   map selecting pinned canonical `packages/lang` and `packages/browser`, with
   the existing project astring mapping, so it does not depend on materialization.
   `replay.mjs` exited 0 and `audit.mjs` exited 0 on first execution. Audit reports
   4 actual Sources x6 native/stripped/public/browser/KJSON routes =24 runtime
   evaluations, exact expected values/statuses and empty runtime stderr. It also
   verifies selected two-discard and standalone generator one-discard generated
   holds. Complete command/compile/runtime receipts are in `successor-replay/`.
   The exact Sources establish:
   - Tracked D29 fixture's 12 ordered outcomes plus alternate, no-match and
     immutable const write.
   - Nominal parent capture remains the original selected parent after sibling
     advancement swaps its getter source; ordering/error identity is exact.
   - Genuine :array/:object competing clauses do not fall through after selected
     array-arm discard/parent failure; a plain object proves fallback reachable.
   - Two selected typed discards and standalone generator typed-discard remain
     held with original iterator/effect traces and headers.
4. Reran D27 and frozen D28 Sources through actual canonical public and browser
   entrypoints with the Lykn compile driver; every compile/runtime exited 0.
   D27 public/browser stdout equals separately compiled native checked stdout;
   native test also independently asserts exact tracked D27 oracle in both
   assertion modes. Existing native unused held warning is retained.
   D28 public/browser stdout SHA-256 is original checked oracle
   `bb5f858c1580e3566ee6dfe7065ba1ed0fb08fe6ecf1b245be5b3cd4ffeadf9b`.
5. Own successor held-mode Source explicitly retains selected TWO discards,
   preserving first-pass single-discard hold only as history. Native/public/
   browser compile/runtime commands all exit 0; stdout matches on all three.
   Original destructuring headers remain and no setters/capture staging appear
   for generator one-discard, generator two-selection-plus-discard, ordinary
   two-selection-plus-discard and selected two-discard cases. This proves no
   tested union widening, not corrected validation of the legacy held shapes.

Attempts and warnings retained: two early mirror comparisons saw the old
materialized helper during root's in-progress build, so no test was run against
that stale target and no failure was attributed to the compiler. A scratch
import-map generator's first compile used string keys in obj and was correctly
rejected (exit 1); changed that Lykn-only helper to Object.fromEntries before
execution. No expected runtime oracle was changed. Existing unused-binding
warnings from compiling original replay/oracle helpers and D27 held source were
observed; no runtime stderr or failing behavior gate was suppressed.

## Retained acceptance and handoff

First-pass D27/D28 full evidence and Book review remain named history. D29
changes the selected-clause preparation path and its current held control; all
those affected checks were rerun above. Book Source bytes and reviewed rendered
lesson assertions are unchanged; final compiler-linked Book execution/render
re-pin remains root-owned and is not relabeled as this reviewer's execution.
Root owns successor canonical make check, M6/20 comparisons, cold transport/
standalone embedded Source, DD-37 and final Book gates.

Concur with bounded TB-05 local prerequisite handoff when root's gates and close
packet are complete. TB-01 and TB-03 retain done; TB-02's original criterion is
not weakened and its unfulfilled remainder remains explicitly deferred; TB-04
can attest the verified bounded Source/Book composition with named limits.

Remove D29 integration from the final residual list because it is composed here.
Keep all actual residuals from first-pass review: wider/repeated/multiple/nested
iterator geometry, generator typed-discard and other-family two-selection
composition, crossed-path defaults/rest/overlaps, unsupported/opaque/unproved
roles, direct array-alias non-support, and simple-multi top-level default/rest
restrictions. Prior object-path defaults/live bindings/rest/discard/direct-hoist
acceptances remain bounded and intact. Arc04 planning CDC owns residual
accounting; S11 intake must require an authorized proof before using held shapes
for new nominal guard activation.

LC-04/05 and QA-03..06 remain open at their original owners. S11 coherent local
nominal feature, S12 declarations/local ABI consumers, S13 trusted initialization
and Arc06 imported ABI/selective/library/API/docs/human gates are not closed by
this prerequisite composition. No S11 implementation or opening follows from
this review.
