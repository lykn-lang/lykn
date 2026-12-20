# S04a independent baseline and prospective controls

2026-12-20. Clean independent source a38dcf43f3c2ada1e8a9efdac53d792500ccfb59
and Book c084a66e3c4a25b2a27d759dbfb23b66497efc80. Own baseline CLI is
target/lykn-before, SHA256
f2fd690bc6a0194b263a818c8876389050ad6a84cd795cfc12e80ee36b4b4a9b.
The S04a plan/prompt/ledger and S05 dispatch-gate were read in full. Held S05
drafts remain separate. No target-grammar, ADT-proof or general-kernel work is
authorized here. D-2612-RSET and D-2612-LTHR remain separate.

The exact reset-values.lykn driver was copied from the committed S05 dispatch
artifacts and compiled by the real CLI. It produces14 programs and42 native
checked/stripped/strict-Public executions. Own predecessor observations.tsv
matches the committed predecessor.tsv byte-for-byte. verify-dispatch.lykn
independently checks42 unique observations, expected exits and exact outputs.
Its predecessor receipt is target/before-dispatch-verification.json.

New replay-mutations.lykn produces69 programs. All actual predecessor oracles
pass (target/before-mutations.json, before-summary.log), including all69 real
strict-Public executions. Sixty-three profiles fail native execution before
repair; six existing value-context/grouped profiles work. The conditional
SetSymbol receiver manifests as an erroneous `[key] = 7` destructuring write
and TypeError, rather than a parse failure. That exact distinction is retained.

All4 single forms cover both choices, do/let/nested values, lexical shadows,
already-value contexts, selected/skipped throws, ESM await, async callable
bodies, awaited rejection and skipped rejection. Additional real-JS descriptors
measure ordinary receiver evaluation, computed object/key/value order,
Swap updater/current getter/multiple extras/call/setter order and once-only
effects. Throwing arguments skip later evaluation and writes. Grouped controls
preserve completed earlier writes and stop later clauses. No fake services or
alternate mutation implementation supplies these observations.

Root-frozen prospective draft1 SHA256
9240fc32a0d9ef6f7f7b633dab0026150d9c4e5397f7b1670e361f837faeaca6
passes69 mutation programs, all42 dispatch executions, retained256 controls
and6 exact earlier Book controls. Full real source/commands/exits/stdout/stderr
are retained in target/draft1-mutations.json, draft1-dispatch/observations.tsv,
draft1-dispatch-verification.json and draft1-suite.json. This is prospective
evidence; final acceptance still requires independent exact-head rebuild,
paired Book review/gates/render and the separate composed S05 witness.

Research, validation and orchestration sources are Lykn. Shell use is direct
native-tool invocation or simple lifecycle only. No Python/Node execution,
mocks, substitute scripts, generated-JS edits, new dependencies, identity
changes, shared writes, promotion or publication. Warm own clones/caches are
reused. Mutation helpers take R L D W PHASE. The dispatch driver takes CLI,
Deno and a new output directory; its validator takes R TSV PHASE. Retained
run-suite additionally takes the frozen S04 reader-fixture path. Keep the real
configured Public workspace and own Deno cache when reproducing.
