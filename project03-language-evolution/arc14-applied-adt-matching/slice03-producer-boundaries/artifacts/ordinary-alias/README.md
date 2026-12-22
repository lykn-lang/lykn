# S03 iteration 07 · writable wrapper aliases

CDC accepted the repair at `11a59fa83cea03d60e07dd8558fad03ae348f8cf`.
The task commit matches the independently reviewed diff byte for byte.

The [original program](../native-wrapper/controls/late-alias-return.lykn)
used to pass native checking, throw on a numeric return in checked
output and print `changed` with assertions stripped. After a callback
mutates the option inside a crate, giving the crate another name cannot
recover evidence that the option still contains a number. A typed call
must reject the argument. Reading the actual field dynamically may
still return `changed`.

## What changed

Native checks guards and bodies even when it cannot establish the
applied type of the matched value. A pattern masks the outer names
it binds. Local bindings see earlier initializers in order and the
checker restores the enclosing scope on exit. This also covers
grouped binds. An unrelated fresh option can still be passed to the
typed function.

Strict Public and browser share the expander. It remembers which
names lost their applied type evidence, tracks aliases and follows
the affected payloads into separate nested matches. That history
triggers checking but cannot supply a type. The earlier shadowed
Reflect test now requires rejection at the typed call and separately
executes the same mutation with a dynamic read. No syntax, generated
representation or assertion policy changed.

## Verification

Two Luna 6 High CC assignments covered the native and JavaScript
changes. Sol 6.1 High CDC used a separate detached worktree. The
coordinator used another checkout for the combined gates. The task
branch is `codex/p03-a14-s03-producer-boundaries` at base `ade5f1bc`.

| Evidence | Result |
| --- | --- |
| [Full gate](make-check.log.gz) and [post-commit cited paths](cited.log) | `RUST_TEST_THREADS=1 make check` passed, including 1,420 Rust library tests, workspace integration tests, 1,879 Deno tests and 495 documentation tests. Cited paths passed for 66 documents. |
| [Independent review](independent/verification.md) | [120 native observations](independent/after-summary.json) and [100 binding, 16 alias order, 24 JS observations](independent/extra-summary.json) matched. Independent focused tests passed for [39 Rust](independent/audit-final-native-focused-tests.log.gz) and [27 JS](independent/audit-final-js-focused-tests.log.gz) cases. |
| [Coordinator replay](controls/README.md) | 160/160, including 47 stale admissions now rejected. All 70 [scope checks](scope/after.json.gz) matched. |
| [Browser](bundle/size.log) | Deno 2.7.7 produced 103,381 gzip bytes, 754 more than iteration 06 and 7,211 below the 108 KiB cap. The existing astring condition warning remains. [16 original](bundle/after.json) and [12 extended](bundle/extended.json) bundled observations passed. |
| [Prior wrapper](after-summary.json) and [producer boundaries](boundary.log) | 112/112 prior expectations matched. Of 120 boundary observations, 114 matched the prior log exactly. Six native rejections now also identify the offending argument to read-number or read-string. |
| [S01](../restart-s01/observations.json.gz) and [reconstruction](../restart-reconstruction/verification-final-corrected-oracles.log) | 380 observations identical after checkout path substitution, including 28 historical diagnostic differences from the original S01 capture. All 108 reconstruction checks matched the retained log byte for byte. |
| Book at `c4db3d1` | [48 runtime observations](../typeof/cdc/book/book-candidate-final-observations.json) identical. [24 enabled fences passed](fences.log.gz), four explicit skips. No Book edits. |

The five-file diff SHA-256 against the base is
`d7044c1ccc063a64ab4b06999ab72cb943d237f43e1defba0f92de58f2221ed0`.
The release-mode CLI in the coordinator checkout hashed to
`6ac67cc960b3dba210a64f5b0e0b863b320b65fd41d402365beeb53f35e80646`.
Canonical, embedded, built and distributed expanders all hashed to
`a51a411403ff599cd4ece58e8e111c55c7c294bf3facdd15f11e0667941bc106`.
The minified browser bundle hashed to
`6473712fa639fc573f1b978ac846069accf22d66f28c1610bfb1d260eae2d05a`.

CDC also verified [48 before/after scope and original witness observations](independent/scope-summary.json).
The [review archive](independent/review-logs-and-diffs.tar.gz) retains the
raw logs and patch snapshots. Copy the independent helpers and inputs into
`target/alias-review` at the compiler root. Rebuild at `ade5f1bc` first,
retaining the debug binary and a copy of `target/lykn/build` under
`target/alias-review/baseline-build`. Repeat the debug build and
`target/debug/lykn build` at `11a59fa8` before running the candidate
commands in the review. Recompile the Public helper and run it with
`after` in place of `before` before the extra summary.

## Corrections and limits

- The coordinator expanded the first 80 and 120 rows to distinguish
  the unrelated bound seed diagnostic from the real Public call.
  The [first verifier](controls/verify-initial.lykn) had an invalid
  [cond clause](controls/verify-initial.log). The final drivers still
  emit unused-binding warnings in loops. See [compiler output](attempts/probe-compile.log).
  CC discarded a JS run against stale build output and rebuilt before
  relying on the focused results.
- The [native draft](attempts/native-preview.patch.gz) rejected a fresh
  shadow. CDC found a second-name leak in grouped bindings, and
  [alias-order probes](independent/alias-order-draft-matrix.log)
  showed why checking only later names was insufficient. The first
  [combined run](attempts/make-check.log.gz) failed creating a shared
  kernel-test directory. A [serial replay](attempts/runner.log.gz) passed.
- The [next candidate](attempts/82d3387/candidate.patch.gz) passed
  [make check](attempts/82d3387/make-check.log.gz) and the original
  matrices. An unused import was removed before JS tests ran.
  [CDC's separate nested match](independent/inputs/nested-unproved-match.lykn)
  still threw on both JS entries in both profiles. The coordinator
  [reproduced both bundled failures](attempts/82d3387/extended.json).
  The final build retains the provenance of each unproved local
  binding when copying a scope.
- Native still requires a directly checked binding for the inline
  generic constructor in the local control. JS still rejects a nested
  applied annotation in the fresh let [on the baseline](independent/typed-let-baseline-observations.json)
  and candidate. Neither extension is part of this repair.
  The results do not close S03 composition or authorize promotion.
