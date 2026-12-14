# Frozen-candidate repair — independent gate and automatic initialization

Issued to the same Luna6/high CC after independent checks of exact source
`98c32e61800b6ae33f75bafeeebb48b41201bc9f`. Keep prior failed/accepted
attempt receipts separate. This is the same bounded Slice01, not acceptance
or a new intake. Preserve source branch/home, ownership and all existing gates.

1. Root's canonical make check at 98c passed (1662 Deno/Lykn tests/76 steps,
   482 docs, Rust green), but earlier real Rust tests left dist outputs.
   Standalone make test-suite with the owned dist output moved aside failed
   because stock cold-import_test depended on htmx-dist/mod.js. Change that
   stock test to the normal htmx/mod.js build alias; remove the unused root
   dist alias. Keep actual separate copied-stage/manifest consumer proof.
   Never seed dist to hide an order dependency. Root receipts are
   `/private/tmp/lykn-p09-a02-gate.QkgeMa/s01-98c32e61-make-check.log` and
   `s01-98c32e61-no-dist-test-suite.log`.
2. Independent reviewer found generated initialize only processes the body
   inside the readyState=loading branch. Correct the statement/else nesting:
   loading registers DOMContentLoaded once; interactive/complete processes
   immediately. Prior ESM driver's explicit process calls cannot establish
   automatic initialization. Author a normal Lykn fixture module/page with no
   explicit process, record readyState and prove one native click causes one
   actual GET. Normal parser module execution at interactive covers the broken
   branch; delayed complete import is optional if ordinary surface tooling
   supports it without compiler expansion. No CUA DOM/code injection.
3. Normalize exposed pathInfo.responsePath to actual response URL pathname+
   search, matching pinned getPathFromResponse (4081–4090), rather than full
   responseURL. Retain actual live XHR.
4. Preserve current unboosted responseInfo defaults etc:{} and boosted:false,
   select and pathInfo.anchor's source-backed value/presence. Build beforeSwap
   ordinary mutable details by merging the full responseInfo, as upstream
   4921–4930 does; manual subset copying drops select/etc/boosted. This is
   observable field preservation, not implementing boost/history. Explicitly
   document minimal S01 requestConfig as partial; S02 owns full construction/
   FormData/configRequest surface. Do not close Arc07 HC-03–05 on this subset.

Compile/lint affected source and inspect generated init manually. Rebuild/dist
clean product outputs, isolate fixture output, regenerate ESM/classic assets
and send fresh stable URLs/counters/hashes for root's affected native UI batch.
No-process automatic-init and ordinary mutation/cancel/event-target observations
must remain identifiable. Freeze a scoped repair commit with both trailers;
root reruns standalone no-dist test-suite and canonical exact-commit make check,
reviewer independently checks the repaired frozen delta and package gates.
Preserve every actual failure, warning, unrun row and attribution in evidence.

No Python execution is permitted. All authored helper/orchestration/validator/
evidence-processing/JSON/command logic remains Lykn, not handwritten JS/Node,
alternate scripting or shell-logic replacement. No mocks/fake DOM/XHR/service/
CLI, generated-byte edits, Git identity changes, permission/safety bypass,
unrelated compiler/Rust or licensing edits, merge/rebase/push, remote CI,
publication/release or other-arc implementation. Preserve concurrent Arc08.
