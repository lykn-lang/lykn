# Slice 02 retention assessment

**Proposed complete for the replacement corpus and surviving controls.**
The original 31-source packet remains unavailable in the evidence inspected.
This does not establish source-for-source parity with that historical packet.
Independent disposition and slice closure remain open.

## Source and stage identity

| Stage | Source and artifacts |
| --- | --- |
| Promoted build and dist | `36da0b1496e1ffd2024b519e9530421993cda201`, archived with `git archive` into `/private/tmp/lykn-retention-base`. Built the release CLI with Cargo offline, then ran `lykn build`, `lykn dist` and `lykn build --browser` there. The checkout is retained for review. |
| Integrated build and dist | `lang/.worktrees/0.6.x`, `release/0.6.x`, clean at `5b895dcd23c02cd6c585ded44525483c4b51ed63`. Build uses the root `project.json` import map to `target/lykn/build/`. Dist uses `target/lykn/dist/project.json`. Both are real staged outputs. |
| Classic | The promoted bundle was built in the archived source. The integrated bundle is the reviewed output in `lang/.worktrees/p03-a14-s03/dist/lykn-browser.js`. This is a separate browser route, outside the 280-row denominator. |

The rebuilt promoted CLI SHA-256 is
`1fd2cf5de76a4bd44d00d2eeae5a44acd534fae666dba376eec289006e781aa1`.
It differs from the historical receipt's binary hash. The source is the
promoted Git tree; this replay makes no binary-identity claim. The integrated
CLI SHA-256 is
`9d53769778359a035f2554e0e8c9899ed32a06430e4ef86fd5e3b523a22af1e4`.
Build and dist `lang/expander-core.js` both hash to
`204babdb15f86bccf7db52d91a872cc08a4af2994ac64e0c2c48dd48e1fd55ee`
at the promoted source and
`8d070710be486a5298087d94edd45b7a649d3eb2bf15d6ca0f83779d2a3c90ae`
at the integrated source. Classic bundle hashes are respectively
`a72ad0d6d9ac6cf8d8cabdb8ae0b7aa632a8fa26d33596eca0aa00b74398c502`
and `d6f6e2224ab13c4775c635209088af909a4b37106c6a9acdad70440a3799171e`.
Deno 2.9.6 ran the replays.

## What was recovered

The [Slice 02 verification receipt](../../../slice02-nested-evidence-guards/artifacts/verification-receipt.md)
records 31 sources, 310 observations per workspace/stage, and 11 classic
browser cases. The [prior retention account](../composition/retention/README.md)
records the missing original packet and its unsuccessful first extraction.
The replacement uses 16 literals from the promoted product test at
`36da0b14:test/forms/parametric-type-construction.test.js`, the retained
applied-result witness, and additional controls. The exact extraction is in
`sources/retain.lykn` and the promoted text is included. These are not the
original 31 source files.

The 28 sources cover all three nested result outcomes, missing inner cases,
wrong sinks and owners, correlated products, recursive patterns and gaps,
unknown hosts, literal constraints, shadowing, once-only evaluation, normal
and throwing guards, captured primitives, stale ordinary values, frozen
scalars and mutable children. Each runs with v1 and frozen-outer-v2 through
native check, checked and stripped emission, strict Public and browser.
The classic bundle adds 56 observations from those same sources. Its
denominator does not prove the identity of the historical 11 cases.

| Stage | Oracle |
| --- | ---: |
| Promoted build | 280/280 |
| Promoted dist | 280/280 |
| Integrated build | 280/280 |
| Integrated dist | 280/280 |
| Promoted classic | 56/56 |
| Integrated classic | 56/56 |

The promoted oracle preserves the historical applied-result rejection.
The integrated oracle requires `Some` on execution and successful check.
The [row comparison](receipts.tar.gz) reports no build/dist outcome changes
within either version after normalizing only the scratch path in exception
stacks. It also compares all successful generated files byte for byte
between stages, 116 at the promoted source and 124 at the integrated source.
Across versions, exactly ten observations change, all for `applied-result`
across both profiles and five routes. The 116 previously successful
generated files remain identical. The eight newly generated files correspond
to its four emission routes and two profiles.

## Surviving Slice 02 controls

The four original [control files](../../../slice02-nested-evidence-guards/closing-report.md)
and depth generator were run separately. Each stage has 40 route/profile
observations and four native check-only frontier observations. All 44 pass
their explicit inherited-behavior oracle at each of the four stages. These
are supplemental observations, not additional unique members of the
28-source corpus.

| Control | Observed at both versions and both stages |
| --- | --- |
| Direct throw in guard | Check admits. All four emitted routes fail with `SyntaxError: Expression expected`. The registered direct-throw defect remains open. |
| Opaque failed guard | v1 rejects stale numeric evidence on all routes. v2 executes to `7` because the selected outer is frozen. The replacement corpus separately exercises a mutable nested child. |
| Typed direct formal | Native v1 rejects the return proof; native v2 and both Public/browser profiles print `7`. This preserves the recorded native direct-formal limit. |
| Wrong sink without return annotation | Native v1 admits and checked execution throws a string assertion error; stripped execution prints `7`. Native v2 rejects the payload mismatch. Public/browser admit and throw the string assertion error. This is a limit, not static rejection on every route. |
| Depth-32 frontier | Native check accepts the complete source and rejects the gap with `List:Cons` in both profiles. Deep emission and runtime were not tested. |

## Other recorded obligations

The [iteration 10 retention receipt](../typed-match/README.md) records the
separate S01 reconciliation of 380 rows from 48 witnesses, with 375 retained
outcomes and five newly successful applied-result routes. Its
[reconciler](../typed-match/reconcile.lykn) explicitly checks those five.
The earlier 287 S01 oracles are a historical count, not 380 independently
re-established assertions. The S02 checkpoint's 270 observations and
24 targeted native plus four staged negatives describe earlier checkpoints.
The present controls do not recover those original packets or prove their
exact contents. The depth check establishes completion, not the earlier
464 ms performance result.

The Book, full combined gate and pinned browser size have separate receipts.
The replacement classic run does not reproduce the in-app browser session.
No publication or promotion was performed.

## Replay and attempts

`receipts.tar.gz` contains Lykn sources, source fixtures, raw observations,
comparison results and logs. Extract it into scratch space. The original
`retain.lykn`, `classic.lykn`, `compare.lykn` and `verify-retention.lykn`
come from the existing composition and typed-match artifacts. The supplemental
driver and verifiers are new. Run with a populated Deno cache and compile the
Lykn helpers using the integrated CLI.

For each stage, use a separate copy of the source directory with an empty
`target/`, and run `retain.mjs` with the native CLI, that stage's config,
and the phase name `base-build`, `base-dist`, `new-build` or `new-dist`.
Grant read access to the scratch copy, write access to `target` and the
named phase JSON, and run access to the native CLI and Deno. The driver
compiles and runs the Public helper from `target/compile-public.js`; compile
`compile-public.lykn` there first. Run the original comparator on each
promoted phase and the updated verifier on each integrated phase.

Copy the generated `target/*.lykn` inputs into `fixtures/`. Concatenate the
corresponding classic bundle and compiled `classic.lykn` output into one
scratch script, then run it with read access to scratch, write access to
`target` and run access to Deno. Copy `target/classic-observations.json`
to `classic.json` and run the corresponding oracle. Compile and run
`compare-stages.lykn` with the four absolute scratch roots in the order
above and read access to them. It writes `target/stage-comparison.json`.

Run the compiled frontier generator in the supplemental scratch directory
with write access to the two generated frontier files. Run the compiled
`supplement.lykn` with CLI, config and phase arguments for each stage,
then run the compiled summary and verifier. The verifier expects the four
phase JSON files together under `target/`.

The first four stage runs completed their loops but could not write the
phase JSON because the initial write grant covered only `target/`.
Their logs remain in the packet. The corrected grants name the phase file.
The first integrated-dist retry also used a mistyped CLI path and stopped
with `NotCapable`; the corrected run succeeded. The first stage comparator
counted scratch paths in expected exception stacks as differences. The
final comparator normalizes those paths only. Its first compile also had
an unmatched parenthesis, then a rejected bare `set!` binding. The final
source uses an array of emitted keys. The original failing retention
extraction remains in the prior composition archive.
