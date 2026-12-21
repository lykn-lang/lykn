# L2 final verification receipt

2026-12-21. Compiler `c11e41bf88dc3ad737304cb107819621aca9a437`.
Book `60da4c0a275446f087259f9fd9a839067c890d35`. The target is
private local acceptance. All replay helpers were written in Lykn.

| Check | Result |
| --- | --- |
| Compiler `make check` | Exit 0 on the final source. Build, lint, Rust and JS tests, 1,848 JS tests with 121 steps, and 495 documentation tests passed. |
| Workspace and `lykn dist` | Staged five packages. Both runs passed 70 inputs across native check, native checked emission, native stripped emission, strict Public, and browser. All 350 observations per run agreed byte for byte. |
| Classic bundle and declarations | 70 browser cases agreed when run against the actual classic script in fresh Deno processes. Deno checked all eight emitted declarations. |
| Independent replay | 34 sources, 204 observations, 92 executions, zero failures, 41 build input hashes unchanged. Includes all 24 original cells. |
| Book build checks | 15 build-tool tests passed. mdBook 0.5.4 and mdbook-epub 0.5.4 produced HTML and EPUB. The EPUB archive integrity and new chapter content passed. The Mermaid preprocessor reported its existing version warning. |
| Book code and in-app review | §10.2 passed five fences and §10.8 passed twelve, with expected-failure examples replayed separately across compiler routes. In the in-app browser, opened §10.8, inspected the callable example and its two `None` outputs as described in prose, navigated to §10.2, and verified the rendered monomorphic `Reading` example and §10.8 cross-link. |

The [arbiter replay](replay/construction-observations.json) is the shared
workspace and staged receipt, SHA-256
`c1cfb3d3ba54d435a9704012158a11484572b8b5093ed95e053df1b5c7a79898`.
The [independent review](../cdc-verification.md) has its own
[observations](replay/independent/observations.json).
See the [replay instructions](replay/README.md) for the actual commands.

## Browser measurement

The unchanged full DD-37 measurement used Deno 2.7.7 on Apple arm64,
locked esbuild 0.27.4 and astring 1.9.0.

| Checkpoint | Gzip bytes | Margin under 98,304 bytes |
| --- | ---: | ---: |
| L1 | 92,144 | 6,160 |
| First Public construction | 93,629 | 4,675 |
| Corrected nested and branch checkpoint | 94,724 | 3,580 |
| Final | 95,848 | 2,456 |

Final raw size was 720,296 bytes and minified size was 332,359 bytes.
The classic script SHA-256 was
`c870c8a73a34376631946d62b3a0c7e7d32f592403a9d02a73517672552023fe`.
The packaged-size audit is [queued](../../artifacts/browser-packaged-size-backlog.md).

## Corrections verified before close

The initial joint candidates exposed dead-branch facts, lost argument
context inside ordinary expressions, and native checked output looking up
lexical `T` or `E` as runtime types. The final candidate passes those cases
and preserves nominal and fixed-field guards. Separate replay controls cover
malformed annotations, monomorphic constructor and function compatibility,
macro-generated declarations, and unwarranted dynamic escapes.
