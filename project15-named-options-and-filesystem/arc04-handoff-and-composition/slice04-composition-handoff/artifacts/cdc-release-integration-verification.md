# Independent CDC release integration verification

Disposition: ACCEPT integrated release/0.6.x at 746202caef35ea18e27a3a20d7bff6b9fd4a3076, tree 1ea5e5d37acf1850eea0f635d53ab8d52c078952. Independent verifier context /root/p15_release_integration_cdc. Root retains ref/push and hosted-CI ownership. No source, Git/ref or other checkout mutations performed. Generated build/test outputs only in assigned release worktree plus this temporary evidence directory.

Exact accepted source equality, clean tracked status before and after, baseline 44630d6c93f9e0a162894435f075a72b386a495e ancestry, 17 commits and zero merges in integration range independently verified.

## Reproduced gates

- CARGO_NET_OFFLINE=true DENO_NO_UPDATE_CHECK=1 make check: initial exit 2 at syntax fixture read with OS Operation not permitted; build, clippy and format already passed. Same exact command with authorized escalated filesystem access: exit 0, native suites pass with all per-suite denominators retained, 1818 JS/Lykn tests / 121 steps / zero failures, 491 docs / zero failures. Cited paths: 66 documents / 601 historical citations.
- make bundle-size-check under same env/access: exit 0. Fixed historical DD-37 baseline 27630 gzip bytes, candidate 85879 gzip bytes, +58249 bytes, within 90 KiB budget. Existing astring package browser-condition warnings retained in raw log.
- make test-publishing under same env/access: exit 0. Publishing unit/snapshot and integration suites with individual denominators retained in raw log; no registry publication.
- Actual handoff producer command with fs-workspace.json: exit 0, stages current fs package. Exact commands in replay.sh and remaining-gates.sh.
- Actual companion-producer-test.lykn, named-options-test.lykn, fs-read-test.lykn and fs-write-test.lykn: all exit 0 using fresh compiler and explicit path/hash/source pins. Fresh actual proof directories recorded in logs and included in packet; per-command JSON records preserve argv, cwd, exit, stdout/stderr. Native checked/stripped and public compiler routes exercised. Existing unused-binding warnings retained.

Four unchanged accepted harness populations: producer four freshness productions plus manifest race, six native/public consumer pairs and 23 negative controls; generic schema two real companions and 25 negatives/backend; read nine physical/mock/error runtime paths, eight static negatives/backend, browser refusal and async-in-sync controls; write six matrix/mock native checked/stripped/public runtime paths, ten option/authority negatives/backend and six JSON mode/route successes plus malformed/missing sentinels. These are repository harness reruns, not a new independent 66-case original AT-01 matrix. Prior accepted 66-case independent proof is unchanged and remains separately attributed to its original source/date.

## Tool identities and limitations

Fresh release compiler target/release/lykn and bin/lykn SHA256: 5ae76aebb3c903d8bef7273d5be41614a35d36c72222e4a93aa29fa7efe38851, built from exact accepted source above; unchanged after all gates. This differs earlier accepted task-checkout build 336897eadf4849f7526fbb071da47eb53ae7056c98f5c7188f9a188a76b3b911. No byte-reproducibility or exact cause claimed. Equal binary lengths and identical embedded input directories observed, exact comparison retained. All new tools receive measured fresh digest and exact source pin, so prior hash is not substituted.

Native esbuild 0.25.5 exact approved path in replay.sh, SHA256 b26c07a69bc734c1661ee3180bc2a8b71ee860826a866393e94c519cda46fe1f, supplied approved source ea453bf687c8e5cf3c5f11aae372c5ca33be0c98, Darwin/aarch64. Deno 2.9.6, rustc/cargo 1.97.0. Binary digest/provenance receipt does not independently attest esbuild source.

No new dependencies, Python execution or authored JS evidence/research logic. Direct native commands and repository-owned Lykn harnesses only. No Book acceptance, hosted CI success, registry release or Project07 authoring acceptance inferred. Root may proceed to its separately authorized push/hosted-CI gate. Read/build/test lease released after packet creation; no blocking functional finding.
