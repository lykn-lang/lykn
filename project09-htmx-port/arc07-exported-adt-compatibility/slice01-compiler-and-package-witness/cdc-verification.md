# Slice01 independent verification

**Reviewer:** Operator-selected Luna 6/high, fresh independent reviewer; did not author the witness.

**Scope:** Project09 Arc07 Slice01 compiler/package witness only.

**Source:** `/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc07-slice01`, branch `codex/project09-arc07-slice01-adt-witness`, exact pin `72c7e3e5140e9f0043c27ae02f8fcca3bb2a1830`. It was clean before verification and remained unchanged.

**Planning state observed:** branch `planning`, HEAD `be938f1771d8a46eab8791b180476a80990caf56`. I observed unrelated Project08 planning edits and Slice08 files, plus CDC/CC-owned Slice01 records. I did not alter them.

## Verdict and row disposition

I independently accept HW-01 through HW-04 against the stated Slice01 contract. I find no remaining source or fixture defect in the verified scope. I recommend HW-05 complete as the independent five-row, discrepancy, and scope assessment now that this record and the CDC retrospective exist; CDC owns recording the ledger status and close actions.

| Row | Independent disposition | Evidence and boundary |
| --- | --- | --- |
| HW-01 | Accept | Rebuilt the native CLI from the exact clean source pin using locked Rust 1.97.0 and a separate target; public API routes used that same source pin. Arc01 and Project08 remain historical, distinct baselines. |
| HW-02 | Accept | Independently replayed native and public `lykn(source)` paths for the original and stronger exported/unexported pairs. All eight Deno executions matched; same real Lykn comparator accepted all positives and rejected a deliberately wrong expected value. |
| HW-03 | Accept | Independently recreated the Arc01 package fixture plus frozen Lykn overlays, ran real `lykn build` and `lykn dist`, copied actual stage bytes into a fresh consumer, and ran none/core/both entrypoint controls with real resolution graphs. Both native and public owner routes returned the expected owner-local match result. |
| HW-04 | Accept | Independently rebuilt ESM/classic browser bundles from my fresh staged consumer; both bundle hashes match the served bytes and CC's bundle hashes. Root independently observed both actual in-app browser navigations and exact rendered results. |
| HW-05 | Accept recommendation | Completed the full row and scope walk, checked the disclosed checksum correction, preserved failures and evidence boundaries, and assessed the Arc07 bubble-up. CDC retains responsibility for the ledger edit and close record. |

The package evidence demonstrates an owner-local typed ADT and ordinary package delivery. It does not establish imported-constructor matching, complete htmx parity, a product-path ADT decision, or release acceptance. Slice02 and Arc05 whole-package/release composition remain open.

## Independent replay

### Inputs, source, and native/public semantic checks

I read the required assignment, source `AGENTS.md`, Lykn skill, applicable type/match, package/build/dist, anti-pattern and CLI guidance, Arc07 plan and Slice01 plan/ledger/prompts, the complete CC reproduction and closing report, project-management and verification/review/testing guidance, and the relevant Arc01 and Project08 history. Bounded reads reached EOF or the specified section end. The governing scope and row readback matched the frozen five-row contract.

The intake record required correction: source `AGENTS.md` is 197 lines, not the initially reported 112; the project-management README is 232 lines, not a complete 100-line read. The correction was recovered in bounded chunks through EOF and recorded in iteration01. This is a documented intake discrepancy, not evidence that the behavioral results are invalid.

I independently built the native CLI from the pinned source:

```sh
CARGO_TARGET_DIR=/private/tmp/lykn-p09-s01-review-target cargo +1.97.0 build --locked -p lykn-cli --bin lykn
```

Exit 0, no warning/error. Rust was `1.97.0`; my binary was `/private/tmp/lykn-p09-s01-review-target/debug/lykn`, SHA-256 `20d7ecf5eb5fd8aee51bcec4f3600808176d93a9118ecf2865ebb3786c0fbb02`. This differs from CC's binary hash because it is a separately built artifact; it is not a mismatch in a claim about CC's consumed binary. Deno 2.9.6 binary SHA-256 was `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.

All six frozen source fixtures (`issue9-exported.lykn`, `issue9-unexported.lykn`, `adt-exported-fields.lykn`, `adt-unexported-fields.lykn`, `public-compile.lykn`, `compare-stdout.lykn`) matched their assigned artifact copies. The two stronger forms are byte-identical to the committed Project08 pair, and the only exported/unexported difference is the first-line export wrapper. I ran native and public compiler routes on all four cases. All eight generated modules executed under real Deno with exit 0: original cases output `42`; stronger cases output exactly `[42,["getter-text",29],["a","b"],"guard-fallback"]`. The same compiled comparator accepted each positive result and rejected wrong expected value `41` with exit 1 (`expected '41', observed '42'`). The stronger result confirms named field values, declaration-order getter calls once each, renamed locals and guard fallback.

One first public API attempt omitted `--config project.json` and exited 1 because `astring` was not a dependency in that config-less invocation. Re-running with the package's real config succeeded. The initial comparator compile used reserved Lykn binding `arguments` and failed; the corrected Lykn source compiled, and its real positive/negative behavior passed. Both attempts are retained as invocation/source authoring failures, not hidden or treated as product failures. The stronger Lykn compile emitted unused-`T` warnings; CC's comparator/public drivers also reported unused-binding warnings despite generated runtime use. These warnings were preserved and did not alter execution results.

### Fresh package, consumer graphs, declarations, and browser artifacts

I reconstructed a separate package at `/private/tmp/lykn-p09-s01-review-phase2/package` from the committed Arc01 fixture, then overlaid only the eight frozen authored Lykn files: owner, root module, core and both consumers, browser client/server, and native/public owner-use consumers. Generated outputs were produced afresh beneath `target/`. The real commands `lykn build` and `lykn dist` both exited 0 without warnings, staging `@fixture/htmx-feasibility` and `@fixture/htmx-fixture`.

I copied the resulting dist package into a fresh consumer. `diff -qr` between the dist directory and copied package exited 0. Native compile plus Deno runtime for `none`, `core` and `both` all exited 0. Outputs were respectively `no-entrypoint-imported`, `core-consumer:root:sibling-helper-retained:[42,["getter-text",29],["a","b"],"guard-fallback"]`, and `both-consumer:root:sibling-helper-retained:sse:sibling-helper-retained:[42,["getter-text",29],["a","b"],"guard-fallback"]`. `deno info --json` graphs showed consumer-only for none; consumer plus staged root/helper/owner and no SSE for core; and the same plus opt-in SSE for both. The staged package root resolved to the fresh copied `mod.js`.

I independently compiled the owner source through native CLI and public `lykn(source)` and ran the corresponding consumer for each. Both returned the exact strong value with exit 0. I initially placed those reviewer outputs at a path inconsistent with the consumer's relative import, causing one reviewer-local module resolution failure; moving the actual independently generated outputs to the expected `target/native` and `target/public` locations made both runs pass. No authored input or generated compiler output was edited to force a pass.

Declaration evidence is deliberately limited. The build output `adt-owner.d.ts` declares `T` with `a: string`, `b: number`, constructor `E(a: string, b: number): T`, and `adtWitness(): string`. Staged `mod.d.ts` and `adt-owner.d.ts` are same-basename forwarding shims (`export * from ...js`); the package metadata routes the selected Deno consumers to JavaScript. This verifies emitted declaration paths and the build declaration content, not useful staged signatures or a successful typed staged consumer. No such typecheck was a Slice01 acceptance assertion.

I rebuilt both browser bundles with real Deno 2.9.6 bundling the four-module staged consumer; each command exited 0 and emitted the documented experimental-bundler warning. ESM SHA-256: `3a400193d8e2c04c1c9c3dda961c4644add01f9a41e764e2fbc9622f4a72a707`; classic IIFE SHA-256: `6e0a9ea2f0f70d9875d9e04d3a7dd700d3af020aa8215712535cbe30b3ae10f8`. The real esbuild 0.25.5 binary used from the Arc01 cache has SHA-256 `58d144357454bca840167171380785b133b1e5e682d0c51afa8c80158bfd3f8a`.

My first bundle layout differed from the documented consumer-relative path, changing only path-bearing bundle comments and therefore hashes; I recreated the fresh consumer under the exact documented relative layout and obtained byte-identical bundles. Scoped HTTP checks against the loopback server returned both actual served JavaScript bodies with matching hashes. Root's separate in-app browser observation is attributed to root: actual ChatGPT in-app navigations to `/adt-esm` and `/adt-classic` displayed their respective Lykn witness headings and exact `[42,["getter-text",29],["a","b"],"guard-fallback"]` result. This is browser evidence, not an inference from Deno. CDC later verified the recorded PID/command, terminated PID 12082 with exit 0, and confirmed `/health` connection refusal (curl exit 7); the temporary server is stopped.

### Artifact identity audit and discrepancies

I directly hashed the actual named CC CLI, six source fixtures, native/public generated pair modules, comparator, owner outputs, staged JavaScript/declarations, ESM/classic bundles, Deno/esbuild binaries, and captured stdout files against the final reproduction tables. Every checked value matched the actual named bytes after CDC disclosed and corrected one exception: the `adt-owner.d.ts` row had mistakenly copied the owner JavaScript hash suffix. Correct staged declaration SHA-256 is `ae2ba0c43846b312e76a9622012d11530eaed542ac4a60b4e24f3020ebe3e0e3`. The source/output identity distinction is intact; my independently built debug binary has its own separate hash above. CDC's correction changed prose metadata only, not source or artifact bytes. Exact ESM/classic hashes also matched my fresh outputs and the bytes served over HTTP.

The first CC package build failed on an unterminated Lykn list; CC simplified the fixture form and corrected its server root handling before final build/dist, preserving those failures in the report. The first loopback bind required the authorized managed escalation after sandbox denial. I verified the final frozen sources and did not repeat intermediate failed CC authoring attempts as product failures.

## Scope and bubble-up

The tested slice remains the promised compiler/package witness: native and public same-module semantic behavior, actual package staging and consumer resolution, owner-local matching, and browser delivery. No evidence implies imported ADT ABI support, the real htmx ADT caller, full htmx behavior, or a release-level package claim. The declaration-shim boundary should remain explicit if later work promises staged TypeScript use. I find no required Arc07 plan amendment from this result; Slice02 owns the actual product caller or justified no-op, and Arc05 retains composition/release acceptance. No Slice02 work was started. No `make check` was run because source was immutable and unchanged; this evidence-only assignment did not request that broader gate.

All independent generated output is in `/private/tmp/lykn-p09-s01-review-phase1/target/` and `/private/tmp/lykn-p09-s01-review-phase2/package/target/`; this record is the only reviewer-owned durable file. I changed no source, CC fixture, generated artifact, ledger, status, Git index, or commit.

## Final metadata reconciliation

After CDC's close update, I reread the final Slice01 plan, all five ledger rows, the closing-report reconciliation appendix, Arc07 plan/ledger, and the touched Project09 project/ledger status lines. They agree with this verdict: HW-01–HW-05 are done; HA-01/02 close only the selected-pin compiler and fixture-scale JavaScript delivery witness; HA-03/04 and Project09 HT-04 remain open. Slice02, Arc05 composition, and a substantive typed staged API remain unproven. No scope was silently widened or changed. The pinned source worktree remains clean at `72c7e3e5140e9f0043c27ae02f8fcca3bb2a1830`; all eight frozen package overlays compare byte-for-byte with my replay inputs. No contradiction or source/fixture/generated-byte change was found in this final metadata review.
