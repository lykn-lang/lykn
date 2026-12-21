# Independent L3 census completion and priority review

Reviewer: `/root/l3_complete_cdc`, assigned independent CDC context. Source
review and bounded real-substrate reproduction only; no compiler, Book or
planning changes. No Python, fake services, mocks or replacement behavior.
Compiler source pinned and clean at `51bc61c1399a39a6bac515b865c99489242cccda`.

## Priority decision

The proposed priority to preserve complete accepted applied-return witnesses
while statically rejecting missing siblings and incompatible concrete typed
uses confirms the existing Arc14 plan. It does not create a new language
surface or authorize Slice01. Arc14's first-useful-result checkpoint already
names statement, binding, argument, explicit return and implicit tail, every
native/Public/browser route and both emission modes. Slice01 already requires
whole-family coverage, typed arm uses, wrong-type rejection and a real writable
mutation negative before typed projection.

Keep these classifications separate:

1. Complete statement-bearing explicit return: accepted on all sampled routes
   and both profiles; preserve it as a positive compatibility witness.
2. Complete implicit tail with applied formal and primitive return: accepted
   Public/browser, rejected native; preserve accepted routes and use native
   rejection as a receiving admission/parity witness.
3. Missing sibling and wrong primitive-field return: currently compile in the
   admitted routes but fail at runtime (or print the wrong type stripped).
   Their future static rejection is an intentional tightening to record.
4. Applied-result arms returning `Option:Some grams` / `Option:None`: root's
   20-observation explicit/tail corpus rejects everywhere today. This is future
   admission/composition, not migration of currently accepted arm-result flow.
5. Statement/binding/argument local matches and applied conditionals currently
   blocked by earlier gates remain separate new-admission or separately gated
   populations. Do not manufacture a migration count from rejected examples.

## Independently inspected analyzer seams

- Native `analysis/parametric_construction.rs:201-205` stores only applied
  return annotations. A primitive return produces no expected applied term.
  `check_callable_bodies:258-269` therefore uses the ordinary expression walk.
  `infer_expr:657` treats `return` as abrupt without traversing its operand;
  a tail `match` instead falls through `658-670`, walks pattern syntax as
  expressions and encounters generic owner/constructor restrictions.
- Native `analysis/match_subject.rs:40-46` carries owner/case facts without
  ordered applied arguments. `visit_surface_clause:1700-1715` shadows formals
  and tracks explicit-any inputs but does not introduce their applied terms.
  `match_check.rs:147-151` requires a proved subject for authenticated coverage.
- Public `packages/lang/expander-core.js:3825-3826` stores an applied return
  only for a list annotation. In `3967-3985`, body construction checking runs
  only when that applied return exists; primitive-return applied-formal bodies
  are rewritten and returned. `3952` additionally shows a separate scoped
  value-fact walk for functions that do take the ordinary path.
- Public `surface-type-context.js:447-480` retains original subject/clauses and
  row classification. Its prepared-unit request seam exposes closed qualified
  owner/case identities, not proof of ordered instance or selected field types.

These paths explain inherited admission differences. They do not establish
that F1 introduced them, nor prove future L3 behavior.

## Independently reproduced subset

Exact existing census fixtures were copied into this scratch `target/fixtures`.
The promoted real CLI and Deno 2.9.6 at the supplied cached tools path ran them.
Public/browser used the real F1.3 staged `project.json` and the existing
Lykn-authored compile-public helper's generated output, unchanged.

| Check | Result |
| --- | --- |
| v1 native check, missing sibling explicit return | exit 0 |
| v1 native checked compile/run, same source | compile 0; runtime 1, `match: no matching pattern` |
| v2 native check, incompatible field returned as string | exit 0 |
| v1 native stripped compile/run, incompatible field | both exit 0; stdout `7` |
| v1 strict staged Public compile/run, missing sibling | compile 0; runtime 1, `match: no matching pattern` |
| v2 staged browser compile/run, incompatible field | compile 0; runtime 1, return expected string/got number TypeError |
| v2 native checked compile/run, complete explicit return | both exit 0; stdout `14` |
| v1 native check, complete implicit tail | exit 1, generic constructor alias diagnostics |
| v2 staged browser compile/run, complete implicit tail | both exit 0; stdout `14` |

The larger 205-observation replay, published-L2 comparison and 20 new applied
return-context observations remain root-attested. I inspected their exact
fixtures, summaries and relevant compiler paths, without relabelling the whole
matrix as independently reproduced.

## Complete bounded census contract

A bounded census can finish with explicit unknowns when every selected input
has a terminal disposition. Pin committed input trees; separate file, source
unit, reader, expansion attempt and occurrence denominators. Preserve source
origin and location, extraction/composition method, reader result, actual
expansion result, lexical role and intentional positive/negative disposition.
Synthetic replay witnesses remain a separate population.

Expansion erases matches, so raw expanded head counts cannot establish absence.
Correlate retained original witnesses/occurrence identity or actual emitted
behavior with the source and macro origin. Spans alone are insufficient when
generated nodes share locations. The root's real expansion/preparation pass
using `prepareExpansionUnit` and `inspectRequests` inventories authentic
qualified-pattern requests; it is not full compilation or execution. Empty
qualified request lists do not establish zero flat/structural/wildcard matches.

Classify unavailable imports, dynamic strings/composition and timeouts as
unobserved inputs with reasons and re-entry conditions. They may complete the
accounting; they are not successful parses/expansions. Existing generic/macro
rejection is an observed earlier gate, not a new L3 rejection or proof that no
macro would generate a match. Quote/template data, shadowed calls, raw kernel,
structural rows and conditional patterns need their own dispositions.

The final reviewed collector visits Cons nodes. A complete bounded report may
say no accepted production migration was verified in the observed population;
it cannot turn unresolved dynamic/external inputs into a universal zero.

## Completion review

**Ready as a complete bounded inventory and migration-priority review.** This
does not authorize Slice01 implementation. It does not establish universal
absence of migrations or successful expansion of unavailable contexts.

Independently reran the existing Lykn expansion summarizer against raw receipts;
its output is byte-identical to root's `expansion-summary.txt`. The receipt set
accounts for all 314 selected units: 256 real preparation/expansion successes,
58 attributed rejections, no tool errors. The full source read population is
1,509 chunks (949 compiler, 550 Book, seven HTMX port, three Canopy). All 181
observed qualified-pattern requests resolve; none shares a unit with an authored
generic declaration. This is file/fence plus request/case evidence, without
claiming exact spans for every syntax occurrence or full compilation.

Independently reran the existing Lykn embedded screen over the pinned source
and 378-path manifest; its JSON is byte-identical to CC's receipt. Inspected
actual `frozen-outer-producer.test.js` source assembly: the generic constants
feed construction/producer fixtures while its match at line 207 belongs to a
separate monomorphic Reading template beginning at line 201. Inspected
`crates/lykn-cli/src/compile.rs` generic test/concat strings: the checked spans
contain constructors and ordinary `if` value joins, not qualified match rows.
The two flagged file overlaps therefore do not establish a generic-match
source candidate. The screen is lexical and line-based, not host-language
literal extraction; split spellings, escape decoding and runtime generators
remain outside this proof.

Independently reran root's real expansion calibration: an invoked monomorphic
macro yields two resolved qualified requests; a lexically shadowed match
function yields none. The larger calibration receipt separately distinguishes
uninvoked quasiquotes, structural rows and conditional patterns. Sampled
actual Book compile-fail, skip and fragment fences and compiler circular/await
fixtures support the rejection classifications.

The 58 rejected units are attributed as 31 requiring module context, nine
exported macro providers, five existing diagnostic fixtures, seven compile-fail
examples, four skipped examples, one fragment and one tool frontend diagnostic.
Attribution completes accounting but does not convert these units into
expanded successes. Re-enter unavailable contexts when their actual generated
provider/import map or enclosing lesson/module is present and pinned; re-enter
dynamic embedded generation when concrete source assembly is supplied. Keep
existing tool/frontend defects with their owners. Re-enter migration tightening
with the eventual L3 candidate and replay accepted positive and deliberate new
rejection witnesses across every promised route/profile.

Required reporting qualification: say **no accepted production applied-match
migration was verified in the bounded observed population**. Avoid the stronger
claim that no production literal or generator requires migration. With those
limits and deferrals carried into the final report, no census-readiness blocker
was found. The preservation, coverage and concrete-payload priorities above
confirm the approved plan and its separate Operator implementation gate.
