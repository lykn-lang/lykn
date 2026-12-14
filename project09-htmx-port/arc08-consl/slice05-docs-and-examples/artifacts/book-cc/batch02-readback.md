# Book CC batch 02 intake and readback

## Assignment and ownership

Read the complete `cc-prompt-iteration06.md` plus retained Book `AGENTS.md`, slice plan and ledger. Assignment is same GPT-6 Luna/high implementation context, planning revision `013c2374`; Book worktree `/Users/oubiwann/lab/cnbb/lykn-project09-arc08-slice05`, branch `codex/project09-arc08-slice05-consl-docs`, base HEAD `c76ab7102edd63fbdada648d5b9f1687f030c7dd`. The previously completed sixteen paths are returned to the main CC and are not in this batch. This batch owns only the following eight paths; all were clean before edit and were read in full (549 total lines):

1. `src/part2/chapter4/1-bind.md` (85 lines)
2. `src/part2/chapter4/3-scope.md` (82 lines)
3. `src/part2/chapter4/4-global-scope.md` (48 lines)
4. `src/part2/chapter4/5-shadowing.md` (27 lines)
5. `src/part2/chapter7/1-func.md` (93 lines)
6. `src/part2/chapter7/3-fn-lambda.md` (76 lines)
7. `src/part2/chapter7/4-closures.md` (59 lines)
8. `src/part2/chapter7/6-parameters.md` (79 lines)

The Book tree has other contributors' changes. Do not overwrite/revert them. No index, commit, shared build, other Book path, source/config, integration, remote or publication action is authorized.

## Applicable contract and recipe readback

Retain the completed source-skill normative read from batch 01 (same exact Luna context and language pin `946f61ab31b5a37150b95239f9683890fe0fdc3d`), including default-import and typed-function rules. Ordinary console examples receive one top-level `(import "@lykn/consl" consl)` per independent runnable fence/module and rename only ordinary calls. Do not pull imports into inner lexical scopes. Keep each lone call and all branch, function, return/void, default/rest/destructuring and effect structure. In `4-global-scope.md`, the fence intentionally teaches ambient host globals: retain `(console:log "hello")`, explicitly identify it as a native host specimen, and explain that ordinary `consl` use is an imported module binding rather than a global.

In `3-scope.md` and `4-closures.md`, preserve the existing `make-greeter`, `hello`, and `howdy` definitions and replace only their two output forms with formatter-first `consl:log-lines-with` over two zero-argument callback values. This invokes each closure at its output point, preserving order and lexical captures. Keep the branches in `3-scope.md` separate. In `5-shadowing.md`, replace the four consecutive pure scalar outputs with one `consl:log-lines` array in existing order: `(double-it 5)`, outer `x`, the scoped local calculation, outer `x`; expected values are `10, 10, 11, 10` with no scope leak. In `6-parameters.md`, retain `log-all` as one variadic native call with `level` and the `messages` array as its two arguments. Refresh paired JavaScript displays affected by imports/helper calls from actual compiler output (or mark a deliberately partial display as abridged).

## Staged package and consumer route readback

The reusable root-preflight fixture under `artifacts/root-preflight/fresh-consumer/` supplies actual `project.json` mapping:

```json
{"imports":{"@lykn/consl":"./target/consumer/package/mod.js"}}
```

The currently staged real package at `/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc08-slice05/target/lykn/dist/consl/` has `mod.js` SHA-256 `cabc519aaadb41d64d067c3b693023b433bf28971de6d0d51a90a3af48aa468f`, equal to the accepted Slice03 module identity. Runtime checks will copy that package into an isolated consumer cwd and use this retained metadata-derived import map. Original source snippets will be recovered exactly from Book `HEAD` (`c76ab71`); candidate snippets will be taken from the changed fences. Execute both original and candidate closure and shadowing snippets as real Lykn modules through the actual CLI and compare native stdout. No logger/global replacement, fake harness, or standalone JavaScript implementation is used.

The focused lisp-fence gate will run from an owned `/private/tmp` cwd with no `project.json`, using the actual built CLI and Deno2.9.6 path from batch01. Capture the full output and distinguish compile-fence evidence from the separate staged-package runtime probes. Final hashes and transcripts go to `artifacts/book-cc/batch02.md`; work remains producer-attested for the independent reviewer.

## Pre-edit SHA-256 (assignment order)

```
d965c16cde27f1026a6980cfd42bbff0d696d1bbc3ba14cf7ec69776d0dc4e0e  src/part2/chapter4/1-bind.md
9b531009547ae3a136a7cd9c6607ad0e92db608812e34ee1d99c83894621ef0b  src/part2/chapter4/3-scope.md
aa210519bd0da87edcab32f2e7415fc691fa522d5ab86271fb38bd9c72012066  src/part2/chapter4/4-global-scope.md
bfac11c33b37aee84a4b7aeb22a02d35c86ca36f1e7194650799789223405eab  src/part2/chapter4/5-shadowing.md
1a00628b966b21d477f2f846b50e256eb2e17d8bf3d56b40ad4a0e0ebcb20a33  src/part2/chapter7/1-func.md
3b4fe9f83ac239fa22031475a3104f21f13b0a96691ffd92349d9b13fada187f  src/part2/chapter7/3-fn-lambda.md
43bcb82814289fd53fc0651a28854b235e70f2f3c4947a3415231f054e3d783f  src/part2/chapter7/4-closures.md
b1d953fab835943a8d7bea7787199a6d9a1dd6707ca859d94fa4e9fde84b277b  src/part2/chapter7/6-parameters.md
```
