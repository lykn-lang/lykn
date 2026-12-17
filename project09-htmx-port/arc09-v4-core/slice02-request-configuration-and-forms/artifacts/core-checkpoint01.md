# Initial core syntax and cold-import checkpoint

2026-12-17. Producer: sole source CC
`/root/htmx_v4_cdc/v4_a09_s02_cc`, explicitly GPT-6 Luna/high.
These are initial implementation checks on uncommitted runtime/docs atop HCON
commit `d3d4be70f3fdd580e265da0b0dfcd9c53f118c91`, not the final S2 candidate.
CDC retained the bytes and read the logs; CRC has not accepted this checkpoint.

[Archive](core-checkpoint01.tar.gz), SHA-256
`9dd3e710aa8d7568813cccebeb327799f39dcbea739f5847ab66cf401dc0d527`.
It preserves `target/lykn/arc09-s02/attempt02/` with exact current source,
built five-module graph, nonserved parser outputs, direct compile output and
focused logs, plus the earlier named failure logs and retained source/emission.
Native `tar` and canonical copy `cmp` exited0. Tool caches are excluded.

## Actual failures and retained limits

1. Existing `lykn test test/htmx/cold-import_test.lykn` exited1 because the new
   selector code's generated dependency contained `result.value = if (...)`.
   `cold-import-current.log` retains the actual Deno syntax error at line246.
   The failed built runtime survives as `v4-runtime-failed-syntax.js`, SHA
   `26516f0458a8bd25000ea163611ace99f6a0ae370baafbe9468d6e69b8246961`.
   Exact source8d3ad4c9 bytes were not saved before correction and are unavailable;
   its reported hash was
   `8d3ad4c981253a8a12f1813184c834e1f822f0d0ac2b105a702aab40c23d27bd`.
   Direct compile snapshot JS is separately retained; do not equate its bytes
   with the actual wrapper-built dependency or reconstruct missing source.
2. The second focused test also exited1 with the same error because it rebuilt
   only the test source and reused the stale dependency. Its complete
   `cold-import-repair01.log` is retained. This was not a test of corrected code.
3. After actual `lykn build`, the next focused test exited1 on a different
   generated syntax error: the authored `("checked" in input)` form emitted
   `("checked")(in,input)`. The exact source before this correction survives as
   `v4-runtime-before-operator-fix.lykn`, SHA
   `be440d191f880db6f7ad9ccd4ca753ad353395fa5cb809a9a81bec37ade6e83d`;
   failed emitted runtime SHA
   `a80488c435f07e11b8aa94a20f243119635df8a1947d78027db0b5ef183c1f5c`;
   complete `cold-import-rebuilt01.log` SHA
   `074ccdb9863a3f596e94cf143a363e5877fe7cb216781f8cf2a3e8b0e784744c`.

The CC corrected surface forms, using ordinary branches for reset expressions
and native `Reflect.has` for property-presence semantics. No compiler or emitted
JS was patched. Missing earlier source remains a provenance gap. Subsequent
probes snapshot their exact inputs before execution rather than waiting for
failure. Ordinary source check/compile/lint success alone did not establish
that the earlier generated JavaScript was syntactically valid.

## Focused successful attempt02

| Input/output | SHA-256 |
| --- | --- |
| runtime source | `274d59c7fcdc3ffc9ebc698bfdf0b58c22ae3e4976ed800481ea0121a8c7c986` |
| README source | `e85900746de6da3ecbeeff60694d54a704929af058239a1903c86c2e0f78ec2d` |
| existing cold-import test source | `bec77b9f7a8c3f1428b3391185698835edd128a1abb5085ea8a587a46ac27699` |
| built browser.js | `ccf1fb788a58ef218eff56f3c04b8821a9b69a6b9337f94b3a0a17032492673c` |
| built mod.js | `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc` |
| built runtime facade | `fc8d13c312f10b291d9fbe8f11db534a18040c6082c3ee2a6a04fdffd9a97764` |
| built v4-runtime.js | `2f9c964b86460a386f0dfcf9bf17bb6182a2c8c8d78262d9507025d5e96d9eb5` |
| built v4-hcon.js | `1e698fdc7fa0227fb518c0d000ad78ab8f4ea3612d62fa8e439c0e78eaa252c7` |

CC reports actual focused check/compile/lint/build exits0. The retained compile
log contains seven unused-binding warnings; they were not erased or treated
as proof of runtime reachability. After actual dependency rebuild, the pinned
native esbuild0.25.5 (verified SHA58d14435…bfd3f8a) parsed all five real modules
in nonbundle mode, exit0. Its log SHA is
`9b657bc914ee15c6ec4ae3e667d1b7de850782f2fda6fa7cc81607b743c08cc2`.
Those parser outputs were not served.

Only then, the existing real cold-import test passed1/1 with completed exit0;
log SHA `612b18d22280fd2aa0157d95fc7206ca88e28f24cebfdeddb1b2a0f69690f1b9`.
This is the actual local built graph's browser-safe import/shared-runtime test,
not a fresh staged consumer or a browser request/form test. No final full
`make check`, complete fixture composition, package/dist or IAB result follows.
All eight RFs remain open. Root retains IAB ownership; final integrated gates
and independent CRC review remain required.
