# CC execution — S02a

## Iteration 04 — population guard correction

The lead full gate failed M6 because the new private-entry test raised the materialized public population from 108 to 109. `check-private.log:759,856` records 31 context tests and 109 passed with six steps and zero failures. The guard now requires 109 and retains the zero-failure assertion. Its derivation retains every previous row and replaces 30 with 31 for the context suite. The expansion JSDoc moved to its intended function without runtime changes.

Explicit refresh and full compiler-tree comparison passed. The first focused M6 attempt used the pinned size Deno 2.7.7 and failed before population checking because its materialized cache preparation could not resolve bare `astring`. The default Deno 2.9.6 command passed M6 with 1 passed, 0 failed and 13 filtered. No size experiment was run.

Final expander and mirror SHA `835d4d88800b2b1642e8ae956a3214778a3769244e359eb220ff34e3aaf69b97`, context and mirror `370a05c2cc17cc519c54b484edb629d189ebf4e201fbf596ba169d901a52036d`, M6 test `cfc16ed50cac0052dc5e155a21cea97d19eccd522b720264ad586f9253ecfefa`. Source is frozen for the lead full rerun.

## Iteration 03 — final private initialization experiment

Read `cc-prompt-iteration03.md` and the complete preparation paths. In `expander-core.js:3350–3504`, imported truthiness forces metadata creation even for empty forms. Alias installation follows owner collection and precedes field resolution. At `:5973–6030`, the allocator precedes Pass 0 and callable registration follows validation before Pass 1. The private entrypoints at `:6070–6097` isolate macro and global counter state. Ordinary paths retain global generated names, eager v1 graph validation and producer selection.

The private entries now create a per-unit setup with name allocation, alias installation and callable registration closures. The shared validator retains imported-form provenance and the original truthiness check. False or null private inputs retain the global-name fallback. Full inspection remains independent of name allocation. The direct context test covers false/null fallbacks, frozen inspection snapshots, empty-but-truthy imports and duplicate-alias diagnostics.

The pinned result is **842975/389075/114751** raw/min/gzip, exit 2. This saves 73 gzip bytes against step 2 and remains 63 bytes over the cap. The astring browser-condition warning persists. The matching diagnostic is `target/p21-cc/s02a/step3-{raw,min,gzip}`. The normal raw bundle omits the private setup, alias diagnostic and registration implementation. It retains shared checker accesses to imported metadata. The earlier diagnostic buffers remain available.

`make refresh-embedded-compiler` and full `diff -qr packages/lang crates/lykn-lang/embedded/packages/lang` passed. `bin/lykn build` passed. The combined 22 suites passed 212 tests and 28 steps. `git diff --check` passed. The source hashes before and after measurement and tests agree. Expander `933c71b86f6bcf2eacaf3338010d4de88c551e1095fa93e95db71a3c39a7d6b9`, context `370a05c2cc17cc519c54b484edb629d189ebf4e201fbf596ba169d901a52036d`, test `dba50b8c04d0abb72b36e31fb183d1fa2bc02e6ff32b88e4843a7dc62985f96e`. Both edited compiler mirrors match.

The authorized experiment is complete and source is frozen. BS-01 remains open. BS-02/03 have focused evidence and await independent disposition. BS-04 awaits matching native rebuild and lead replays. BS-05 awaits review. No further size experiments or promotion are authorized.

The new fallback test compares the null and false routes and checks the returned inspection API. It does not independently establish the exact global versus private allocator sequence. The source branch audit supports that preservation. The expansion JSDoc now precedes the private setup helper. Documentation placement is a deferred cleanup under the final hold.

## Iteration 02 — proposed checkpoint

Read `cc-prompt-iteration02.md` and `context-boundary-design.md`. The rebased held input measured 845530/390074/115023 raw/min/gzip. `surface-type-context.js` owns private fact maps and the live seal. Its inspection methods at the former lines 904–944 and producer record at 1713–1731 were reachable from ordinary expansion. `expander-core.js` prepared whole and fragment units through the same full factory used by ordinary expansion. The private imported/producer routes require the full factory. The shared preparation now accepts the selected factory, and ordinary entrypoints select the bare one. Full services use trusted accessors within the module, preserving the three inspection methods at their original property position.

| Experiment | Raw/min/gzip | Result |
| --- | --- | --- |
| Bare/full factory and shared preparation | 844152/389567/114917 | Exit 2, 229 over cap, 106 saved |
| Full wrapper owns producer serialization | 843424/389300/114824 | Exit 2, 136 over cap, 93 saved |

The full wrapper returns private services. Only its inspection methods are spread onto the context. The original collect callback receives the same inert record, with ABI and field ordering retained. Its preparation and frozen-default properties remain on the original callback. No producer module, public package export, metric or cap changed. The existing astring browser-condition warning appears in both measurements.

After each experiment, `make refresh-embedded-compiler` succeeded and `diff -qr packages/lang crates/lykn-lang/embedded/packages/lang` returned zero. `bin/lykn build` passed. The diagnostic script concatenated the unmodified `scripts/bundle-size.js` and lead-generated inspection fragment into ignored scratch. Counts matched each official measurement. The first raw bundle omitted inspection implementations and retained record construction. The second omitted both inspection and serializer implementations. A conditional serializer call remains in shared code. The full prepared routes are exercised by the context and producer tests.

Diagnostic buffers are `target/p21-lead/before-{raw,min,gzip}` and `target/p21-cc/s02a/step{1,2}-{raw,min,gzip}`. Step 1 hashes were expander `57c24aa995ea9e91d966fce3cc5f29ac48967ba5d63224435efc91b3c5ead21d` and context `34bec7039feba24960c7a466cd078592b57b9b7a7212a0d449491a5635d90507`. Step 2 retains that expander and changes context to `370a05c2cc17cc519c54b484edb629d189ebf4e201fbf596ba169d901a52036d`. Mirrors match. Step 1 passed 95 context/producer/import tests and 108 focused tests with 28 steps. Step 2 passed the combined 203 tests with 28 steps. No tests were edited.

The two authorized experiments are complete. BS-01 remains open at 136 bytes over cap. BS-02/03 have focused evidence, pending independent review. BS-04 awaits matching native payload and lead replays. BS-05 awaits row disposition. ST-04 remains unchanged. Source frozen for lead coordination. No further experiment or promotion claimed.

## Isolated attempts and frozen checkpoint

Pinned `PATH="/private/tmp/lykn-a14-s03-restart.vAXSkAAR:$PATH" make bundle-size-check` on Deno 2.7.7 / TypeScript 5.9.2. All size attempts exit 2 at the unchanged cap and emit the existing astring browser-condition warning. Sizes below are raw/min/gzip bytes, in execution order:

| Change | Size | Gzip versus preceding stable attempt |
| --- | --- | --- |
| Functional input | 847332 / 391240 / 115097 | — |
| Shared marker and environment copying | 847119 / 391087 / 115078 | −19 |
| Shared fixed registration and typed binding checks | 846748 / 390416 / 115037 | −41 |
| Shared classifier child descent | 845801 / 390416 / 115037 | 0 |
| Fn/genfn preparation fallback | 845425 / 390264 / 115089 | +52; reverted |
| Restored classifier descent | 845801 / 390416 / 115037 | −52; 349 over cap |

An overlapped staging/measurement attempt reported 115091; discard that race as nonacceptance. Stable measurements were sequential. The Fn/genfn fallback preserved owner-request order but increased gzip, so it is absent from the frozen diff. Shared descent delegates default/rest/spread to the existing root cases and retains object alias normalization.

`bin/lykn build` passed after each retained change. The five metadata suites (parametric-callables, higher-order-calls, contextual-callback-throw, parametric-type-construction and parametric-type-callable) passed 62/62. The discard/remaining-discard, ordinary/generator/async formal boundary, generator and source-formal-origin suites passed 46 tests and 28 steps, including after restoring the classifier fallback. No tests were edited. Raw, embedded and staged hashes agree: expander `1793dbcb83d0fc34b2980fb2e8b8ca647239f4571eb9f309fc0436cd2ed43b84`; classifier `a602c4b1a48fb9750147b0599057c711cabc0fd65441343edcc69aaacf985a6e`. Only the two raw files and their exact embedded mirrors changed during S02a.

BS-01 remains open: 60 bytes saved against input, 349 still required. Allowed coherent reductions exhausted at this checkpoint; lead authorized further focused trials. BS-02 and BS-03 have focused evidence, pending independent review and broader replay; ST-04 unchanged. BS-04 has mirror and staged checks only; matching CLI/cache, full gates and replay remain lead-owned. BS-05 awaits independent review and row disposition. No promotion claimed.

## Continuation 01: exact predicate and selector trials

Read continuation 01. The previous table's individual 115078/115037 attribution lacks per-step hash proof: the frozen two-file 115037 checkpoint was independently reproduced, but exact intermediate source/staging identity was not established. Preserve those observations without attributing gzip changes to name allocation. CDC independently reproduced 845801/390416/115037 and 108 passed / 28 steps; its first restricted-permission run had 50 passed / 58 failed, then read/write/run/env grants passed.

Restored classifier to input SHA `4440212338fe0c54025c197eefcb1c149d4bab174eb0f4153785b2ea1046b3b0` (descent gave no gzip gain). Predecessor 846748/390931/115091 exit 2. Existing isKeyword/isArray in fieldType and parseType preserve null guards and short circuit; subset 846689/390831/115090 exit 2, 62/62 tests. Shared shadow-aware bind/do head resolution then 846620/390807/115060 exit 2, −30 gzip; 62/62 tests. Expander SHA `6fce38cd0e2e61738478484b2b53cef21e075ed29da970674a4885e10541abf7`.

Shared plural/select IIFE construction preserved selector allocation, exact-before-category order, lazy branch compilation and other fallback; compiler SHA `cfebaacb9d9d691faf10404b9f00b84126474d2992195a09b35a1c779a5be85f`. Raw/min/gzip 845493/390159/115069 exit 2, +9 gzip against preceding checkpoint; ICU/template suites 107 passed / 6 steps. Compiler mirror synced and compared; build passed. All trials retained the existing astring warning and hard cap. No native macro replay with changed payload has been claimed.

## Continuation 01: restored hold checkpoint

Restored classifier descent and reverted the selector experiment. The prior combined checkpoint measured 845673/390292/115009; the restored checkpoint now measures **845530/390074/115023** twice, exit 2, 335 over cap. Raw/mirror hashes below match those recorded for the earlier combination; the discrepancy is unexplained. CDC and lead independently confirmed 115023. The earlier 115009 is an intermediate observation with incomplete provenance, not the current result.

The local headed-list trial used `target/p21-cc/s02a/form-list.lykn` to replace literal heads only inside `emitSurfaceForm`, with a closure over the supplied constructors. First run rejected untyped callback syntax; second lacked read permission and did not write. The scoped-permission run wrote successfully with unused-binding warnings. Its 845423/389964/115088 exit 2 regressed gzip by 79 against the then-current checkpoint. Classifier/generated-name focused suites passed 55/28 steps. Reverted the helper and its transformations; no compiler.js or surface-helpers.js change remains. The selector experiment likewise remains reverted (107/6 passed, 115069 gzip).

Restored raw/embedded/staged expander SHA `ffceb3797a5f928df478fdc410c2717e96719e16f2f40eebdca5a31c5050cb32`, classifier `a602c4b1a48fb9750147b0599057c711cabc0fd65441343edcc69aaacf985a6e`; compiler raw/mirror input `d0cad7cb4f70746d8544602bb4712fa8a008826cecb787802e61f7c56b2c7b81`. Both edited mirrors compare equal; build exit 0. Restored combined 12 suites passed 108 tests / 28 steps, zero failed. Frozen product changes are expander-core and classifier plus exact mirrors; no tests edited. No further trials pending lead decision. BS-01 remains open; BS-02/03 focused evidence only, BS-04 matching native payload and full replays unrun, BS-05 awaits review. ST-04 unchanged.

## Intake and readback

Loaded the full S02a prompt, plan, ledger and lead size-options, plus the inherited S02 authority and existing JS/testing guidance. Input is the frozen functional S02 work on `codex/p21-a01-callbacks` at `f388e149`. `target/p21-lead/packaged.sha256` and direct hashes agree: expander `86a8ddf4…`, classifier `44402123…`, both embedded mirrors identical; native `b4ed710a…`. Input raw/min/gzip 847332/391240/115097, 409 bytes above the unchanged 114688 cap. DD-37 reference 27906 and S01 baseline 114627 are separate.

`expander-core.js:3951–3979` copies three independent WeakMap sets and repeats the same finite/unproved marking operation. `:4150–4162`, `:4324–4380`, `:4450–4457`, `:4503–4510`, `:4580–4592`, `:4989–5015`, `:5324–5367` and `:5610–5647` exercise scope copies and shadow installs; preserve independent sets, absent/empty semantics and effect invalidation. The exact-bind path at `:5616–5647` has distinct fresh generic instantiation versus ordinary contextual proof, then shared fixed registration. Inspect its aliases and typed local checks before any consolidation. Classifier fallback remains untouched until needed. S02's M6 failure was an omitted embedded expander copy; lead synchronized it and full functional gates passed. Copy/cmp every edited compiler file and mirror before tests; macro checks require matching CLI and fresh absolute cache, not cache repair. No Rust, lesson, S02b, config, metric or unrelated edits.
