# Independent exhaustiveness replay

**Attribution:** Luna 6/high independent reviewer, 2026-12-14. This record is independent of the CC execution and of the root in-app browser observation.

## Assignment and source identity

Reviewed Project11 / Arc01 / Slice02, bounded to exhaustiveness across the frozen compiler routes. The authorized source is `/private/tmp/lykn-project11-exhaustiveness`, branch `codex/project11-exhaustiveness-audit`, commit `904b13a5a8564793f2c248461407a534db5e0a64`. At intake, the tracked tree was clean; all generated reviewer outputs below stayed under ignored `target/reviewer/`. No source, fixture, plan, Git identity, build or dist file was edited by this reviewer. No commit, integration, publication or release action occurred.

The independent CLI was freshly built offline and locked:

```sh
env CARGO_TARGET_DIR=target/reviewer/cargo cargo +1.97.0 build --manifest-path Cargo.toml --offline --locked -p lykn-cli --bin lykn
```

Exit 0. Reviewer CLI SHA-256: `adb6938cb8868830ae3e7d5dd16a07fe1327ff3f74c30252d290e1e014b15c06`. Rust and Cargo were 1.97.0 (`rustc 1.97.0 (2d8144b78 2026-07-07)`, `cargo 1.97.0 (c980f4866 2026-06-30)`). Deno was 2.9.6, SHA-256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.

The 23 frozen `.lykn` inputs were consumed from `target/cc/cases/`. The SHA-256 manifest is `target/cc/fixture-sha256.txt`, SHA-256 `5cdfb9537a4abf8b0bd12ef50e0eda183d8b3d5ba97be23bfe04a9cb9dc87dc8`. Each route-specific driver was authored in Lykn, compiled by the real pinned CLI, and retained only under ignored `target/reviewer/`; no Python, handwritten JavaScript research driver, mock or fake service was used. For public and staged API compilation, the generated JavaScript was byte-identical across all 23 fixtures for direct source vs staged package, staged package vs browser package compiler API, and direct source vs browser package compiler API (`cmp`: 23/23 identical for each pair).

## Route map confirmed against source

- `crates/lykn-cli/src/main.rs:620-660` sends `lykn check` to `compile::check_strict`; `crates/lykn-cli/src/compile.rs:104-116` sends that to `prepare_source` and drops the successful analyzed unit. `prepare_source` reads, expands, resolves, validates, classifies and calls `analysis::analyze` (`compile.rs:118-145`). Check is semantic; its success output does not print retained warnings.
- `analysis/mod.rs:164-205` collects direct types, then calls `form.check` once for each top-level `SurfaceForm`. `analysis/mod.rs:245-250` dispatches exhaustiveness only when that top-level form itself is `Match`. This route map predicts that matches inside a function, bind expression or call argument will not receive the same native check; the frozen replay confirms it.
- `analysis/match_check.rs:44-50` excludes guarded patterns for coverage, while `:77-90` uses all prior patterns for usefulness. `analysis/maranget.rs:62-67` treats structural patterns like wildcards for exhaustiveness; `:190-204` admits structural rows to the default matrix.
- Direct public JS is `packages/lang/mod.js:23-24` (`read` → `expand` → `compile`). The browser package compiler API has the same shape at `packages/browser/compiler.js:14-16`; neither calls the Rust native analyzer.
- Native macro compilation runs through the embedded Deno evaluator (`crates/lykn-lang/src/expander/deno.rs:47-90`, `:140-169`) and materializes embedded `packages/lang` (`expander/embedded.rs:13-74`). It returns expanded forms to `prepare_source`, where native analysis then runs.

An early intake note called `lykn check` syntax-only. That interpretation was corrected after tracing `check_strict` and replaying the prior Slice01 witness; the source call path and actual results below are authoritative.

## Native matrix: check and compile

I independently ran the actual pinned CLI against all 23 frozen inputs, writing compile output only under `target/reviewer/`:

```sh
target/reviewer/cargo/debug/lykn check target/cc/cases/CASE.lykn
target/reviewer/cargo/debug/lykn compile target/cc/cases/CASE.lykn -o target/reviewer/CASE.js
```

Both routes had the same 6 semantic rejections and 17 accepted inputs. The exact rejection categories were:

| Frozen input | `check` and `compile` result |
| --- | --- |
| `top-missing` | Exit 1: `non-exhaustive match: missing 'Empty'` |
| `nested-missing` | Exit 1: `non-exhaustive match: missing '(Box _)'` |
| `guard-only` | Exit 1: `non-exhaustive match: missing '(Filled _)'` |
| `boolean-literals` | Exit 1: `non-exhaustive match: missing '_'` despite explicit `true` and `false` clauses |
| `number-literals` | Exit 1: `non-exhaustive match: missing '_'` |
| `string-literals` | Exit 1: `non-exhaustive match: missing '_'` |

The other 17 inputs exit 0 in both native routes. In particular, `function-return-missing`, `function-statement-missing`, `bind-missing`, and `call-missing` all pass check and compile despite missing the `Empty` constructor. `structural-only` also passes both. Complete controls `top-complete`, `nested-complete`, boolean/number/string wildcard controls, and `structural-wildcard` pass.

The independently generated native JS was run with `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --no-config`. Thirteen native outputs were executed: all four accepted incomplete closed-ADT positions throw `Error: match: no matching pattern`; `structural-only` also throws; `guard-fallback` prints `fallback`; `duplicate` prints `first`; `structural-wildcard` prints `other`; `top-complete` prints `empty`; `nested-complete` prints `warm`; and the boolean/number/string wildcard controls run. This is actual generated output execution, not source-presence evidence.

Compiler warnings distinguish usefulness from coverage. `guard-fallback` compiles with `unreachable match clause` on the unguarded fallback, but its false-guard runtime prints `fallback`. `structural-wildcard` compiles with `unreachable match clause` on the wildcard, but a value with no `:key` reaches that wildcard and prints `other`. The unguarded `duplicate` warning is correct: runtime prints `first`. `lykn check` prints no such warnings because it drops the successful analyzed unit; `lykn compile` does print them.

## Direct public, staged public, and staged browser compiler API

For each route I compiled a retained Lykn-only three-form driver with the independent native CLI, then ran it with real Deno 2.9.6, `--cached-only`, exact input and output paths, and a separate scratch Deno cache seeded from the existing real `npm` cache. The driver reads one frozen source file, calls that route's real public compiler function, and writes the returned JavaScript. Driver sources and generated drivers are in `target/reviewer/`:

- direct source: `public-driver.lykn` imports `../../packages/lang/mod.js`;
- staged public package: `staged-driver.lykn` imports the copied frozen `./stage/lang/mod.js`;
- staged browser API: `browser-api-driver.lykn` imports copied frozen `./stage/browser/compiler.js` and calls `compileLykn`.

The staged source and browser package were copied byte-for-byte to `target/reviewer/stage/`. Their `mod.js` and `compiler.js` SHA-256 values match the production stage: `239665dc7b3a47f6e9afa3da2c6d610cf71dd1f5ad0f72a3518d9f0a1ad62a96` and `cf1ec50f994484054840f36b7c10ad3e391aabc25a1c6fdd032158978e5baaf3`. `deno info --config target/lykn/dist/project.json target/reviewer/browser-api-driver.js` shows that the staged browser compiler's `@lykn/lang` imports resolve to `target/lykn/dist/lang/*`, not the source tree or build tree.

Each API route compiled all 23 fixtures successfully (23/23, exit 0). For each route, all 23 emitted JavaScript files were then executed with real Deno and `--no-config`: 15 exited 0 and 8 exited 1 with the expected `match: no matching pattern` fallback. The eight fallback throws are `top-missing`, all four incomplete non-top-level positions, `nested-missing`, `guard-only`, and `structural-only`. The remaining 15 outputs match their frozen intended observations: `empty` for complete Shape cases, `warm` for nested complete, `fallback` for guarded fallback, `first` for duplicate, `true` for the boolean literal source, `two` for number/string literal sources, and `other` for wildcard/structural fallback controls. Direct, staged and staged-browser compiler API outputs agree byte-for-byte and at runtime.

This Deno execution verifies the browser package's exported compiler API route; it is not itself a browser observation. Root's separate actual in-app browser receipt is [browser-receipt.md](../root/browser-receipt.md): the real production IIFE and Lykn-compiled browser driver observed all 23 cases, 15 successful executions and 8 expected fallback throws. Root verified served bundle and driver hashes `241a0adc2cdef59f9ec041a245a92baecc8ac615f27290d403ab6743ed47cc6e` and `05710ea41240899f0056b8d4bbb65a696a126ceb052bf8ea446b117e50a1a4af`.

## Cold embedded/macro route

Four frozen macro inputs were copied to `target/reviewer/cold-cases/` with byte-identical hashes to `target/cc/cold/`: `macro-top-missing` `8239a7c3b459e111b6e11848e700b9750c8ee529297e2cd99737d72e732e0502`; `macro-return-missing` `fcfeaae5e4b4c60f12aed7d8021ece279c4dc1724eb5f11d1989d32b786760b8`; `macro-return-complete` `ef82a43d766954843e974947b2a93a00bc364fc87f3df44177d4d1a359068aea`; and `macro-value` `08e8d556b764c3cbea4738800589f71dc23c07d5b8f534d00f2fae507571a229`.

The real `lykn` binary was invoked with Deno 2.9.6 on PATH and isolated `XDG_CACHE_HOME=target/reviewer/cold-xdg`, `DENO_DIR=target/reviewer/cold-deno-cache`. The embedded XDG cache was absent before the first invocation. The top-level incomplete macro expands to a `Match` and native compilation exits 1 with `non-exhaustive match: missing 'Empty'`. The return-position missing macro compiles (exit 0, with an unused `Shape` warning) and its emitted output throws at runtime. Complete return compiles and runs with stdout `empty`; the value macro compiles and runs with stdout `42`. The materialized `packages/lang` directory compares identical with `crates/lykn-lang/embedded/packages/lang` (`diff -qr` exit 0); materialized compiler.js hash is `9234252d1f9731bed80675b364ea5244b3b97c594747e78b9fd07cc9332d6f22`, and deno.lock hash is `c47994c597a0b1761886d2d877d70fe97c4780aed85718fe43643fa5d1eb9417`.

This confirms that cold materialization and real macro expansion precede native analysis. It does not make the macro evaluator an independent exhaustiveness checker; the route uses native analysis after expansion.

## Prior Slice01 reconciliation

I independently rebuilt the pinned CLI and replayed Slice01's `top-incomplete.lykn`. Both `check` and `compile` exit 1 with the recorded `non-exhaustive match: missing 'Point'` diagnostic. The earlier Slice01 result is correct for a top-level match. The current matrix adds the incomplete function-return, function-statement, bind-initializer and call-argument positions and shows that this top-level guarantee does not carry into those locations.

## Findings and calibration

1. **Correctness-grade native position gap.** The top-level analyzer iteration and `SurfaceForm::Match` dispatch do not reach the four expression-contained positions. Those native cases pass check/compile, while independently run output falls through and throws for `Empty`. Proposed follow-up: decide whether analysis should traverse those expression positions and then implement only after the Operator reviews this audit. This report authorizes no fix.
2. **Documented boolean mismatch.** The Book says explicit `true` + `false` is exhaustive (Chapter 10, §7, line 24); the native checker rejects the paired frozen source with generic missing `_`. The JS routes compile and run that input, but that does not satisfy the native static guarantee. Proposed follow-up: reconcile the compiler contract and Book claim; no edit is authorized.
3. **Definite false usefulness warning for a structural fallback.** The structural pattern is open, yet the usefulness algorithm's default matrix treats it like wildcard. In the paired fixture, `{key: value}` can fail against `{other: 7}`, but the later wildcard is warned unreachable and runs. This is a concrete diagnostic correctness issue. Proposed follow-up: review usefulness treatment independently of exhaustiveness; no fix is authorized.
4. **Guarded fallback false usefulness warning.** Exhaustiveness correctly filters the guarded row, but usefulness compares the fallback against that guarded row. The warning conflicts with the false-guard runtime that reaches fallback. Proposed follow-up: make usefulness account for guard partiality; no fix is authorized.
5. **Structural-only acceptance is an observed contract boundary, not asserted here as a settled defect.** Native check/compile accept a structural-only open pattern and emitted output throws for a value lacking the key. Guide ID-04 frames the guarantee around `type` constructors; the broader Book language may imply more. The observed behavior and exact source are retained for the Operator to decide whether the contract should require rejection or document this boundary. No new compiler semantics are proposed.
6. **Open scalar controls behave consistently with the Book's wildcard rule.** Native check/compile reject number-only and string-only literal sets; wildcard controls pass. The Book's boolean-specific claim remains distinct from these open domains.

## Process deviations and setup failures

CC disclosed this prohibited no-op command: `python3 - <<'PY'`, immediately followed by the terminating `PY` line with no body. Python started and exited 0; stdout and stderr were empty; it created no file and produced no research evidence. This is a binding process deviation and is not waived. The independent work recorded here used no Python and no handwritten JavaScript research logic. The evidence was reproduced with the real native CLI, Deno, and Lykn-authored drivers.

My own setup failures are retained for completeness and are not compiler findings:

- The first direct public driver used `../packages/lang/mod.js`, which Deno resolved under `target/packages/`; Deno exited 1 with `Module not found`. I corrected the Lykn driver's relative import to `../../packages/lang/mod.js`, recompiled it, and reran all direct public cases successfully.
- The first cold-macro invocation passed an unquoted `PATH=...:$PATH`; the host PATH contains spaces, so `env` exited 126 with `File name too long` before invoking the CLI. Quoting the complete PATH assignment fixed it.
- Three early macro compile outputs targeted a not-yet-created `target/reviewer/cold/` directory. Macro expansion/analysis ran, then the CLI exited 1 on output-file creation. After creating that scratch directory, I reran those same inputs and obtained the results above.

No full `make check` was run: this was a read-only evidence audit with no source edits, and the focused required cells were replayed directly. No generated snapshot acceptance, source repair, full release gate, browser-engine matrix, deployed package, CSP, or cross-browser claim is made.

## Ledger disposition

| Ledger row | Independent reviewer disposition |
| --- | --- |
| EX-01 | Verified: pinned source/tool identity, fixture population, hash manifest and source route map are explicit. |
| EX-02 | Verified: native check and compile replay establishes the same top-level acceptance/rejection pattern, diagnostics, warnings, and runtime fallback for the accepted missing positions. |
| EX-03 | Verified: direct source public compiler, actual staged public package, staged browser compiler API and root's separately attributed actual in-app browser receipt are distinguished and replayed. |
| EX-04 | Verified: guard, usefulness, nested, Boolean, open scalar and structural controls have positive/negative and runtime observations. |
| EX-05 | Verified: the cold real embedded compiler materializes, expands a macro, and native analysis handles the expanded top-level and return-position cases; route limits are explicit. |
| EX-06 | Verified: independently reviewed the final slice plan/ledger, canonical close, CDC retrospective and parent/arc bubble-up. All six rows and the no-fix boundary remain explicit; Operator review is still pending. |

### Exact route command templates

Commands were run from the pinned source cwd. `CASE` is each of the 23 frozen basenames listed in `target/cc/fixture-sha256.txt`.

```sh
# Direct public source API: compile the Lykn driver once, then call it per case.
target/reviewer/cargo/debug/lykn compile target/reviewer/public-driver.lykn -o target/reviewer/public-driver.js
env DENO_DIR=/private/tmp/lykn-project11-exhaustiveness/target/reviewer/deno-cache /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --cached-only --config project.json --allow-read=target/cc/cases --allow-write=target/reviewer target/reviewer/public-driver.js target/cc/cases/CASE.lykn target/reviewer/public-CASE.js
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --no-config target/reviewer/public-CASE.js

# Staged public API: the copied stage tree is byte-identical to target/lykn/dist.
target/reviewer/cargo/debug/lykn compile target/reviewer/staged-driver.lykn -o target/reviewer/staged-driver.js
env DENO_DIR=/private/tmp/lykn-project11-exhaustiveness/target/reviewer/stage-deno-cache /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --cached-only --config project.json --allow-read=target/cc/cases --allow-write=target/reviewer target/reviewer/staged-driver.js target/cc/cases/CASE.lykn target/reviewer/staged-CASE.js
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --no-config target/reviewer/staged-CASE.js

# Staged browser package compiler API. The Deno import graph was checked too.
target/reviewer/cargo/debug/lykn compile target/reviewer/browser-api-driver.lykn -o target/reviewer/browser-api-driver.js
env DENO_DIR=/private/tmp/lykn-project11-exhaustiveness/target/reviewer/stage-deno-cache /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --cached-only --config target/lykn/dist/project.json --allow-read=target/cc/cases --allow-write=target/reviewer target/reviewer/browser-api-driver.js target/cc/cases/CASE.lykn target/reviewer/browser-api-CASE.js
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --no-config target/reviewer/browser-api-CASE.js
env DENO_DIR=/private/tmp/lykn-project11-exhaustiveness/target/reviewer/stage-deno-cache /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno info --config target/lykn/dist/project.json target/reviewer/browser-api-driver.js
```

The direct driver SHA-256 values are `public-driver.lykn` `0e931a07eae7ec57bc5352d77735baff9063281b647b120645eb91c0598b83f0`, `public-driver.js` `9781196d4cccb35abffffd15e2f9edd04240d0bed7d78759f2753f605f655570`; staged driver `staged-driver.lykn` `c5aaa46a4cbadf5c0dda348bf06188648b45d8107c01dde150f09492b9c4670c`, `staged-driver.js` `9fc2925dccf6404beff171bc9863a7273de8cde760a2aeb07451a45e89ac697b`; browser API driver `browser-api-driver.lykn` `9ce0e0dd3a752f51320d6d6e28eb25dd9d6273575c1ac88c8f6520c9bb11a1e2`, `browser-api-driver.js` `6cd1e9b339c0a41e05517779bf8ee7fed54dfc534123da3c86897638a780c1fa`.

### Exact cold macro command template

```sh
env "PATH=/private/tmp/lykn-p09-s01-tools.ehSZ5Z:$PATH" XDG_CACHE_HOME=/private/tmp/lykn-project11-exhaustiveness/target/reviewer/cold-xdg DENO_DIR=/private/tmp/lykn-project11-exhaustiveness/target/reviewer/cold-deno-cache target/reviewer/cargo/debug/lykn compile target/reviewer/cold-cases/macro-top-missing.lykn -o target/reviewer/cold/macro-top-missing.js
env "PATH=/private/tmp/lykn-p09-s01-tools.ehSZ5Z:$PATH" XDG_CACHE_HOME=/private/tmp/lykn-project11-exhaustiveness/target/reviewer/cold-xdg DENO_DIR=/private/tmp/lykn-project11-exhaustiveness/target/reviewer/cold-deno-cache target/reviewer/cargo/debug/lykn compile target/reviewer/cold-cases/macro-return-missing.lykn -o target/reviewer/cold/macro-return-missing.js
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --no-config target/reviewer/cold/macro-return-missing.js
```

The same compile command shape was run sequentially for the complete-return and value-macro inputs, followed by `deno run --no-config` on each generated output. After the first successful materialization, the same isolated XDG and Deno cache paths were retained for the warm controls.

## Post-review paired native runtime controls

At the coordinator's request, I ran the four complete counterparts to the accepted missing-position probes with the native outputs already generated above:

```sh
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --no-config target/reviewer/function-return-complete.js
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --no-config target/reviewer/function-statement-complete.js
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --no-config target/reviewer/bind-complete.js
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --no-config target/reviewer/call-complete.js
```

Each exits 0 and prints `empty`. Together with the initial 13-output batch above, this executes all 17 native-accepted inputs. Five of those outputs throw the generated fallback: the four incomplete expression positions and the structurally unmatched structural-only case. The remaining twelve paired complete, warning or wildcard controls execute successfully. Rejected native inputs have no native output to run. This closes the missing native complete-counterpart controls without rerunning the full matrix.

For durable source provenance, the three Lykn-only driver files are also retained at the planning slice's `artifacts/reviewer/drivers/{public-driver,staged-driver,browser-api-driver}.lykn`. Their relative import strings were exercised with the source files placed under `target/reviewer/`; copy them there before replaying the command templates above so their paths retain the tested meaning. Generated JavaScript drivers and outputs remain ignored scratch artifacts and were not copied into planning.

## Planning staged-scope review

After CDC staged the local planning close, I independently checked `git diff --cached --name-only`: every staged path was under `project11-adt-research`; concurrent Project09 changes remained unstaged. `git diff --cached --check -- project11-adt-research` exited 2 with exactly two findings: a new blank line at EOF in raw `artifacts/root/match-check.log:21` and `artifacts/root/native-semantic-preparation.log:12`. The staged diffs show these are original test transcript endings (a blank separator after the final test-result line). We preserved both raw logs verbatim and reported the check result; no other staged whitespace issue was observed. This is the planning artifact check, not a source validation gate.
