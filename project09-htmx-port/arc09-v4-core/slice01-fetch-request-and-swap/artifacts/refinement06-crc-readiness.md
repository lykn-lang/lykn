# CRC candidate review v2 — 41bd5482

Date: 2026-12-17. Reviewed exact source commit `41bd5482acf177c166fe064455b5f02a6499436a`, base `0715a43d229d6e2aceef736199876d878a801ab1`, branch `codex/project09-arc09-core`. Source worktree is clean. Commit changes only `examples/htmx-v4/fixture/observer.lykn`, with two parenthesis relocations and the required contiguous Codex/Billo trailers. Diagnosis-only CRC; no source/canonical edits or browser operations.

## Independent source and emitted-scope review

I copied the exact committed observer into owned scratch (`observer-41bd.lykn`, SHA-256 `730e785234f60d59d88ac442b5c9c6e9ae5d2a85ffb5217ae062ad432fb226e2`) and independently ran the verified source-built Lykn CLI (0.6.0, SHA-256 `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`):

- `lykn check` exited 0: `56 top-level expressions`.
- `lykn lint` exited 0: `no lint findings (1 file)`.
- `lykn compile ... -o /private/tmp/lykn-p09-arc09-s01-scope-crc/observer-41bd.js` exited 0. My emitted file and the candidate example build compare byte-identical; both SHA-256 `e06b9c563424ec8d24747059a888db05b82c07828a3ca58ec9a3253b0ef6392f`.

Direct compile prints seven unused-binding warnings (`listen-runtime`, `runtime-status`, `enable-ids`, `terminal-count`, `old-source`, `status-initial`, `witness-passes`). The emitted code directly uses these bindings (including `witnessPasses` in `postAck` and `listenRuntime` throughout activation); focused `lykn lint` reports none. I preserve the compiler warnings here, but they do not establish an unresolved binding or block this review.

The corrected topology is present in source and actual emitted output:

- Source `observer.lykn:682-705` now closes the guard `if` and `for-of` while leaving the activation `try` open. The existing catch tail at `754-756` closes catch body, catch form, try and async function.
- Emission has module-level helper functions at lines 35, 40, 47, 53, 59, 69, 76, 86, 112, 129, 158, 184, 235, 264, 306, 338, 347, 368, 525 and 537. `postAck` at306 calls module-visible `phaseContract` and `witnessPasses`; `witnessPasses` at235 calls the route/phase/count/snapshot helpers; `captureEvent` at368 reaches `requestKey`, `refSnapshot`, `postAck`, and terminal helpers; `listenRuntime` at525 calls `captureEvent`; all four actual entry modules import and call `activateObserver`.
- `expectedPath` at76-85 performs `expectedRoutes.get(sourceId) ?? ""` and the emitted return guard requires string. The fourteen literal route pairs are unchanged. `witnessPasses` at235-263 retains a boolean return guard; bare-parent now compares the actual decoy text with the fixed server literal. The identity/order/missing phase fold and 204/418/task-only shape checks are unchanged.
- `activateObserver` at537 has a single emitted `try` at542 enclosing runtime/version checks, the 20-name/function-value guard at553-559, event listener registrations at560-570, the awaited baseline at571-578, control/readiness setup at579 onward, then the real catch at601-604. Export is outside the function at606. I inspected all 20 declared helper locations and the actual 20 name/value pairs; no helper remains nested. The guard type-checks each value with `typeof ... !== "function"`. As prompt06 notes, evaluating a truly absent raw identifier would throw before its custom label check; the now-valid enclosing catch fails closed and the ReferenceError carries the missing binding name. No synthetic negative control was run or claimed.

This directly repairs the previous emitted defect: the 0715 output closed `try` at560 and emitted bare `catch(...)` at602. The source diff moves that close to the catch tail, and the 41bd emission now has a real JS catch clause.

## Native 13-input syntax review

I independently queried the pinned actual native esbuild binary at `/private/tmp/lykn-htmx-baseline.nAtBUK1S/bundler-preflight/deno-cache/dl/esbuild-0.25.5-1/esbuild-darwin-arm64`: `--version` reports 0.25.5; SHA-256 `58d144357454bca840167171380785b133b1e5e682d0c51afa8c80158bfd3f8a`. It is the existing binary; no install, new parser program, bundling or code execution occurred.

I invoked it with cwd at the exact frozen `served-41bd5482` root and the thirteen prompt06 relative JS inputs, with `--format=esm --outbase=. --outdir=/private/tmp/lykn-p09-arc09-s01-scope-crc/parser-output-41bd` and no `--bundle`. Actual result: exit0, 13 output files; stdout empty, stderr contains the expected esbuild per-file size summary and `Done in 16ms`, no diagnostic. The retained exit, stdout and stderr are `parser-41bd.exit`, `parser-41bd.stdout`, and `parser-41bd.stderr` under this scratch root. Input hashes are in `parser-input-hashes-41bd.txt` (SHA-256 `08e965e70769a8bd6e84673e57aa3a9b4a5f621b6114a2a6cf34572c0fdcb3f2`). Their ordered hash sequence is identical to CC's `refinement06-parser-input-hashes.txt`; all thirteen actual served inputs compare byte-identical to my owned input snapshot. Parser output remains in scratch, never substituted for or served instead of the Lykn-built assets.

This establishes syntax/transform acceptance by the pinned esbuild for these thirteen exact browser-chain files only. It does not establish runtime scope resolution or behavior; those remain for actual root-owned IAB specimens.

## Full gate and served-copy identity

The complete source-owned full `make check` log at the exact commit is `target/lykn/arc09-s01/refinement06-make-check-41bd5482.log`, SHA-256 `6e7f0edbf42f89f157f2274797ceba8325bbda6def82a3feface0ed029e3f16c`. I independently checked its identity and success tail. Per CDC's actual retained tool session `63006`, the command completed with `exit_code:0`; the log ends with 486 documentation tests passed, `All checks passed`, and the captured `exit=0`. This is author-run repository validation, not a CRC rerun or browser result.

Frozen root: `target/lykn/arc09-s01/served-41bd5482/`; manifest SHA-256 `766ea08f6597c5c4fc5a7df0cdfbd95de39df9d92bfda5cc4d37d181b3dca0c0`, 16 content entries. Observer is 37,668 bytes with SHA-256 `e06b9c563424ec8d24747059a888db05b82c07828a3ca58ec9a3253b0ef6392f`; I independently confirmed my compiled output, candidate example build, frozen observer, and actual `/assets/observer.js` response body are all byte-identical. Direct recursive old/new served-tree comparison finds only the served manifest and observer differ; the per-content digest sequence shows observer as the sole changed content hash, with the other 15 unchanged.

I independently inspected actual preflight receipt files: changed-asset GET is `200`, `text/javascript; charset=utf-8`, length `37668`; `cmp` confirms its body equals the frozen observer. `/receipts` GET is `200`, `application/json; charset=utf-8`, with `applicationEntryCount:0`, empty entries/completions/acks. The frozen-server log records `Listening on http://127.0.0.1:8139/`; `lsof -nP -iTCP:8139 -sTCP:LISTEN` now exits1 (no listener). The implementation record states the actual Deno2.9.6 launch used the frozen served root as cwd, loopback-only net permission, read scope limited to that copy, and an external DENO_DIR; it stopped with actual Ctrl-C exit130. The earlier wrong-cwd 500 remains preserved as a failed launch; it is not promoted to a pass or overwritten.

## Readiness verdict and limits

**Independent source/emission/parser/served-copy readiness passes for root to begin a fresh upstream-first IAB specimen on the exact frozen 41bd bytes.** The former syntax blocker is fixed, the real native 13-input parse succeeds on the served packet, and the actual changed-asset GET/zero-ingress guard matches those bytes. This is not browser/runtime acceptance: no IAB actions were run by CRC, no ACK is claimed, the old 58f browser action remains a failed fixture ACK, and 0715 remains a generated-syntax rejection. Root must use a fresh page/run and stop on its first actual failed specimen. All RF01–RF07 remain open pending the original four modes, actual receipts, row dispositions, and higher-scale acceptance. Existing package/server/protocol evidence remains narrow for unchanged bytes only; no claim that any browser behavior is proven.
