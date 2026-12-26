# S01 independent verification

Sol CDC, 2026-12-26. **KFWD repair accepted within SF-01–03 scope** at
`ac262de08cb94b4ef7b2e6f73af3fcf9d012e21a`. This is a callable-proof
prerequisite, not lexical operator dispatch or a public package delivery.
Lead retains ledger/Git ownership and higher-scale acceptance.

## Candidate and review

The task `codex/p21-a02-composition` starts at `692c6bdd`. CC authored
`packages/lang/expander-core.js` and `test/forms/parametric-callables.test.js`;
the lead's refresh added the matching
`crates/lykn-lang/embedded/packages/lang/expander-core.js`. These are the exact
three committed paths. The final worktree is clean.
Compiler source SHA-256 is
`45038d8a3aa16e7f7ea4692891bfe8f8227155cc75b089db931376f653080b5c`;
test SHA-256 is `9ce5be1fcc7819641b5b7ad7a8c6ec94d16a1b3ee195e4e1ad24ffeb0d2d160f`.
CDC read the actual diff, the affected inference/invalidation path, existing
native rigid/opaque guards, all five new tests and CC's private return.

Evaluating `(start x)` previously cleared the local proof environment before
the later callback argument was inferred. The final repair retains only
function facts identical to the current rigid function's declared parameter
facts, following a call to such a parameter. The current binding/fact must
match, so a different shadow cannot recover the outer signature by name.
The existing checked-body operation/mutation guards constrain this category.
Arbitrary functions, abstract held values and payload facts are not retained.
Explicit write invalidation still clears evidence. No AST/call reordering,
operator/package special case, general capture widening or Rust change occurs.

Correction01 removed the provisional module write-name scan. It had mixed
lexical scopes and duplicated an incomplete assignment grammar, including
problems around raw operators and quasiquote/unquote. The final implementation
adds no scan or quote walker. Source/test snapshots and failed attempts remain
in CC scratch. One substantive correction was issued and preserved before
dispatch; the five-pass budget was not reset for fixture repairs.

## Independent observations

CDC used separate `target/p21-cdc/forwarding/{baseline,final}` copies, leaving
the Project21 research packet unchanged. Baseline CLI/expander matched
`66cb5cf1…` / `4015f809…`. After the lead synchronized embedded/staged mirrors,
CDC verified and copied final CLI
`dee54ec7d1e0b1cf067fc2f9f9e672bd385ef9e21e28f93362b3588c70795269`
and expander `45038d8a…`. Runtime is Deno 2.9.6, distinct from the lead's
separately pinned budget runtime. There were no CDC shared-build/stage writes.

| Row | Independent disposition |
| --- | --- |
| SF-01 | Reproduced before/after on four routes. Scalar-forward now gives `6`; direct Option and relay both give `n=0`. Native remains correct and Public/browser gain the missing proof. Full stdout and exits are checked. |
| SF-02 | Reproduced. Wrong-stage now reaches an actual conflicting A application diagnostic on all routes. A compatible B→B callback still invalidates an abstract held A, so rejection cannot be credited to an unrelated argument mismatch. Existing write/frozen guards remain; different lexical signatures cannot recover outer facts. Independent noncommutative stages produce `10`/`18`, exact construction order and once-per-call traces. Unrelated scoped cell reset and raw shift print `6`/`4` without poisoning parameter proof. |
| SF-03 | CDC independently passed all five added product tests with repository config, 0 failures and 32 explicit filters; each exercises both JS entries. CC passed the complete 37-test file. Lead reports final `make check` exit 0: 2,478 Rust tests in 70 suites, 2,000 language tests with 121 steps, 502 docs, committed citations 66/601; historical comparison has zero residuals after known UORD handling. Lead reports bundle 116,928 bytes. Final pin and authored-source plus embedded-mirror scope were checked live by CDC; full gates/budget are lead-reproduced, not rerun by CDC. |

The primary scorer covers eleven sources × four routes per version:
baseline 16 executions/28 relevant rejections, final 28/16, no discrepancies.
All sixteen final negative routes remain rejected. The frozen-ADT case is an
existing early guard, not the evidence for compatible opaque-call safety.
The latter has a separate matching-argument witness and rigid-return diagnosis.

## Unsupported macro probe — separate disposition

CDC's initial expected-success scorer failed on two additional Public/browser
rows using unrelated `js:eval` in the generic source module. That first
`score.json`/log is preserved unchanged. After forwarding succeeds, the code
reaches `macro calls in modules with generic owners are not supported in L2`.
This is not credited as successful execution or repaired by KFWD.

With lead approval, CDC isolated a direct closure body `(finish (start x))`
that avoids the forwarding shape. Both release and final versions reject it
on Public/browser with the same macro diagnostic; both native routes print
`6` and `4`. The separate macro scorer covers two shapes × four routes per
version and confirms the baseline diagnostic preemption and retained macro
boundary. The lead independently reproduced a minimal version too. No macro
change or extra CC correction was introduced.

Accepted evidence therefore has 104 observations over 26 source/version native
checks: 88 primary plus 16 macro-boundary observations. A further four baseline
rows from CDC's invalid bare-binding `set!` fixture remain retained and
explicitly excluded. A valid unrelated cell-reset fixture replaced that
expectation. The final scorer paths are `target/p21-cdc/forwarding/score-main.*`
and `score-macro.*`; both have empty failures. `SCORE.md` gives portable commands,
denominators and archive exclusions.

CC's initial annotation/match/do fixture failures and interrupted malformed
shadow test remain in its focused logs. The extra closing delimiter caused a
preexisting reader hang; the lead owns that separate finding. The final
balanced shadow test passes. No reader repair or misleading timeout pass was
accepted. Build access was returned at firm freeze before the lead's refresh
and full gates. CDC/CC made no Git, release/main, Book, dependency or external
changes. No broader callable/import/owner-selection requirement is closed here.
