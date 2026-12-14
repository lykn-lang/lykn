# CC proposed closing report — S01 native GET response

## Candidate and scope

Source candidate: `2be042c59ba734c06871f02f0596a1f307762fb7` in source worktree `/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc02-core`, branch `codex/project09-arc02-core-request-swap`. The source worktree was clean at commit. The exact source commit includes the real `lib/htmx` package, ESM and browser entries, normal build-only cold-import test, and Lykn-only real-browser fixtures. No Rust/compiler changes, fake DOM/XHR, or hand-edited generated files were introduced.

This is a bounded native click → GET → selected 200 response → `innerHTML` path. It is not complete htmx compatibility, full request/configuration behavior, forms-as-data, SSE, publication, or a useful type declaration claim.

## Proposed claim disposition

| Row | CC disposition | Evidence / limit |
| --- | --- | --- |
| NG-01 | Proposed done | Actual package is in the workspace with normal `./mod.js` export, ESM default/named API, browser bootstrap and classic global built from the real browser entry. Fresh build-only no-DOM cold import passed 1/1. Root's late module import after DOMContentLoaded activated a parser-created control without calling `process`. |
| NG-02 | Proposed done for the assigned subset | Root's pinned-upstream comparisons observed one bodyless native GET, HX headers, real/shared XHR identity, data alias, duplicate processing, changed-path reprocessing, removed activation, and anchor/form native cancellation with unchanged URL. These receipts do not claim supported form request bodies or the later S02 request-config surface. |
| NG-03 | Proposed done for the selected response route | Positive mutation and fresh cancel paths matched selected DOM, sibling, decoy, event target/order, outcome flags and cancellation omission. Default 20 ms settle and added/settling class intervals were observed. Final response-info replay matched `select:null`, normalized response path, own undefined defaults for `ignoreTitle`/`selectOverride`/`swapOverride`/`boosted`, and absence of a direct status key. Status is read from `xhr.status`. |
| NG-04 | Proposed done for source build/stage and browser delivery | Actual `lykn build` and `lykn dist` succeeded. The generated root export and sibling resolve to a two-module staged graph with no redirects/npm packages. Root consumed staged ESM and generated classic bytes; copied-stage package inspection and hashes are in the reproduction artifact. The classic IIFE is a separate Deno bundle of the actual staged browser entry, not a CLI dist member. |
| NG-05 | Proposed done, independent reviewer pending | Root's exact-commit standalone no-dist `make test-suite` and canonical `make check` passed, exit 0: 1,662 Deno/Lykn tests across 76 steps, 482 docs and Rust suite. Reviewer must reproduce final frozen `2be042c5` before CDC accepts this row. |

## Evidence and failed attempts

The detailed readback, focused CLI results, upstream comparison, exact final CUA receipts, served hashes, gate logs, and retained failed attempts are in [`reproduction.md`](reproduction.md). The final source commit is `2be042c59ba734c06871f02f0596a1f307762fb7`. Root's exact-commit logs are `/private/tmp/lykn-p09-a02-gate.QkgeMa/s01-2be042c5-no-dist-test-suite.log` and `/private/tmp/lykn-p09-a02-gate.QkgeMa/s01-2be042c5-make-check.log`.

The initial lifecycle-target mismatch, stale-dist test failure, ready-state omission, observer circular-serialization failure, invalid class projection, and response-info field mismatches remain recorded as separate failed attempts. Each was repaired before the final exact candidate replay. No failed result is blended into the passing counters.

## Remaining limits and handoff

`requestConfig` intentionally remains a partial native-GET shape; the observed absent `verb` field and full request construction/configuration belong to S02. This report does not close Arc07 product HC-03–05, establish useful TypeScript declarations, select a new license, or authorize publication/release. CDC owns final row acceptance, retrospective, and S02 admission after the independent reviewer returns an exact-SHA result.
