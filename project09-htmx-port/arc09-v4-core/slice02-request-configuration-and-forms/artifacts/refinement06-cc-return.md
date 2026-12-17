# Project09 Slice02 one-authorized HTML-only post-cap return

## Source and exact change

- Source branch: codex/project09-arc09-core.
- Commit: c1fd1b50857146d716f44fd5749bab266d2e9077; parent 408960e46dad9e581111b71e3e63e7fc42b248ab; tree 1ee3e6430a3b8df280f6d3bc08e94a2253a4ffff.
- Source status is clean. Exactly one file changed: examples/htmx-v4/fixture/index.html.
- Four additions only: hx-target="#advanced-result" on truthy-action button, empty-action button, late-config button and novalidate form. HTML SHA-256 6288f904de75c47a6d47e0da7024e89f37bee2d47f79a48d43c3279e84bde5b5. Commit message has adjacent required co-author trailers.
- No runtime, observer, server, expectation, generated asset, package, dependency or lock changed. All eight RFs remain open. This was one explicitly authorized post-cap fixture pass (5+1), not a reset; no further correction is authorized.

## Gate applicability

- Existing source/compiler/package gate identities remain the reviewed parent commit/tree. The prior canonical make check and affected build/dist/staged lock consumer/classic/parser evidence are retained in /private/tmp/lykn-p09-s02-final05-complete-evidence-02.tar.gz (SHA-256 14c99e0a38d2a1a53a410e84818c8440d6c317e28aa0d6038525d349ed24eb59). The HTML-only commit does not alter package or test source inputs, so those gates were not rerun. No new compiler, package or parser output is claimed.
- The final Amendment01 source is therefore applicable at its original identity; its full gate remains make check at 498eefc/tree13ea with metadata-only commit 408960e. The new native outcome below is the only new runtime evidence.

## Fresh served root and read-only guard

- New served root: target/lykn/arc09-s02/served-root-03; exactly 27 files. It was copied from root02 and differs only in fixture/index.html; the other 26 bytes remain unchanged.
- External relative manifest: target/lykn/arc09-s02/attempt25/served-root-03.relative.sha256, SHA-256 fb946f43b26044d1bbe637b1031a0b1c4953457d667ca496babae29507f6a8b6. All 27 entries passed verification from root03 cwd after the browser run.
- Read-only guard evidence: target/lykn/arc09-s02/attempt25/served-guard-03. Valid first page was http://127.0.0.1:8139/?mode=upstream-esm, guard runId cc4dc79a-dce6-4056-b0c4-bfe006ff3d4a. Health/page and the exact 14 assigned JS routes returned 200, all JS content types were text/javascript; charset=utf-8, all 14 asset response bodies byte-matched the corresponding root files, and the page response showed all four corrected target attributes. Fresh baseline was ready/default/pageCutoff0/applicationEntryCount0; receipts had zero entries, completions, ACKs and held-partial receipts. Independent CRC cleared source and live guard before IAB release.
- The response HTML is server-templated: only expected startup-meta, mode and runId substitutions differ from the fixture source; source-vs-response byte cmp is therefore not the assertion.

## Actual server invocation and native result

- Fresh process PID 68103/session 1874. Deno /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno version 2.9.6; DENO_DIR /Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/lykn/arc09-s02/attempt25/cache.
- Cwd: /Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/lykn/arc09-s02/served-root-03.
- Actual launch recipe: /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --allow-net=127.0.0.1:8139 --allow-read=. target/lykn/build/htmx-v4-example/main.js 8139 <absolute root03/upstream> <absolute root03/candidate> <absolute root03/candidate/classic.js>; each argument was the corresponding absolute path below source target/lykn/arc09-s02/served-root-03. Log: target/lykn/arc09-s02/attempt25/logs/server-03.log.
- Root's upstream ESM runId: ca3377f5-4869-4ca7-bc70-f6840d5c9a64. Rows 1–12: 11 matched ACK 200/application entries/completions; File preparation had no ingress. The repaired truthy-action and empty-action rows, QUERY and early-config row passed.
- Row 13 late-config ran once. Actual POST URL retained ?runId=R&tag=early, target was advanced, empty body, response 200/swap, ten lifecycle phases, identity and observer checks true. Its ACK returned 409 only for query.tag. Totals: 12 entries, 12 completions, 12 ACKs, 11 matched; settled cutoff 11. Root stopped immediately: no retry, remaining default controls, profiles or other modes.
- Raw final receipt body SHA-256 37cf343bb614da5ae6b171b393ace3806dce20e4c037fa44359272e2610488bc; response headers SHA-256 9c810c72d0a4e50eb9752e3899194a3ceb35f4312aa50c00ba1f87a41700f375. Raw bytes are retained under attempt25/served-guard-03.
- Server received Ctrl-C via session 1874; actual write_stdin exit 1. Port 8139 was then free and root03's 27-file manifest still passed. No source retry or repair followed.

## Preserved nonzero tool observations

- diff -qr root02 root03 returned 1, expected because it printed only the intentional fixture/index.html difference.
- An early cmp of templated page body against source returned 1 at the startup-meta placeholder; subsequent diff established the expected template substitutions, not an asset defect.
- One root03 manifest verification was initially run from the source cwd and returned 1 with 27 missing-relative-path diagnostics; the correct check from served-root03 cwd passed all 27.
- These observations are preserved as provenance in the execution transcript; no result was relabeled as pass.

No source/test/serving rerun is requested from this stopped state. The sole post-cap correction was consumed. Continue only with Operator/CDC disposition; no Arc09 continuation, S03 activation, integration or publication follows from this partial upstream run.
