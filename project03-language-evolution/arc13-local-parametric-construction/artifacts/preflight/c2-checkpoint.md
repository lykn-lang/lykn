# Independent built-artifact checkpoint

2026-12-21. CDC did not rebuild compiler or packages. Drivers were authored in
Lykn, compiled by L1, and invoked the actual integrated CLI and shipped Public/
browser APIs. No mocks, Python, substitute compiler or product edits.

## C2 pair: findings reproduced, acceptance withheld

The original matrix restricted to C1/C2 plus ten prepared edges gave 26 actual
sources, 156 route observations and 58 emitted-program executions. Eleven
route oracles failed: nine substantive mismatches below and two ABI-source
interop-macro admission failures. No candidate acceptance follows.

All 41 built inputs (CLI, config, Public and browser files) were identical in
`target/acceptance/c2-before.json` and `c2-after.json`. CLI SHA-256:
`a75e77d5ac1e526a86066c5b00040e9ffe08dc0431dc7b457efc5762362e0c54`.
Public expander-core SHA-256:
`827c75f1d470bbada901a03160e74a93438911693d5ac573e6eff1e8b6e40dbc`.
Exact sources, primary errors, commands and execution results live in
`target/acceptance/c2-independent/observations.json`.

1. Public/browser accepted a Result binding whose only reachable cond result
   was Ok 42. The false Err branch incorrectly supplied E. The emitted program
   was exactly a false conditional selecting Ok, confirming that branch could
   not contribute runtime evidence. Native rejected with “conditional has a
   normal path without a value” despite the explicit :else. Five route
   mismatches across the two policies.
2. Public/browser rejected the incompatible payload in the dead else of a
   typed cond whose first test is true. Native admitted and ran it. Two route
   mismatches. The tested :else syntax is the documented Guide00 cond surface.
3. In the original None conflicting-context cell, native check exposed the
   payload conflict, but native compile/strip reported only that the initializer
   had no checked construction evidence. The incompatible Some payload was
   masked by a generic evidence failure. Two primary-category mismatches.

Literal true/false if reachability, typed and nested if reachability, ordinary
matrix constraints and the explicitly held non-strict route otherwise behaved
as expected in this population. These observations do not cover C3 native.

## ABI helper correction and artifact-change discipline

The original ABI source used js:typeof, which is a macro held in generic modules.
The helper now checks the real owner token's Symbol prototype directly via the
host, retaining the same identity/descriptor/erasure observation. This was a
research-source correction, not attributed as a product failure.

Its immediate rerun observed six passing routes and four executions, but the
Public expander changed during that rerun. The before/after manifests preserve
that change (`33ce5c96...` to `58c8750b...`); this rerun is not accepted as a
stable pair result.

## Later Public-only C3: independently reproduced

After the parent froze the Public build, the complete original 24-cell matrix
and ten branch/ABI edges passed: 34 sources, 102 route observations, 46 actual
successful executions and zero failed oracles. This includes 68 strict Public/
browser semantic outcomes and 34 separate intentional non-strict rejections.
The cond reachability and missing-E findings are repaired on this Public set.
The corrected ABI source now runs and verifies its exact seven output lines.

All 40 actual Public/browser/config file hashes were byte-identical before and
after in `target/acceptance/public-c3-before.json` and `public-c3-after.json`.
Raw receipt: `target/acceptance/public-c3-independent/observations.json`;
command log: `target/acceptance/public-c3-independent.log`. This is independent
Public evidence only. Retain it at final review only if the relevant final
artifact hashes match. Native C3, final source review, full gates, Book and
pair-level acceptance remain pending.
