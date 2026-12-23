# What the retained tests establish

The [Slice 02 record](../../../slice02-nested-evidence-guards/artifacts/verification-receipt.md)
reports 31 sources and 310 observations per stage. That historical
result stands. The original input list and raw observations were not
recovered. A fresh fetch, the planning history, reachable objects and
reflogs, unreachable tree names, Book refs and the member lists of
16 Arc14 archives yielded the published fixtures but no complete
packet. See the [search inventory](search.tar.gz) and the
[earlier search](../composition/retention/README.md). This search
does not establish what remains on the original workstation.

## Retention decision

Use the reproducible comparisons below to judge the [planned Slice 02
behaviors](../../../slice02-nested-evidence-guards/slice-plan.md) on
`36da0b14` and `5b895dcd`. The [Slice 03 plan](../../slice-plan.md)
requires retention of the controls. No result here certifies source
identity with the missing 31, or that an unrecorded edge case was
covered. Do not add the populations as if all sources were unique.
If the original packet resurfaces, preserve it separately and compare
any extra cases with the release before carrying its verdict forward.

| Obligation | Replay and observed distinction |
| --- | --- |
| Nested family and payload | [28 replacements](../composition/retention/fixtures/) include `nested`, `absent`, `failed`, `missingInner`, `wrongSink` and `wrongNestedOwner`. Successful zero, absence and error paths differ. The omissions and bad uses reject statically. |
| Product, recursion and constrained rows | `pair` uses both substituted slots. `diagonalGap`, `recursiveGap`, `literal-gap` and `mono-gap` reject. Recursive direct and named tails return 2. The [retained frontier generator](../../../slice02-nested-evidence-guards/artifacts/recursive-frontier-generator.lykn) checks complete and missing cases at depth 32, without a deep emission or timing claim. |
| Guards, effects and isolation | `guardOnly`, `captured`, `stale`, `source`, `frozenOriginal`, `opaqueFailedGuard`, `frozenOuter` and `exception` distinguish guarded coverage, earlier captures, current fields, writes, stable scalars, mutable children and thrown calls. [Exact surviving probes](../retention-close/README.md) preserve the native guarded-formal limits and the inherited direct-throw syntax error. |
| Evaluation, dispatch and lexical scope | `once` prints 0 then 1. `open-host` takes its fallback. `shadowed` tests the form head. The [position probes](positions/prepare.lykn) include a rejected local rebinding of the generic owner. [Typed results](../typed-match/README.md) cover arm-local payloads and conflicting result uses. |
| Five positions | Each nested statement, binding, argument, explicit return and tail produces 14 on all execution routes. A separate opaque call in the return loses proof in both revisions. The [earlier S01 reconciliation](../typed-match/README.md) retains 375 outcomes and attributes five intentional changes. |
| Build and dist | [CC comparison](../retention-close/README.md) tests native check, checked and stripped emission, strict Public and browser for both profiles. Of 280 rows per stage only the ten applied-result rows change across versions. The new contract admits a previously rejected match, with `Some` on execution. Four retained files add 40 checks and the generated frontier adds four. |
| Browser and Book | A live browser replay of all 28 replacements under both profiles supplements the staged routes. [Teaching](../teaching-close/README.md) and [independent examples](independent/initial-review.md) cover the paired Book. |

## Additional position replay

The [first attempt and final inputs and outputs](positions/replay.tar.gz)
retain the initial return probes that used a function call. Their
rejection was reproducible on the old compiler. The final suite keeps
both negative cases and adds transparent arithmetic for the positives.
All four JSON outputs have SHA-256
`2697a12836e441d24b21410fe17d7c3d697a3b328c5df601a4fc4ac3013621b8`.
The [oracle](positions/verify.lykn) checks distinct keys, expected
diagnostic families, static status, actual output and runtime status.
It [passed 80 observations per configuration](positions/verified.log).

In fresh scratch with a `target` directory, copy
[retain.lykn](../composition/retention/retain.lykn) and
[compile-public.lykn](../composition/retention/compile-public.lykn).
Use absolute paths for the two built, staged roots and for `positions`.
Use Deno 2.9.6 and the integrated CLI for harness compilation.

```sh
"$cli" compile "$positions/prepare.lykn" -o prepare.mjs
deno run --no-config --allow-read=. --allow-write=. prepare.mjs
"$cli" compile run.lykn -o run.mjs
"$cli" compile compile-public.lykn -o target/compile-public.js
deno run --no-config --cached-only --allow-read=. --allow-write=. --allow-run="$native,$(command -v deno)" run.mjs "$native" "$config" "$phase"
"$cli" compile "$positions/verify.lykn" -o verify.mjs
deno run --no-config --allow-read=. verify.mjs
```

Repeat the `run.mjs` command before verification for `base-workspace`,
`base-dist`, `release-workspace` and `release-dist`. Select the matching
CLI and either the root `project.json` (points to built packages) or
`target/lykn/dist/project.json`.

## Live checks on December 22

The in-app browser displayed **56 distinct observations, 0 failures**
on the [classic page](browser/index.html). The [Lykn harness](browser/check.lykn)
compares compile messages, stdout and the intended thrown error with
[the earlier classic output](browser/classic.json), first rechecked
with the [typed oracle](../typed-match/verify-retention.lykn)
([result](browser/expected.log)). In a scratch directory copy the
page, [cases](browser/cases.json), classic output, the 28-source
`fixtures` directory and reviewed `lykn-browser.js` from
`lang/.worktrees/p03-a14-s03/dist` at `5b895dcd`. Check
[input hashes](browser/inputs.sha256) before use. The flat release
checkout's ignored bundle was older and was excluded. Compile
`check.lykn` to `check.js` and serve the scratch directory with
`jwebserver -b 127.0.0.1 -p 58262 -d "$PWD"`.

The [attempt logs](browser/attempts.tar.gz) retain a rejected method
call on a computed receiver, invalid JS from expression-position
`try`, and the first page load that stalled before requesting JSON.
The final helper uses a named receiver and statement-position `try`.
Serving the same compiled module as `.js` allowed the replay to finish.
The initial browser automation session had to be reinitialized.

In the rendered Book at `9c769baf`, §10.8 showed “Give both match
arms an expected result” and the two payload types. Following
“Chapter 14’s boundary example” reached `#validate-captured-reading`.
Returning and following “applied version” reached
`#rebuild-applied-reading` with the NaN explanation. Both local
servers were stopped after inspection.
