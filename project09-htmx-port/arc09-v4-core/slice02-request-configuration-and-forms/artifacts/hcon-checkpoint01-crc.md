# CRC receipt: S2 pure HCON checkpoint

Reviewed immutable source commit `d3d4be70f3fdd580e265da0b0dfcd9c53f118c91` on `codex/project09-arc09-core` (base `4bcdf3c1daac66335659d953bbf94ebe75fd31c8`). The commit contains only `lib/htmx/v4-hcon.lykn` and `test/htmx/v4-hcon_test.lykn`. At receipt creation, the worktree has a later in-progress modification to `lib/htmx/v4-runtime.lykn`; HCON files remain at the hashes below.

## Inputs and artifact digests

- Frozen upstream repo: `/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream`, HEAD `b3ad39a947fe6ee48dd5e9958959e24964dac430`.
- Upstream implementation: `src/htmx.js`, SHA-256 `479f2bebbfaae2d6d20579b21adc38fdfcd21215842fa4faa78180764265095b`.
- Upstream HCON corpus: `test/tests/unit/HCON.js`, SHA-256 `45523ed2fefa4da43d9fa49436fe3874775d3c71653bf2650369157eca66ea0b`.
- Lykn helper `lib/htmx/v4-hcon.lykn`, SHA-256 `9c3408e663feda67a0a8ad583ac5b92d9fd01ca4f7bf85669a0ea833b3b73cf4`.
- Lykn tests `test/htmx/v4-hcon_test.lykn`, SHA-256 `21773357502f35760f0075701c755876c0f2dac8af617e897ce2e2dbd0433a52`.
- Emitted helper `target/lykn/build/htmx/v4-hcon.js`, SHA-256 `1e698fdc7fa0227fb518c0d000ad78ab8f4ea3612d62fa8e439c0e78eaa252c7`.

## Census disposition

The finite HCON static population is 77 source case declarations in `v4-static-case-census.txt` / upstream `HCON.js`; these are not 77 independent runtime claims. The CC mapped 72 ordinary cases to 12 Lykn test forms and explicitly retained 5 pollution-key cases as source-only guards (no runtime exploit claim): parse `HCON.js:86,92`; merge `HCON.js:424,430,436`.

Ordinary parse cases: `HCON.js:5,10,15,20,25,31,37,42,47,52,58,64,70,76,81,98,103,109,115,120,127,132,137,142,147,152,157,162,167,172,177,182,187,192,197`; covered by the Lykn parse discriminator, scalar/quoting/JSON, nested/false, hyperscript literal, falsey/empty and JSON fallback tests.

Ordinary split cases: `HCON.js:209,213,217,221,225,231,235,239,243,249,253,259,263,269,273,279,283,289,293,300,307,317`; covered by the two Lykn split tests for simple/empty delimiters, protected commas, quote/bracket/paren/hyperscript combinations, realistic inputs and unbalanced bracket behavior.

Ordinary merge cases: `HCON.js:328,335,340,349,354,361,366,374,384,389,394,399,407,412,417`; covered by three Lykn merge tests for identity/mutation/shallow overwrite, recursive merge/type clashes/arrays, and non-plain objects/string sources.

## Review and verification distinction

Independent static review compared the Lykn source and emitted JS against upstream `src/htmx.js:3–86` and the mapped corpus. No concrete semantic mismatch was found. In particular, emitted `!(value == null) && value.constructor === Object` matches the upstream optional-chain plain-object test for null/undefined, and `Object.defineProperty` preserves computed own data properties (including `__proto__`) before the upstream merge guard skips pollution keys.

The CC-executed logs under `target/lykn/arc09-s02/` report `lykn check` exit 0, `lykn lint` exit 0, and real wrapper `lykn test test/htmx/v4-hcon_test.lykn` exit 0 with 12/12 passing. I read the retained logs but did not rerun the mutable worktree or claim independent test reproduction. HCON checkpoint acceptance is limited to this unit and its 72 ordinary / 5 source-only dispositions; it does not accept request integration, package graph, remaining RFs, or native/browser behavior.
