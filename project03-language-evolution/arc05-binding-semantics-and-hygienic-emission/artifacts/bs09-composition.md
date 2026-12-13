# BS-09 CC composition evidence

- Luna 6 High CC performed the Arc05 composition review on 2026-12-13.
- Source checkout `/Users/oubiwann/lab/lykn/lang/.worktrees/contract-predicate-lowering` on `codex/qualified-adt-core` at commit `1081f5a77e42afbc927d35eca63c9f920cf09798`, tree `94f4b4478a528fef48c8207d09f7910f449c17bd`.
- [Composition assignment](bs09-assignment.md) at planning `caa15c33`.

## Disposition

The existing binding deliveries compose for the reviewed native and public consumer routes on the exact assigned source. The focused native checks and public composition check below pass. The current public Source tests exercise both whole-unit and fragment compilation, actual serialized-kernel consumption, and retained strict/lax boundaries. Their controls distinguish exact source identity from physical JS spelling and include failure cases. S07, S11 and S08 independent acceptances remain the evidence for their larger case populations; this CC run does not replace the assigned independent review, exact prospective-release validation, nor the arc-level retrospective/closure.

No source, planning, release, or Git mutation was made for this review. All generated build output is under the source checkout's ignored `target/`. The review scratch is `/private/tmp/lykn-bs09-cc`.

## Pin and focused reproduction

Read and confirmed the worktree `AGENTS.md`, `skills/lykn/SKILL.md`, `docs/philosophy.md`, the Arc05 plan and ledger, S07/S08/S11 close evidence, retired Arc04 S03 ledger/carry-forward map, Arc06 LI-04/05 and the exact BS-09 assignment. The worktree was clean before and after the run; `HEAD` and `HEAD^{tree}` match the assigned source/tree. The planning worktree was read-only at the assigned commit. No release checkout build was run.

Commands, from the exact source checkout:

| Command | Result | Evidence limit |
| --- | --- | --- |
| `cargo test -p lykn-lang exact_spelling_shadowing_and_escaped_physical_collision_are_distinct` | 1 passed | Native planner/emitter distinction between exact spelling and normalized/escaped physical collision; source behavior is exercised through the Rust library test. |
| `cargo test -p lykn-cli --test generated_name_hygiene actual_lykn_lyk_check_compile_strip_and_kernel_json_compiler_consumer` | 1 passed | Actual CLI check/compile, stripped path and JS compiler consumption through serialized kernel input. Includes expected rejection of an exact free protected root and the bound-root control. |
| `cargo test -p lykn-cli --test generated_name_hygiene cdc_held_scope_fixtures_execute_writer_lifetimes` | 1 passed | Actual `.lykn` CLI output and runtime for the retained scope/lifetime witnesses. |
| `deno test --config project.json -A test/expander/binding-projection.test.js` | 54 passed, 0 failed | Public Source whole-unit and fragment paths, serialized kernel consumption after binding-tag removal, exact locals versus foreign physical names, TDZ negative, source-host boundary and transport failure/retry cleanup. This is a focused test file, not the full public suite. |
| `deno test --config project.json -A --filter 'public browser and post-expansion transport' test/forms/public-generated-names.test.js` | 1 passed, 7 filtered | Actual public browser and post-expansion transport route selected by the named test. It supports route composition, not a fresh full browser matrix. |

A first Rust filter attempt added `-- --exact` and therefore ran zero matching tests. That was not counted as evidence; the corrected non-exact filter above ran the intended test and passed.

The public expander test's exact binding fixture executes a source-bound `some-name` alongside parameter `someName` and expects `[41,7]`; it also tests normalized Unicode, source shadowing, foreign `globalThis.someName`, class self binding, catch binding, and fragment expansion. The opposing witnesses include a same-exact lexical TDZ that must throw `ReferenceError`, strict Source rejection of an exact free protected root, and a transport failure/retry case that must leave no caller or allocator residue. Kernel JSON is stripped of private binding annotations before compile and still preserves exact identity. The separately retained plain JSON/head and lax kernel cases keep those boundaries explicit.

## Retained independent evidence and applicability

- **S07 / BS-07**, accepted at `698a6ece` from `a170be58`, independently reproduces native Source identities using eight real CLI inputs and Deno consumption. The acceptance includes exact source/runtime and negative controls, native, serialized/public-consumer, materialized-M6, citation and size gates. Its six archived witness families include shadow, hoist, foreign, escaped shadow, normalized collision, and parameter/catch/scope roles. Reuse is valid because S08's parent is accepted S11 `83050baf`, whose ancestry carries the S07 native implementation unchanged through `1081f5a7`.
- **S11 / BS-11**, accepted at `83050baf`, supplies public catch grammar parity before S08. It distinguishes native/public Source catch `rest` and `spread` behavior, with actual public browser and materialized-package tests. Its boundary is grammar acceptance and catch parameter output, not exact resolver correctness; S08 supplies that separate proof.
- **S08 / BS-08**, accepted at `1081f5a7` and independently closed with PI-07 at planning `112970d8`, independently verifies the exact assigned source/tree. It records 29 runtime and 14 compilation assertions, canonical and standalone compiler routes, actual in-app browser ESM and CLI-built classic artifact with identical 28-observation rows, cold materialized M6 (warm dependency cache), full check, citation, namespace and size gates. The evidence covers Source, serialized kernel, package and browser consumers. Browser results are retained evidence; no fresh browser session was run in this CC task. M6 is materialization with a warm Deno dependency cache, not cold network or hosted publication evidence.
- The two public Source entrances are separately exercised by current source test `both public Source entrances preserve exact bindings in JSON output`: whole-unit `expandWithMacroImports` plus `expandExpr` fragment, with serialized binding metadata removed before compilation. The 54-test focused run includes this case and its listed opposing controls.

## Retired Arc04 S03 mapping and residual owners

S03 remains a retired execution container with iteration 22 unexecuted and bounded `native759/public499` evidence. The coordinating CDC reconciled the CC report's seven finished rows at retirement with the current [S03 ledger](../../arc04-qualified-adts/slice03-local-qualified-nominal-core/ledger.md). It has eight done and seven open after Arc05 S01 accepted B2-DISCARD-P.

| Original row | Carry-forward and current evidence | Residual disposition |
| --- | --- | --- |
| LC-01 host/owned-intrinsic hygiene | Already `done` at `5caf3d87`; reusable prerequisite only. | No reopening or claim about qualified construction. |
| LC-02 typed owner/case identity | Arc04 S08/S09/S11; BS-07/08 exact binding delivery is an emission prerequisite. S03 B1 remains only partial per-call isolation. | `open`; typed nominal identity, owner/case resolver, aliases/forward/duplicates, and fresh-unit semantics remain Arc04 work. |
| LC-03 nominal values and namespace | Arc04 S11. | `open`; no constructors, namespace descriptors, generativity or nominal runtime acceptance in BS-09. |
| LC-04 patterns, guards and effects | Arc04 S10/S11. | `open`; typed owner/case and qualified guard/effect semantics remain to prove. |
| LC-05 APIs/declarations | Arc04 S08/S09/S12 plus Arc06 LI-01/LI-04. | `open`; actual native/public surfaces and DTS/module/policy impact require scoped audit. |
| LC-06 trusted initialization purity | Arc04 S13. | `open`; no feature-local purity or forged-input proof follows from name binding. |
| LC-07 migrations/final production proof | Each delivery slice, Arc04 local close, Arc06 LI-03. | `open`; this focused run is not final production/package/research integration or full checks on the prospective release tree. |
| LC-08 independent handoff/retrospective | Arc04 local close, Arc05 BS-09, Arc06 LI-06/LI-05; root retains S03 retirement retrospective. | `open` pending independent BS-09 disposition and full arc retrospective/handoff; book and human evidence remain separate. |

Arc06 receives the exact public source range `83050baf..1081f5a7` (S08), plus the native binding source range and existing guide corrections identified in the respective accepted records. LI-04 must audit concrete changed JS/Rust/CLI/AST/generated/browser/package surfaces, internal helper export/API changes, fragment/kernel JSON and browser execution-policy boundaries, compatibility and precise guide/book destinations, coordinated with Arc01. LI-05 remains conditional: findings-driven guide/book edits or justified no-op, separate book evidence and explicit human disposition. Its open status is not erased by the four scoped guide parameter-list corrections in S08.

Arc06 LI-01/02/03/04/05/06 remain open. Project07's original research/library/source/licence gates and owner handoff remain separate. Arc05 S09's deferred variadic/multi-signature design remains open with its own contract owner; Arc02 source maintenance and Arc04 qualified semantics do not become BS-09 scope.

## Fresh release gates for the independent reviewer

The local release checkout has advanced since the child source pin: fetched `release/0.6.x` is `f0504067`, and the conflict-free prospective integration tree is `372ee31e`. The prior local accepted integration `2d0470ea` predates the S08 commits and does not count as release integration of S08. The exact proposed release replay belongs to the independent reviewer/CDC, not this CC source run.

On the exact prospective release tree, the reviewer should pin commit/tree/parents and clean status, then run the matched focused native and public composition routes above against that checkout, including a real `lykn` CLI build/consumption and browser route if effective package/runtime inputs differ from S08. The assignment requires the complete `make check`, browser gzip gate, cold M6 embedded-delivery route, source citation gate and package/namespace surface checks, with counts, exact commands, logs and exit statuses preserved. Explicitly account for the new workspace module import/emit and `dist` ownership changes since S08. Reuse S08's 28-row browser receipt only if those inputs are unchanged; otherwise replay the affected browser ESM route. Confirm the final release source surface and Git ancestry only after gates pass. Publication, push and hosted CI remain unauthorized.
