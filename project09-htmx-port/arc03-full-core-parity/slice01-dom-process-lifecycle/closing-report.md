# Proposed closing report: DOM process lifecycle

**Disposition:** proposed done for S01's bounded lifecycle capability, pending
the independent reviewer’s final re-review and CDC row acceptance. This report
does not close the wider Arc03 core contract.

## Exact candidate and verification

The verified source branch is `codex/project09-arc03-core-parity-verified` in
`.worktrees/project09-arc03-core`, at
`1539449b40084f9973a742a71a456ed20d790a6a` (tree
`3121c8c2dd2b5f804546482dd9f9abc210669046`). It is based on the exact opening
`fede5999b6b40bc4e35637e7edf95ae759445345`. Recovery commit
`76088efa38662fb37193d77f18473ec74cd9807f` reconstructs the reviewed and
root-tested tree `4cf0e98ac85029204536e5e7e50856ec387c4489` from seven
allowlisted paths; `1539449b` adds only own-element fixture witnesses. Both
successor commits have separately verified, contiguous co-author trailers. The
original proposal branch remains preserved at
`357e61cc564998743f79bece486c09f861bfa7ca`; malformed trailer attempts and
their correction history were not rewritten.

Root ran `make test-suite` from a clean checkout with `target/lykn/dist`
absent, then canonical `make check`, both on exact `1539449b`. Both exited 0;
each JS/Lykn corpus run passed 1,662 tests across 76 steps with zero failures.
The canonical gate also passed 482 documentation tests, Rust, build, lint and
committed-path checks. The detached verification checkout was clean afterward.
Logs are `/private/tmp/lykn-p09-a03-gate.ssmkTR/s01-1539449b-no-dist-test-suite.log`
and `s01-1539449b-make-check.log`.

Pinned Lykn checks and compilation passed for the product and five Lykn
fixture files. `lykn build` and `lykn dist` staged all four packages. The
generated-manifest package consumer and no-import graph were independently
reproduced by the reviewer on `7da10a16`; subsequent source changes affect only
fixture paths/files and leave the staged product bytes unchanged. The consumer
imported `@lykn/htmx` through its copied generated workspace manifest and
resolved only staged `mod.js` and `runtime.js`; a separate consumer with no
package import had only its own module in its Deno graph. The real classic
bundle was generated after dist with
`deno bundle --no-config --no-remote --platform browser --format iife` and
served as an IIFE with no top-level ESM exports. Deno printed its experimental
bundle warning. Local `deno check` cannot resolve the ESM fixture’s browser
URL `/pkg/htmx/mod.js`; the actual in-app ESM module loaded in the native
browser cases below.

## Root-attributed native evidence

Root’s full native receipt is
[root-ui-receipts.md](artifacts/root-ui-receipts.md). It covers 47 native
button actions across startup/late import/target errors, 16 paired upstream
and ESM dynamic scenarios plus three classic representatives, and two own
disable scenarios each paired between upstream and ESM. Root directly read
the real loopback request counters and served asset hashes. There were no fake
DOM, XHR, services or timers.

The ordinary upstream/ESM/classic pages automatically processed BODY and
emitted one BODY `htmx:load`; startup was observed at DCL `interactive`, while
the late ESM import ran at `complete` after `window.load` and processed BODY
without any fixture call to `process`. Native clicks made one real bodyless
GET and updated the selected DOM. Local and inherited missing-target cases
made no request, retained the original DOM, and exposed own
`detail.error="htmx:targetError"`, exact selector, actual event target and
`detail.elt`.

The dynamic paired matrix exercised unchanged idempotence, changed verb,
before-process mutation, selector-string and Text roots, disabled own and
ancestor controls, action-time dynamic disable without process, explicit
cleanup/re-enable, a custom disable selector, data aliases, empty action,
ordinary `this` ownership, and the empty `hx-target` versus empty
`data-hx-target` ownership boundary. The separate own-element cases showed
post-init own `hx-disable` followed by native action-time cleanup without a
process call, and a factorized explicit process cleanup/remove/process restore
followed by one successful native GET. Root confirmed these cases in both
upstream and ESM. Classic also matched representative changed-verb,
dynamic-disable and `this` cases. Exact scenario sequences, counts, paths and
SHA-256 values are in the linked root receipt.

## Proposed ledger dispositions

| Row | Proposed disposition | Evidence and limit |
| --- | --- | --- |
| DL-01 | Proposed done | Root’s native upstream, ESM and classic startup plus late complete-state ESM import show automatic BODY processing/load and subsequent native requests. This establishes the observed browser routes; it does not claim universal startup timing APIs or broader config policy. |
| DL-02 | Proposed done for the bounded process lifecycle | Native unchanged idempotence, changed GET→DELETE, live GET mutation with success=1/fail=0, selector-string, and Text processing all pass paired upstream/ESM. The exact upstream PATCH→DELETE setup at `test/core/api.js:405` remains partial and is assigned to S05; the exact POST mutation at `test/core/events.js:495` remains partial and is assigned to S05. OuterHTML replacement callback cases `test/core/events.js:477`/`:514` remain pending an actual insertion path. `test/core/api.js:423` load-trigger-on-reinit remains Slice04 work. |
| DL-03 | Proposed done for scoped ordinary disable/re-entry | Root observed static own/ancestor/custom disable, dynamic ancestor and own action-time cleanup without process, disabled cleanup followed by no resurrection, and explicit process restoration. Own dynamic re-enable is a factorized native witness (not the full literal multi-click upstream test sequence); the named upstream assertions at `core/security.js:40`, `:56`, `:100`, and `:117` are not individually claimed as exact full-sequence executions. |
| DL-04 | Proposed done for the ordinary target subset | Root observed adjacent target, data aliases, inherited `this`, distinct absent/empty-`hx-target`/empty-`data-hx-target` owner semantics, and local/inherited targetError payloads with no request. `test/attributes/hx-target.js:20`’s CSS-selector-parent case is not this-owner evidence and remains assigned to S02. Bad selector grammar and the broader query language remain S02. |
| DL-05 | Proposed done | Actual build/dist, generated-manifest consumer, no-import graph, ESM and genuine IIFE checks are attributed to independent review; exact no-dist and canonical gates passed on `1539449b`; actual served browser bytes match the receipt. This does not close Arc05 adapters/declarations/licensing or Arc06 adoption. |
| DL-06 | Proposed done as an honest scoped mapping and limitation record | The reproduction and independent reviewer map the assigned case rows, identify partial assertions/owners and retain the single upstream skip separately. This is not an execution claim for the 862 ordinary case denominator; SSE’s 28 cases remain separate. |

## Exact upstream case map and retained ownership

| Pinned declaration | S01 evidence | Remaining assertion/owner |
| --- | --- | --- |
| `test/core/api.js:405` | GET→DELETE re-init sends one DELETE; old route stays zero. | Partial: upstream first succeeds with PATCH before switching. Initial PATCH→DELETE remains S05. |
| `test/core/api.js:423` | Not tested as load-trigger re-init. | Slice04 trigger-language dependency. |
| `test/core/api.js:667` | Real Text node passed to public process; native request case continued. | Covered for its non-Element processing assertion. |
| `test/core/events.js:477` and `:514` | Not claimed from innerHTML or `this` replacement. | Requires real outerHTML replacement/insertion; owned by later response/swap composition. |
| `test/core/events.js:495` | GET action mutation in beforeProcessNode produced success=1/fail=0 and retained pre-callback hash behavior. | Partial: original assertion mutates `hx-post`; POST-specific witness remains S05. |
| `test/core/events.js:889` and `:905` | Local and inherited selector values plus own targetError error payload observed; zero requests. | Full generic error/logging/extension behavior remains S06/S09. |
| `test/core/security.js:11`, `:20`, `:30` | Static own/ancestor disable and disabled child under ordinary parent made zero requests. | Scoped ordinary selector cases observed. |
| `test/core/security.js:40`, `:56` | Dynamic own disable without process; factorized own cleanup/remove/process/re-enable witness. | Exact upstream initial successful click and second disabled click sequence not fully reproduced. |
| `test/core/security.js:100`, `:117` | Dynamic ancestor disable without process; factorized ancestor re-enable. | Exact upstream initial successful click and second disabled click sequence not fully reproduced. |
| `test/attributes/hx-target.js:11` | Native adjacent target changed selected DOM. | Covered. |
| `test/attributes/hx-target.js:20` | Not directly exercised as `hx-target="#parent-id"`; `this-parent` is a distinct route. | S02 CSS-parent selector witness. |
| `test/attributes/hx-target.js:29` | `this-parent` targets the owning fixture main and captures detached-source completion. | Covered for ordinary `this`. |
| `test/attributes/hx-target.js:96` | Missing-selector routes preserve DOM and emit target error without request. | The exact `bad` selector string is not separately named as a browser route; no broader selector grammar claim. |
| `test/attributes/hx-target.js:104` | Native `data-hx-get`/`data-hx-target` alias route updates the adjacent target. | Covered for the data alias assertion. |

The independent reviewer has not yet issued its final report for the two-commit
successor. This is a proposed CC closure, not self-acceptance. Source remains
clean at `1539449b`; root/CDC own the exact final gate and independent row
acceptance process. No release, integration, push or user-facing project
acceptance is implied.
