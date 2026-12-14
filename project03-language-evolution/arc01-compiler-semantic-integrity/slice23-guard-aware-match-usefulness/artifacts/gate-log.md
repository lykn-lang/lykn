# Slice 23 CC gate log

## Canonical source gate with absolute caches

Unmodified command `make check` in `/private/tmp/lykn-p03-a01-s23-source`;
exit 2. Environment: `PATH=/Users/oubiwann/.cargo/bin:/private/tmp/lykn-p09-s01-tools.ehSZ5Z:$PATH`,
`DENO_DIR=/private/tmp/lykn-p03-a01-s23-source/target/cc-evidence/deno-absolute`,
`XDG_CACHE_HOME=/private/tmp/lykn-p03-a01-s23-source/target/cc-evidence/xdg-absolute`,
`LYKN_TEST_DENO=/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno` (Deno 2.9.6).
The absolute isolated cache run resolved the earlier syntax-check setup error.

Passed: dependency check, cited-path check (64 documents / 601 historical
citations accepted), release build, Clippy, formatting, syntax check for all
21 files, Lykn source lint (231 files, no findings), fresh artifacts/package
build. `test-rust` exited 101 and caused `make check` exit 2. In the 262-test
`lykn-cli --bin lykn` population, 261 passed, 1 failed, 0 ignored, 0 filtered;
the sole failure was
`plugins::package::tests::generated_package_runtime_denies_ungranted_resources_and_accepts_scoped_grants`.
The test's real Deno child attempted the already explicitly scoped
`Deno.listen({ hostname: "127.0.0.1", port: 0 })` and received
`PermissionDenied: Operation not permitted (os error 1)` from the OS sandbox.
The other workspace test outputs were not all retained in this tool response;
the overall Cargo workspace result was failure in this one test. No test was
skipped, changed or granted extra Deno permissions. A focused escalated rerun
of that real test and, if admitted, the unchanged full gate are pending sandbox
approval.

## Focused Rust red/green

Toolchain: Rust 1.97.0, `/Users/oubiwann/.cargo/bin/cargo`; source worktree
`/private/tmp/lykn-p03-a01-s23-source`; dependency resolution offline.

Before the production change, ran
`cargo +1.97.0 test -p lykn-lang --offline analysis::match_check::tests::test_guarded`.
Exit 101 was expected: 3 selected, 1 passed, 2 failed, 1297 filtered. Both
failures were false `unreachable match clause` warnings for
guarded `Some` → unguarded `Some`, and guarded `Some` → guarded `Some` →
unguarded `Some` with `None` fallback.

After the production change, ran
`cargo +1.97.0 test -p lykn-lang --offline analysis::match_check::tests`.
Exit 0: 19 passed, 0 failed, 0 ignored, 1281 filtered. The test set includes
the two red tests, an unguarded `Some` followed by a guarded `Some` asserting
the exact Warning diagnostic (severity, original message, later clause span,
and original suggestion), existing unguarded duplicate-warning behavior, and
the existing guard-only non-exhaustive Error. The filtered integration targets
each selected zero tests; this command proves only the match-check unit tests.

## Frozen native CLI and runtime controls

Fixtures were read and invoked in place from the planning Project11 audit at
`project11-adt-research/arc01-adt-capability-audit/slice02-exhaustiveness-audit/artifacts/cc/fixtures/`;
they were not copied or modified. SHA-256 identities:

| Fixture | SHA-256 |
| --- | --- |
| `guard-fallback.lykn` | `91f529fd5e7a7bfaa150e5618160337eb46e4eac592a55f399694d689ddd0b28` |
| `guard-only.lykn` | `fb09ef204f1a54613b080a37c26d65f8630c1dfba5d35c2b1cf8f16f2812375d` |
| `duplicate.lykn` | `b14d0bb063fc4548ab626164075c89a0b04804f17fa6916114f8201e84233c63` |
| `structural-wildcard.lykn` | `30e30c3846637170e20e6229c2597e3d84f42a2c0e5979f16f45447f0f87f14e` |
| `structural-only.lykn` | `220ae2b5c1fcbfd0aceb4d6efe0c539100eaaafd1e67705d5347d6354dcfb758` |

Candidate `target/debug/lykn` results:

| Fixture | `check` | `compile` / diagnostics | Real Deno runtime |
| --- | --- | --- | --- |
| guard-fallback | exit 0, “ok (2 top-level expressions)” | exit 0; only three existing unused-binding warnings; no unreachable warning | Deno 2.9.6 exit 0, stdout `fallback\n` |
| guard-only | exit 1, missing `(Filled _)` non-exhaustive Error | exit 1, same missing `(Filled _)` Error | not run (compile rejected) |
| duplicate | exit 0, “ok (2 top-level expressions)” | exit 0; `4:3` original unreachable Warning plus three unused-binding warnings | Deno exit 0, stdout `first\n` |
| structural-wildcard | exit 0, “ok (1 top-level expressions)” | exit 0; unchanged `3:3` unreachable Warning | Deno exit 0, stdout `other\n` |
| structural-only | exit 0, “ok (1 top-level expressions)” | exit 0, no diagnostics | Deno exit 1 with `match: no matching pattern` throw |

For preservation, the frozen baseline CLI at
`/private/tmp/lykn-p11-warning-preflight.hsjeTL/source/target/debug/lykn`
compiled guard-fallback and duplicate. `cmp` of baseline versus candidate JS
returned exit 0 for both. The only expected diagnostic delta is the false
guard-fallback unreachable warning; duplicate remains warned. This establishes
these two generated programs did not change, and their real Deno outputs remain
fallback/first respectively. It does not establish structural exhaustiveness;
those observations remain controls held for later work.

## Initial canonical source gate attempt

Command: `make check` in `/private/tmp/lykn-p03-a01-s23-source`.
Environment: `PATH=/Users/oubiwann/.cargo/bin:/private/tmp/lykn-p09-s01-tools.ehSZ5Z:$PATH`,
`DENO_DIR=target/cc-evidence/deno` (relative path),
`XDG_CACHE_HOME=target/cc-evidence/xdg`, `LYKN_TEST_DENO` unset. Exact Deno
binary on PATH reported `deno 2.9.6`. Exit 2.

Completed before failure: dependency freshness (up to date), cited paths (64
documents, 601 historical citations accepted), release build, Clippy and format
check all passed. `make lint` then failed during Lykn syntax checking at
`test/surface/func_test.lykn`: `Deno subprocess closed unexpectedly (empty
response) at 0:0`, with source context `packages/testing/mod.lykn:19:1`.
Direct `bin/lykn check test/surface/func_test.lykn` under the same environment
also exited 1 with the identical error. No source/tool repair or bypass was
attempted. Root subsequently reproduced the command successfully using an
absolute isolated DENO_DIR and fresh XDG cache; CC will re-run the unchanged
canonical gate with an equivalent absolute isolated cache. This failed attempt
remains preserved and is not represented as a passing check.

## Final canonical source gate and Book fence limitation

After the OS sandbox denied one real loopback test, the exact focused test was
rerun with the approved narrow escalation and passed 1/1 (261 filtered). The
unchanged `make check` was then rerun in `/private/tmp/lykn-p03-a01-s23-source`
with `PATH=/Users/oubiwann/.cargo/bin:/private/tmp/lykn-p09-s01-tools.ehSZ5Z:$PATH`,
`DENO_DIR=/private/tmp/lykn-p03-a01-s23-source/target/cc-evidence/deno-absolute`,
`XDG_CACHE_HOME=/private/tmp/lykn-p03-a01-s23-source/target/cc-evidence/xdg-absolute`,
and `LYKN_TEST_DENO=/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno` (Deno 2.9.6).
Exit 0; full output is preserved at
`/private/tmp/lykn-p03-a01-s23-source/target/cc-evidence/make-check.log`.
It reports 262/262 CLI binary tests, 1300/1300 Lykn language tests, 1711/1711
Deno tests across 76 steps, and 485/485 documentation tests, all passing;
build, Clippy, formatting, citation, syntax, lint, and package stages also
passed. This is the contributor gate, not a claim about user-facing Lykn
workflow.

The first focused Book run retained explicit `@lykn/consl` imports and nearby
`text` fences for shown output. The real source command
`target/debug/lykn test --docs <absolute-book-path>/src/part2/chapter10/4-guards.md --fence lisp`
exited 1: the focused population generated 3 fences with 0 skipped. The
observed failure included `SyntaxError: Cannot use import statement outside a
module` for import-bearing positive examples; the output `text` fence was
interpreted as expected console output and failed. The preserved raw per-fence
transcript is unavailable, so the exact number of passed versus failed fences
in this initial attempt is not claimed. No skip, fake runner, or test
suppression was introduced.
The final chapter retains `consl` imports and reports observed output in prose.
Its final 3/3 fence success is limited to compile-string assertions; native
candidate CLI checks and Deno runs separately establish actual diagnostics and
output.

The imported-module doctest limitation matches the existing owner record in
Project09 Arc08 S05 `closing-report.md` lines 62–66 and
`artifacts/reproduction.md` line 71; that project was not modified.

## mdBook rendering and serve

Book worktree: `/private/tmp/lykn-p03-a01-s23-book`. The first real
`mdbook build --dest-dir target/cc-book-build` exited 101 because mdBook could
not find configured `mdbook-epub` on PATH. Retrying with the assigned toolchain
bin directory on PATH also exited 101: the EPUB plugin attempted to fetch the
Creative Commons badge from `i.creativecommons.org`, and DNS was unavailable;
its subsequent missing downloaded-asset error prevented the all-renderer build.
No Book config or renderer was changed to suppress that stage.

The real command
`PATH=/private/tmp/lykn-arc08-book-baseline.snbNbOvZ/toolchain/bin:$PATH /private/tmp/lykn-arc08-book-baseline.snbNbOvZ/toolchain/bin/mdbook serve --dest-dir target/cc-book-serve --hostname 127.0.0.1 --port 38123`
started successfully after the required local listen approval. mdBook wrote the
HTML output to `target/cc-book-serve/html` and reported `Serving on:
http://127.0.0.1:38123`. The stable §4 URL is
`http://127.0.0.1:38123/part2/chapter10/4-guards.html`. The rendered page exists
and includes the fallback output prose and exact `10:3: warning: unreachable
match clause` prose. mdBook also reported that the installed Mermaid
preprocessor was built against 0.5.0 while the runner is 0.5.4; HTML rendering
still completed. Root's actual in-app observation found the §4 heading, pinned
setup link, Lunch fallback, guarded-only `Filled` negative, and Apple warning /
`first gala` example clear and cleanly rendered. This records reader
observation, not human acceptance.

The unchanged full build was then retried under `require_escalated`, allowing
its existing EPUB renderer to fetch the badge. It exited 0 and rendered both
EPUB and HTML to `target/cc-book-build/{epub,html}`. The earlier sandboxed
failures above remain recorded as failed attempts; the final configured build
passed. The separate served HTML preview remains available for independent
review at the URL above.
The stable §4 URL returned HTTP 200 in a narrow approved local request. A
sandboxed curl was denied loopback connectivity; the elevated request confirmed
the same live server/page. Root independently observed this URL in the in-app
reader, covering the §4 heading, setup link, fallback result, negative example,
warning and runtime example. This was a rendered-page observation, not human
acceptance.
