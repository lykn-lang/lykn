# Independent full-check API assertion finding

## Exact failure

The full `make check` at source HEAD `548ed71f4a01397b60f571ee149e630e7ad18c0e`, tree `826ebb44da7b23632de0685918973bc3211a09f8`, completed with tool exit 2 (parent-recorded session 30863). The preserved `fullmake/make-check.stdout` shows common checks passed: dependency check, cited-path check (64 documents; 601 historical citations), release build, Clippy, formatting, Lykn syntax, and Lykn source lint. Fresh test artifacts built. The test suite ended `FAILED | 1788 passed (94 steps) | 1 failed`.

The one failing assertion is `v4 host exposes the finite init API and selected consumer methods`, from generated `target/lykn/test/test/surface/htmx-v4-host_test.js:12`. The emitted test expects four keys; the actual extension `init` argument has those four followed by `parseTriggerSpecs` and `onTrigger`. The same mismatch is printed in the retained Make output. This is an outdated exact test expectation, not a product implementation failure.

The source assertion is [test/surface/htmx-v4-host_test.lykn:11] in worktree `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`, at the exact source commit above. `lib/htmx/v4-runtime.lykn:1390-1396` constructs the object in this order:

1. `HCON`
2. `attributeValue`
3. `htmxProp`
4. `triggerHtmxEvent`
5. `parseTriggerSpecs`
6. `onTrigger`

The final two values are the actual `parse-trigger-specs` function imported from `lib/htmx/v4-triggers.lykn` and `on-trigger` defined in `lib/htmx/v4-runtime.lykn:1092`. The focused test currently checks function types for the first four fields but not these two. A scan of `test/surface` found no other literal exact internal-API roster expectation.

## Minimal test-only correction proposal

Change only `test/surface/htmx-v4-host_test.lykn`: update the exact expected ordered key array to the six names above, and add adjacent `typeof api:parseTriggerSpecs` and `typeof api:onTrigger` assertions expecting `"function"`. Keep the existing four field checks, selected public `htmx` method checks, successful registration result, and duplicate-registration rejection assertion unchanged. Do not alter the implementation or soften the exact roster assertion.

## Gate and evidence boundary

`Makefile:201` defines `test` as `test-rust test-suite test-docs`; `test-suite` is at `Makefile:239-243`, and `test-docs` at `Makefile:257-261`. The recorded `make check` reached and failed in `test-suite`, so documentation tests were not started. This reviewer did not rerun a focused test or any Make target.

Previously accepted runtime, native, protocol, staged-package, and cold-consumer evidence remains applicable to production/package bytes: the proposed correction is confined to this test file. The test correction and a subsequent full Make check remain pending; no new pass is inferred here.
