# CC release replay

Compiler `lang/.worktrees/0.6.x` at `64b8b2e859025187076cbbf4c512f459c1f7626c`, clean release tree. Book main `9c769baf`. Used the existing release CLI and staged distribution map, with Deno 2.9.6. No shared product was rebuilt.

The [Project03 verifier](../../../../../project03-language-evolution/arc13-local-parametric-construction/artifacts/preflight/verify-candidate.lykn) ran C3 against 24 constructor/context cells and ten branch/ABI cases. The 24 cells comprise 17 accepts and seven static negatives. The combined run recorded 204 observations, 92 successful emitted-program executions and zero failed observations. Native check, checked and stripped, strict Public and browser are separate routes. Non-strict Public recorded 34 expected generic-boundary rejections. Browser here means the module API under Deno, not a browser page.

[Raw observations](release-observations.json.gz) retain commands, diagnostics, outputs and verdicts. [Comparison](compare.lykn) against the [accepted observations](../../../../../project03-language-evolution/arc13-local-parametric-construction/artifacts/replay/independent/observations.json) matched 34 sources and 204 route categories, compile statuses, run statuses and stdout. Diagnostic text and locations are retained in the raw receipts and were not required to be identical. [Logs](compare.log) and [run summary](release.log) record the result.

## Declaration replay and finding

The older L1 lessons replay produced 54 sources and 285 routes, with 38 emitted declaration files checked by Deno. Its historical inspector exited 1. The old expectation that generic declarations emit no JS is superseded by L2 runtime owners. Several Book fence positions have changed. The [raw replay](l1-replay-observations.json.gz) and [inspector output](l1-inspect.log.gz) preserve these failures. The [first attempt](l1-first-attempt.log.gz) also lacked the compiled Public helper. Two macro probes failed with OS error 1 in the sandbox. A direct authorized outside-sandbox retry checked and compiled both, with `macro-binding` printing 42 and `macro-before` producing no output. The latter now agrees with the accepted unused-macro positive.

One issue remains in the declaration-only L1 control `two-same-cases`. Native output runs successfully, while strict Public and browser each emit two top-level functions named `Value` and Deno rejects the resulting module with a duplicate-identifier SyntaxError. The [source](duplicate-declarations.lykn), [Public output](duplicate-declarations-public.js), [browser output](duplicate-declarations-browser.js), [native output](duplicate-declarations-native.js) and [Public](duplicate-public.log), [browser](duplicate-browser.log), [native](duplicate-native.log) runtime logs preserve the evidence. Adding actual qualified construction of both owners produced `42 tea` on all three routes. This issue concerns unused generic declarations with repeated case names across owners. It is outside the 34-case matrix and prevents claiming complete declaration-route parity. Independent disposition is required.

## Reproduction

From the release scratch directory `target/p11-a04-accept/cc`, the existing Project03 Lykn generators created `target/matrix/cases.json` and `target/acceptance/edges.json`. The compiler built `target/verify-candidate.js` and `target/compile-public.js`. With `SRC` set to the absolute release checkout and system Deno on PATH, the direct invocation was

```sh
deno run --cached-only --no-config --allow-read=target/matrix/cases.json,target/acceptance/edges.json --allow-write=target/acceptance --allow-run="$SRC/bin/lykn",/opt/homebrew/bin/deno target/verify-candidate.js "$SRC/bin/lykn" "$SRC/target/lykn/dist/project.json" release C3 all
```

The L1 replay used the Project03 `lessons.lykn` and `inspect.lykn` against the same release and paired Book in separate scratch. The declaration-only source was compiled with the native CLI and with `compile-public.lykn` in `public-strict` and `browser` modes, then each generated module was run with `deno run --cached-only --no-config`. The failing outputs are attached above. No source changes or Git writes were made.

## Cause and proposed repair

In `packages/lang/surface-type-context.js` on release/0.6.x at the pinned
commit, `activateQualifiedDeclarations` builds `active` from qualified
call, value and pattern requests (lines 1350–1358), plus explicit type
exports. The replacement loop (1486 onward) skips owners outside that set.
`classifier.js` at 1973–2037 first builds legacy flat case forms and
records a deferred namespace emitter. With neither owner referenced,
both flat `Value` functions survive in Public output. The checked native
route emitted a runnable module for the same source. This is the
observed Public/browser emission failure, independent of type inference.

The repair candidate is to activate admitted local parameterized
declarations for namespace emission even without a qualified use, while
retaining the existing module, export and legacy compatibility rules.
Validate declaration-only duplicate names across distinct owners, a
single unused owner, mixed used and unused owners, zero-field cases,
legacy flat constructors and exports. Replay the 24 contexts and full
route matrix after the change, including execution of declaration-only
outputs. No product repair was made during this review. The CC evidence
supports the 24 construction contexts and their diagnostics, with a
held declaration-emission parity finding for the coordinator's PA-04/07
disposition.
