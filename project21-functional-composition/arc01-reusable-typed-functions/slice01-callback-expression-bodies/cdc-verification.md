# CDC verification — callback expression bodies

**Current verdict:** S01 independently verified and accepted, five of five rows
closed on `f388e1494be9c30079b9d1a3f6e1eda2deccc0ed`. The lead's final
exact-SHA full/citation gates are reconciled below. No merge, push, release or
arc acceptance is implied.

Reviewer: the Operator-selected OpenAI Sol 6.1 High CDC context, independent of
OpenAI Luna 6 High CC. Workflow: two contributors in Autonomous Mode under the
lead's architecture/Git/integration ownership. Reviewed assignment:
`cc-prompt.md`; final CC return and chronology:
`artifacts/cc-execution.md`. CDC did not implement production or tests.

## Reviewed source and contract

Source `/Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks`, branch
`codex/p21-a01-callbacks`, initial HEAD
`c69dbae38678bd0ebf096cb9f0315c5c1e65827d` plus exactly four authorized source
paths, committed by the lead as
`f388e1494be9c30079b9d1a3f6e1eda2deccc0ed`: `crates/lykn-lang/src/codegen/emit.rs`,
`crates/lykn-lang/src/codegen/format.rs`,
`crates/lykn-lang/tests/callback_expression_bodies.rs` and
`test/forms/callback-expression-bodies_test.lykn`. CDC rechecked clean branch
status and the complete committed diff; it matches the focused-tested tree,
so those independent results remain applicable without a source delta. The
final built compiler digest is
`2ea43e8b02bd09e94edb8ab81671132a8ebc8c4f385412ec89d665d109e86ada`.

CDC read the actual complete diff, new test files, neighboring arrow/async and
object/member/default/binary/conditional writers, writer state and Public arrow
AST construction. `emit_arrow` emits the expression once on the same writer;
grouping touches only the emitted buffer suffix. Actual block and multi-body
branches remain unchanged. String length provides a valid UTF-8 marker and
`String::get` guards the insertion boundary. No AST/state clone, extra emit,
dependency, grammar or public API change exists. The normal arrow stays concise.

This preserves address-keyed host requests/references and resolver identity by
construction. The lead's full 1,490-test library control also passes the existing
host-lowering controls. No new host API or independent state copy was introduced.

## Independently reproduced evidence

[CDC observations](artifacts/cdc-observations.md) preserve commands, exact
outputs, runtime versions, original silent/parse failures, intermediate and
final binary identities, source review and feedback. On final frozen source:

- Native product integration: 1/1 test passed, no ignored tests; both assertions
  modes execute exact object, typed, member, nested sync/async values.
- Arrow regression filter: 2/2 passed, 1,488 filtered out; direct/forwarded,
  binary/nullish/ternary/raw-default starts, ordinary text, actual block and
  bound block/object calls.
- Writer tests: 9/9 passed, 1,481 filtered out.
- Corrected Lykn test: 1 file compiled, 2/2 tests passed.
- Final binary checked and stripped CDC contexts: all 12 fields exactly match,
  including the `once` trace and normal value 5. Both shipped fold runs exactly
  match the complete expected JSON. Generated output was manually inspected.
- `git diff --check`: exit 0.

The lead independently covers Public/browser entrypoints under Deno and the
144-route replay in [the integration record](../artifacts/s01-integration.md).
CDC's native Lykn test is not Public/browser evidence. The lead's four-route
contextual replay matches the same 12 fields; 36 × 4 matrix observations have
exactly the three intended S01 output deltas and all 141 other rows retained.
These include intentional and unresolved failures, not 144 claims of correctness.
CDC also inspected the lead's committed citation log: 66 documents passed,
with 601 historical citations accepted by the unchanged frozen census.
The first full gate passed (1,969 tests/121 steps and 501 docs); the lead's
explicit stable full rerun on the named SHA also passed: 2,447 Rust tests,
1,969 suite tests with 121 steps, and 501 documentation tests. CDC inspected
`target/p21-lead/check-s01-final.log` including the focused new tests and final
“All checks passed” receipt. The lead verified all four source-file hashes and
the binary hash on this final run. The earlier provisional run remains retained.
The browser bundle log records 114,627 gzip bytes within the 114,688-byte cap;
existing astring conditional-order warnings remain visible in that log.

## Five-row acceptance accounting

| Row | Independent disposition | Witness |
| --- | --- | --- |
| CB-01 | Met for the implementation; cross-route proof reconciled with lead. | Native checked/stripped exact tests plus lead contextual/history/matrix runs. |
| CB-02 | Met. | Focused structural regressions plus final runtime contexts and nested async integration. |
| CB-03 | Met. | Actual block/bound-head units, ordinary-text unit, multi-body once trace, source invariant inspection and lead existing host controls. |
| CB-04 | Met. | CDC's two exact native fold runs and lead's four-route fold replay. |
| CB-05 | Met. | Final exact-SHA full gate, committed citation gate, browser budget, focused independent proof, teaching disposition and source/readability review all reconciled. |

## Findings, preservation and bubble-up check

No blocking production finding remains. In-flight test defects, reading/command
failures and source ordering deviation are preserved in both contributor records.
The repeated returned-closure fixture mistake was corrected and independently
executed; the lead's final stable integrated gate is green. No issued prompt
was rewritten after dispatch. No later typing/composition work was implemented.

Guide 06, skill and Book impact is no-op for S01: their intended callback value
contract is restored. Relevant passages and Book pin are identified in CDC
observations. This is not the later full Book/threading audit or Duncan's
human readability/arc acceptance. Artifact placement is entirely within S01
`artifacts/`, with generated source scratch ignored under `target/`.

The delivered increment matches Arc01 S01 and should bubble RF-01/FP-01 repair
evidence to the lead. No new prerequisite or structural arc-plan change arose
from this emitter repair. The known stored-signature/factory issues remain S02
and S03 under the lead's separate guidance. Higher-scale composition, integration
and Duncan acceptance stay pending under their governing records.
