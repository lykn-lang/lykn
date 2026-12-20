# S04 independent baseline and controls

Opening 9af5fa63; predecessor compiler 1cd0abf8fa8134c9852335ccac77a46ff59291d8
and Book ef72051b51fe770bbf7d0bb58d941f2c22330b88. Own predecessor CLI
is s03/cdc/target/lykn-accepted (relative to the campaign root), SHA256
fff07b523c2df4b00fb2e810af1ce5b92b22497ae40336ea94c79effd3cd275f.
New authored evidence lives here; warm independent S02 clones/caches are reused
with explicit authorization. No shared production/planning writes.

The 80-case replay-joins.lykn passes its predecessor oracles with zero failures
(target/before-joins.json). It exercises real native check, checked and stripped
compile, actual Deno execution and actual strict Public lykn(source). No mocked
observations or alternate implementation supplies expected compiler behavior.
Fixture source is retained in that report and fixtures/join-*.lykn. Helpers
accept R L D W PHASE: own evidence root, actual native CLI, actual Deno, real
Public workspace, and report phase. Use PHASE=before only for the baseline.

Scope decisions confirmed by the arbiter: plain three-operand ? joins with
surface if/cond; explicit kernel escapes remain excluded. Surface do/let tails
inside branches are eligible; helper-result summaries remain excluded.
Explicit throw has no normal output; other abrupt forms are not inferred.
Opaque eval remains a whole-unit barrier. There is no constant folding.

The suite covers direct expression positions, immutable binding/alias chains,
namespace aliases, nested joins, all normal exits, branch isolation, test
effects, both escape directions and all-case object-pattern safety. Exact
diagnostic location is required for the correlated-result and directional
source-escape controls, preventing a swapped single diagnostic from passing.
Joined escape must traverse nested source sets; source escape must preserve
independent alternatives. Re-escape of an already expired source must expire a
later derived token. Conservative unsupported flows remain explicit negatives.

Retained suites are 65 S02, 63 singleton, 18 boundary and 23 S01a repair cases.
The one deliberately superseded S02 row is same-owner-join (plain ?); its
prospective oracle now requires the missing sibling. No other old rule changes.
Missing-else if and missing-:else cond fixtures retain their actual baseline
syntax diagnostics in target/before-invalid-{if,cond}.log.

Draft1 e33ea91d had 12 new panic groups and 11 prior panic groups. Draft2
cfa943c5 clears every panic and all 169 retained cases. Three new semantic
groups remain: nested joined escape fails to expire x/y, and safe all-actual-
case field/tag object-pattern observations lose evidence. All original reports
and classified findings are retained under target/draft{1,2}-*.json. These
provisional results are not final acceptance.

Draft4 SHA256 2b2fc3df430077d0fc374b1fe6caec77b8db92a04a5adcdae005bff1200525e9
passes all 83 new controls. Direct single-source replay of the foreign dead-tail
specimen also rejects at 4:14 on draft4 and CC's current rebuilt binary. An
apparent durable-test discrepancy was traced to literal backslashes introduced
by Rust fixture string continuations; CC was notified to correct the authored
test source and restore the actual foreign owner before freezing.

Subsequent source review added three explicit-throw sequencing controls (83
total). A do/let body with a throw before a dead tail cannot reach the join;
its effects/results must not enter normal continuation. A separate unsupported
throw-as-let-initializer probe emits invalid JavaScript in both maintained
routes. It has been removed from the passing-control suite and preserved as
fixtures/limitation-minimal-throw-in-initializer.lykn. Exact 1cd0abf8 native
compile exits zero, then actual Deno reports SyntaxError at generated line2,
`const let_init__gensym0 = throw new Error("abort");`. See target/limitation-
minimal-before-{compile,runtime}.log and generated output. The arbiter is
routing this separate predecessor defect; no S04 emitter repair is requested.

Frozen paired Book is 793d9e03f17dced9d90529eca822b7e598d99076. The six exact
reader fixtures pass both predecessor and draft2 route expectations. Four
original snippets are checked against the real repository extractor's output;
the Collected alternative and deleted Collected arm are exact controlled
mutations. Native negative checks require each sibling diagnostic once.
Both maintained runtimes produce the taught positive outputs. Independent
HTML/EPUB builds finish successfully, the EPUB ZIP integrity check passes,
and both outputs retain the corrected chapter6 .html page cross-reference.
Further inspection found that EPUB omits heading IDs, so the fragment did not
resolve despite the page existing; the reader contributor is removing that
fragment before final acceptance. Existing Mermaid-version warning is
nonblocking. These are
render/content checks, not a fresh visual-design audit.
