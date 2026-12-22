# S06 iteration 04 author return

## Frozen source and emitted pair

Assigned worktree `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`, branch `codex/project09-arc09-core`. Commit `1ff9c095c3d4b102fcc208dacf3a8340aa13d8bb`, tree `5a4a9929b4f3269713ffb8aa9967484f24edf54e`; clean after commit. Exactly the four authorized fixture paths are changed. Both required coauthor trailers are contiguous. The first non-escalated commit attempt failed creating the linked worktree index lock with EPERM; the identical `git commit --only` succeeded with narrow escalation. Git identity settings were not changed.

Immutable pair02 is `/private/tmp/lykn-p09-s06-cc04/pair02/`; pair01 is retained as superseded. SHA-256 values:

| File | SHA-256 |
|---|---|
| source response-index.html | `5e8185e557a162e0d208eb4989fd2f47b14c1eca1284d71ce85c09ccd80d04ff` |
| source response-host.lykn | `2669c88ff6cc816f164f050c6125a7d039b3d00276c116ae7f4e5439be2d6398` |
| source response-server.lykn | `857b7d9b1ec25460e4ca6e56455e99bb12942169b0d3c93cb7e20b75b9cab3b2` |
| source response-protocol.lykn | `444ed5cc87d407ed5b2ed7ae99057d203eb4be78b4644aac5cbfb12bb42bc4ad` |
| emitted response-host.js | `a26c3ad47884a2df1f326ae99dc0a3c5dc3eb3c89c606f142a0c00a38fd137e0` |
| emitted response-server.js | `40fbbfa33375caa112763b105ab72122317b20e5a0251b029750004daddf3fda` |
| emitted response-protocol.js | `025363568b352e22a7df93e86553d44c4d518a227f86a41fb47d28f82482381c` |
| unchanged emitted response-reader.js | `ace8eee3111f22376efe52ed2fd5d69c21afc79ccff52f0c931a5b6bd1bab554` |

## Source-to-wire map

The added page case is a disabled `button#delete-action` outside `div#delete-target`. The target is between retained `#delete-before` and `#delete-after` under `#delete-parent`; `#delete-outside` and the requester remain outside the deletion region. `#delete-child` uses the actual compound `hx-on="delete-probe -> null"`. The host waits for actual startup/body-process readiness, retains native refs/text, then captures the child’s actual `_htmx` raw object and exactly one live listener record whose source is the child, event name is `delete-probe`, and handler is callable. It never dispatches that event.

The partial GET is `/response/delete-cleanup?runId=<run>` with exact source `button#delete-action`, target `div#delete-target`, page URL and existing request headers; body is empty. The server returns HTTP 200 with an empty string. Wrong target and wrong source return 422. At before-swap the host checks one real main task, exact target, delete style, `swapEmpty === false`, and native empty `DocumentFragment`.

The host requires one aggregate before/after/finally swap, zero before/after-settle, and one child-only cleanup pair while connected. It verifies the same raw object/listener, marker true then false, disabled requester and held indicator at both hooks. Final request evidence checks raw and mutable status 200, swapped state, empty response text, null request body, original target/source/context, detached target and child absent by ID, child raw retained but unpowered, parent/siblings/outside/requester identity and text preserved, adjacent cleanup order, zero custom style callback calls, and no errors. The existing post-finally callback verifies the original button is enabled, request classes are absent and target/child remain removed before restored ACK.

Protocol retains the previous 5/5 app and 12-control / 3-accepted-ACK cutoff. New wrong-target and wrong-source responses are 422; the valid body is exactly empty HTTP 200; ACKs are accepted at 0/1/2. Final totals are 11 application attempts/arrivals, 18 control/ACK attempts, and 9 accepted ACKs. Candidate delete remains unrun; no browser/IAB action occurred. This does not measure cleaned-child event dispatch, raw `_htmx` deletion, or the removed target’s swapping class.

## Checks and actual protocol

Pinned Deno: `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno`; CLI: `target/release/lykn`. Current source check and warnings-as-failure Lykn lint passed; raw streams are `checks/source-check-05.*` and `checks/source-lint-03.*`. Normal example build passed from `examples/htmx-v4-host` using the absolute source CLI, pinned PATH and owned DENO_DIR; raw streams are `checks/example-build-final2.*`. The host fixture output hash above is from that actual normal build. `git diff --check` passed before commit. CDC independently ran Deno check on exact pair02 with exit 0, stdout/stderr paths `checks/pair02-deno-check-cdc.{stdout,stderr}` under the owned cc04 scratch. Its native event is `checks/pair02-deno-check-cdc-original-native-event.jsonl` (SHA-256 `5b6aae14…dc4b5`, process 2580). The normal example build’s server/protocol/reader emissions match the source-root copies byte-for-byte. The earlier missing-reader Deno check failure is preserved. The extra generated Deno lint was diagnostics-only exit 1 and is not an issued gate; no generated output was edited to silence it.

Earlier source parse failure (extra close), lint shadow-warning failure, and direct generated compile EPERM are preserved in `checks/`; later current source/lint/build/compile attempts passed. A non-escalated commit attempt also failed EPERM as described above.

Port 8275 was free before launch. The first server bind attempt failed with sandbox `PermissionDenied`; the identical narrow command succeeded under escalation, session 40389, actual PID 9780, listening only on 127.0.0.1:8275. Its stderr retains the listening banner at `server8275-retry.stderr`. The first protocol driver attempt failed before connection because sandbox localhost access returned `Operation not permitted`; the same driver then ran with narrow localhost permission and exited 0. Captured driver stdout is `protocol8275-retry.stdout` (4,822 bytes); stderr is empty. The original native event capture records driver process 20284, exit 0 at `protocol8275-retry-original-native-event.jsonl` (SHA-256 `6291a7d6…01c75`), and server session 40389, exit 130 at `server8275-original-native-event.jsonl` (SHA-256 `6bc827e2…52f8`). The driver’s first passive health call asserted zero attempts, controls and accepted ACKs before its cases.

After the driver, passive `/health` and full `/receipts` were captured directly. Files are `health8275.{headers,json}` and `receipts8275.{headers,json}`. Terminal health: 11 attempts, 11 arrivals, 18 controls, 18 acknowledgements, 9 accepted, no server errors. Full receipts body is 21,487 bytes. Both curl captures exited 0. The owned server session was stopped by Ctrl-C, tool exit 130. The post-stop compound command printed no listener, but its standalone `lsof` exit was not preserved there; CDC later observed standalone `lsof` exit 1 with no listener. The four source hashes and host/server/protocol/reader emission hashes were checked after shutdown and match pair02.

Only the four assigned fixture sources changed. Runtime, API, unit, prelude, reader, entries, package and configuration remained unchanged. Existing unit and early canonical Make are unchanged-input carry-forward only. CDC owns fresh 8276 staging; this author did not launch it or send any request there.
