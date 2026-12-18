# Slice03 B iteration08 frozen source review

Date: 2026-12-18

## Reviewed inputs and gates

Reviewed the clean assigned source worktree at commit `8a9126a62034cfd6aa81215bec5a78d1c769ce97`, tree `cf2345c1babeedeaf77d83dc0b9e35d9bbcee844`. The commit changes exactly the two iteration08-owned paths.

| Path | Current SHA-256 | Prior freeze SHA-256 |
| --- | --- | --- |
| `examples/htmx-v4-host/fixture/response-index.html` | `4bd913223143bb176c1a40d2e10337ae631dc07152b2241ea26d32b7497aa6c4` | `2070d604108da31d284b05cca8c42699ac6f3aabd6c4a158e95718c1ba2b3810` |
| `examples/htmx-v4-host/fixture/response-host.lykn` | `c5bf1197b81e630ad48b59ad62bc8e2c275a7ec2bbb7ca8b1ec5455a1454dfe6` | `a02f86c5c0f5d82777b3d198652f463d1dd99b0f76ec1f904abfa5d95923f2c9` |

Current ordinary host emission is `target/lykn/build/htmx-v4-host/response-host.js`, SHA-256 `c48f39f753b07b1afec1cc31acf7d89e7bc02dbbd01cb95d0e90f63a41eacfa9`. The seven other module emissions remain byte-identical to freeze01:

| Emitted path | SHA-256 |
| --- | --- |
| `response-candidate-esm-entry.js` | `e73f4b9c8d8df94395506c776c6a06cf7e1aeb35e2eee2ee7ba633ce9ec994a9` |
| `response-classic-entry.js` | `adec0a7ec0c5f55a2be837ad607ada2bc5bd2838a16abea743321a9a3923814a` |
| `response-prelude.js` | `7f727daaa7189daa5ce678a5b27b53bc2d807fa62af512aa6692cbf3f0f8a978` |
| `response-protocol.js` | `5ccf4f5f86714da556aa5da9935af728338b92a67a5e4b78c5ad05855e3ee12c` |
| `response-reader.js` | `ace8eee3111f22376efe52ed2fd5d69c21afc79ccff52f0c931a5b6bd1bab554` |
| `response-server.js` | `92fc0a2023b0bbde4057fcd40180582a522b04907ba62e7faf871ede98b55bad` |
| `response-upstream-esm-entry.js` | `400d42a9ae3b0e1c1ac414fdaf0e9fde72201aee5f537c5981acc7d633b4695d` |

The corrected upstream-entry digest above is from native `sha256sum`; the CC metadata transcription is inaccurate and is not used as authority. Current outputs match the frozen serve-root identities for these assets.

Read the two-file diff, full updated normal host emission, the detailed source/gate record at `/private/tmp/htmx-v4-b-intake/iter08/verification-record.md`, and the exact issued iteration08 correction. CC reports Lykn check, lint, compile, build and Deno check exit0; its Deno default lint remains exit1 with 14 unused-binding findings, preserved without suppressions. I did not rerun those gates. CRC directly ran the pinned esbuild 0.25.5 parser on final host emission with `--format=esm`; exit0, tool SHA-256 `58d144357454bca840167171380785b133b1e5e682d0c51afa8c80158bfd3f8a`, parser output SHA-256 `44cb89ed6f2c7e8cb2240617e44141a3e2a213af635c84f96436b15331529974`. ESM parsing does not establish classic script-goal correctness; that remains a later distinct check.

CRC also directly ran the pinned Deno equals-form `--rules-include=no-undef` lint on final host emission with explicit server-only config `/private/tmp/controls-a-live-root03/server-deno.json` (`{"imports":{}}`). The observed 79 diagnostics were the expected browser-global `document` references plus unused callback parameters; no other unresolved identifier appeared. The direct tool output was not retained in a separate raw log, and this review does not claim a lint exit code. This diagnostic does not replace browser execution.

No source fix, server, protocol, browser or native request was run by CRC. Root/CDC owns the next protocol, guard and IAB stages.

## Six iteration08 repairs confirmed

The two trigger targets are now `div` and agree with the unchanged server's exact target discriminator. `initial-implicit-inheritance` is bound at activation scope and emitted closures resolve it from there. The candidate unsupported-style path separately observes meta-adjusted `htmx@error`, requires zero `response:error`, one error with the exact runtime message, unchanged target and the expected error status; upstream mode still requires its native outerHTML success and zero errors. Registry mutation is a string, rejects are exact `false`, success remains `undefined`, and per-name init counts plus the late API identity are checked. The public-trigger helper now exercises connected bubbling and detached document fallback, event flags/detail/target observations, a real matching-name extension callback with zero invocations, and exact false/no count change for the cancelled call. The header case now checks saved outside-node lookups/identity, connectivity and text, along with actual normalized headers and event order. These changes remain within the two authorized files and preserve the existing cases/server predicates.

## Bounded remaining source observation

The newly registered trap callback at `response-host.lykn:231–234` increments `public-hook-count` and then calls `record` with the actual DOM `element` (`:element element`). `record` serializes its value with `JSON:stringify` (`response-host.lykn:94–100`), contrary to iteration08's scalar-only instruction for helper observations. This branch is expected to remain unreachable: the corrected helper gates require the real hook count to be zero, and an invocation/serialization failure cannot produce a successful helper record. I did not treat this negative-only diagnostic as a false-green functional result or change source. Root must make the explicit policy disposition before launch; if accepted as a disclosed limitation, require the actual public hook count zero and no `public-extension-hook` trace record in the native helper outcome.

**CRC disposition:** the six specified behavioral repairs and focused source/emission checks are clear. Root explicitly accepts the negative-only non-scalar trap record as a bounded diagnostic limitation under standing authority; it is not a source gate failure and authorizes no further source change. The actual hook counter increments before the log attempt; every accepted mode must still show hook count exactly0, no `public-extension-hook` record and no unexpected console error. No accepted identity uses a serialized Element/context. No B protocol success, immutable-root guard, browser result or S3-RF acceptance is inferred from this source review. The current B corrections are the fifth/last return; no further prompt, source edit or reset is implied. All eight S3 rows remain open.
