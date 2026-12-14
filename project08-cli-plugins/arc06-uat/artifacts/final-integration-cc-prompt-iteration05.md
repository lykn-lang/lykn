# Final integration — bounded freshness repair05

2026-12-13. Same Luna6/high CC/sole reviewer; current assignment is this
correction plus retained04/contracts. Root explicitly authorized this concrete
product repair within current integration, not a new feature/slice or a reset of
old slice budgets. No book/setup/registry semantic defect is inferred.

## Exact defect and binding two-path repair

Clean v4 source156e382221818ea7db0d2230b4b0bcc5574cee22/tree
3621ab1da5add9154d4ab171aadaf81bf91cd85e is the input; book2f is unchanged.
The single04 full gate failed native MAKE2/inner Rust101: generated hygiene
17/18, exact `actual_lyk_policy_and_test_preflight_use_exact_source_root_names`
reported stale root JS outputs after normal fresh-artifacts. New dist4 passed.
Keep its raw/result unchanged; dependent book gates did not run.

Root proved macro-imports-deno.js source mtime1797220658 > build1797211266,
while native cmp0 showed identical bytes. compiler.js's pair matched both
mtime and bytes. New byte-only copy_js_to_build skipped refreshing equal-byte
but newer authored source, while retained main.rs freshness guard compares
source/build mtimes. Normal `lykn build` therefore could not satisfy that guard.
Root/CDC/sole read the exact copy/guard/test path; no wider diagnosis is needed.
Discovery `D-2612-FRJS` is routed to this preserved assignment/current arc.

Edit ONLY `crates/lykn-cli/src/dist.rs` and
`crates/lykn-cli/tests/dist_live_outputs.rs`. Recommended minimal copy condition:
copy if bytes DIFFER OR the selected source is NEWER than target. Reuse the
earlier conservative metadata fallback (unavailable target metadata requires
copy); retain normal DistError handling. Preserve current-output staging filter,
member/nested ownership and old-source/different-byte takeover behavior.
Do not weaken main.rs guard/test, touch timestamps as a workaround, wipe cache,
add stamps/manifest/protocol/dependencies/helpers, or change another source path.

Add one test in existing dist_live_outputs target, proposed name
`byte_identical_newer_authored_source_refreshes_cached_output`. Existing Fixture
can select `./main.js` in package config and write a small authored JS source.
Warm-build through real CLI; assert source/output bytes match. Set ONLY private
fixture output mtime to UNIX_EPOCH+946684800s and source to +946684802s (both
past), using existing FileTimes pattern. Assert actual target<source and equal
bytes as preconditions. Real `build` must then preserve bytes and leave output
mtime>=source. Old byte-only code must fail this assertion. Retain existing
different-byte/newer-cache takeover test unchanged: mtime-only copying must
still fail that opposite case. No mirror/private-helper-only oracle.

## Ordered execution and return

Read this correction fully; reuse prior guides/intake. New relevant reading is
only exact dist copy function, existing four dist tests, main freshness guard
and failed hygiene replay already named above. After coherent delta ack root
transfers source/index authoring for EXACT two paths plus build/test outputs;
root Git writes stay frozen until return. All codehome mutations escalate UP FRONT.

1. Add regression and execute its exact native selector once against old copy
   code, preserving real selected-test RED (not zero tests). Then implement the
   minimal OR condition and format/check only the authorized delta.
2. Commit both named paths on existing v4 using FULL message FILE
   `/private/tmp/lykn-arc06-dist-freshness-commit.txt`; actual body must show
   adjacent Codex/Billo AI trailers. Native Git only, no rebase/reset/force.
3. Run NORMAL `make fresh-artifacts` at committed fix BEFORE focused hygiene:
   it refreshes release binary and root JS outputs used by its guard. No manual
   touch/cache purge/skip. Run locked/all-features `dist_live_outputs` target
   (now5) and exact failed hygiene test (1), preserving actual native results.
4. ONE unchanged full `make check`, then ONLY after success the assigned fresh
   source-resident binary hash/actual book2f whole docs/normal mdBook+EPUB
   integrity sequence. Preserve exact gates/counts/hash; no duplicate finished
   invocation. A new failure stops affected execution for root.

Append causal/red/fix/ref/gate results to existing final-integration-execution.md;
use distinct directly needed `final-integration-freshness-*` raws, no new report/
archive/framework. NO Python execution; all authored helper/orchestration/
validator/evidence/JSON logic must be Lykn, not Node/JS/Ruby/shell-as-logic.
Native direct commands and product Rust regression tests are proper.
Return all source/index/build/book-output leases immediately after commands.

Sole reviewer independently owns repaired source/assertions and affected39
(dist5/package-dist9/add15/import10), plus applicability of prior controls.
This is a PRODUCT repair, not merely CI metadata. The user's one-Ubuntu/latest-
base continuation remains current; root assesses the exact reviewed payload
within that authority after sole PASS. No automatic new Operator approval gate
is created, and no tools/permissions/gate/job expansion is authorized. No CI
attempt/push by CC.
All28/latest Linux/canonical closure/ff/human endpoints remain held.
