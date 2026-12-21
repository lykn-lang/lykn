# Independent L2 candidate verification

Prepared 2026-12-21 by CDC; candidate execution awaits the final compiler pin.
All new drivers, generators, command construction, JSON and verdict logic are
Lykn. Helpers were compiled with actual L1 CLI `06cc2343`; the generated
verification driver passed actual `deno check --no-config`. No shared build,
mock, fake service, Python or foreign research script was used.

## Population and exact outcomes

`matrix.lykn` preserves the original P11 four-case by six-context matrix:
24 cells, including eight C3 return/formal cells. It now records exact tag
stdout, expected primary category, owner and missing parameter. The runtime
observation was narrowed from object pretty-printing to the actual case tag,
so harmless host formatting changes cannot move the oracle.

| Constructor | Return/formal/join/typed bind | No context | Conflicting context |
| --- | --- | --- | --- |
| Some 42 | success; stdout `Some` plus newline | success; same stdout | static `incompatible` payload |
| None | success; stdout `None` plus newline | static `unresolved`, Option.T | static `incompatible` at Some's numeric payload under expected string |
| Ok 42 | success; stdout `Ok` plus newline | static `unresolved`, Result.E | static `incompatible` payload |
| Err missing | success; stdout `Err` plus newline | static `unresolved`, Result.T | static `incompatible` payload |

Normal join conditions are actual `(Boolean 1)` calls, so both alternatives
are statically admissible while the first is selected at runtime. The matrix
has 17 positive and seven negative cells. The eight callable-context cells
remain C3, not credited to a C1/C2 pass.

`acceptance-edges.lykn` adds exactly ten absent dimensions, rather than
repeating the existing C1/C2 positive/escape/mutation matrices:

| Added case | Exact expected result |
| --- | --- |
| Literal true, dead incompatible Some | success, `42` plus newline |
| Literal false, dead numeric Some | success, `tea` plus newline |
| Typed Option<number>, dead incompatible Some | success, `42` plus newline |
| Typed nested Option<Result<number,string>>, dead wrong Ok payload | success, `42` plus newline |
| Reachable None, dead Some cannot solve it | static `unresolved`, Option.T |
| Reachable Ok, dead Err cannot supply E | static `unresolved`, Result.E |
| First cond test true, dead incompatible else | success, `42` plus newline |
| First cond test false, dead Err cannot supply E | static `unresolved`, Result.E |
| Both nested alternatives normal under an expected instance | static `incompatible` at wrong inner payload |
| Real erased singleton and descriptors | exact seven output lines listed below |

The ABI source creates one Option owner at multiple applications, a second
Other owner, and the same Option.None at number/string. It performs real host
descriptor and prototype inspection, then an actual payload mutation after
all typed construction. Expected stdout:

```text
true true
true true true
false false true
false false false true
true true
true 3 2
changed
```

These establish shared None identity and freezing; writable/configurable/
enumerable payload; protected enumerable tag; protected hidden symbol brand;
same token for two Option applications and different token for Other; ordinary
Object prototype and exactly the erased own keys; and retained writable ABI.
Namespace and factory counts still require emitted-output/source inspection;
this runtime test does not claim that private factories are exported. Separate
module reevaluation, F1 freezing and M1 imported identities stay outside this
local test's claim.

## Driver and diagnostic oracle

`verify-candidate.lykn` reads the real manifests, writes each actual source
under `target/acceptance/LABEL/`, invokes native check and checked/stripped
compilation, strict Public, browser API and non-strict Public, then executes
every successfully emitted program in a separate real Deno process. Each
observation records exact executable, argument array, status, streams, primary
semantic diagnostic, category, runtime status and verdict.

Success requires code 0, no primary error, and exact runtime stdout with code
0. Warnings remain in the receipt. Static negatives require code 1, a primary
semantic error and the requested category. Unresolved cases additionally name
the owner and exact `.T`/`.E` slot. A lint/unused-binding warning, panic, module
resolution problem, permission failure, runtime TypeError or unsupported-stage
message cannot stand in for an incompatible-payload diagnostic. The native
span and Public location differences remain visible for manual source review;
this driver does not claim improved location parity merely by extracting an
error line.

Non-strict Public is recorded distinctly. For these generic-declaration inputs
it must deliberately reject at the known unsupported generic/type-name boundary
(or a new explicit requires-strict diagnostic); strict-route success does not
count for it. A future intentional change of that mode requires updating its
contract and oracle explicitly.

Full C3 has 34 sources and 204 route observations: 23 positive, 11 negative.
With strict/native/browser behavior as specified, 92 actual emitted-program
executions must succeed. Non-strict contributes 34 separately recorded static
rejections. C1-only/C2-only or native/public-only selection reports its actual
smaller denominator and cannot be labelled a full C3 pass.

## Real invocation after pinning

Use the CDC directory as cwd. The existing isolated environment is:

```sh
export PATH=/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/tools:$PATH
export DENO_DIR=/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/gate-deno
export XDG_CACHE_HOME=/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/gate-cache
```

The generators have already materialized `target/matrix/cases.json` and
`target/acceptance/edges.json`. Compile the existing `compile-public.lykn`
and the driver using the actual pinned CLI, writing only into CDC target.
Then invoke the actual Deno binary with the pinned candidate's existing Public
build/import config; no build is performed by this reviewer:

```sh
deno run --cached-only --no-config --allow-read=target/matrix/cases.json,target/acceptance/edges.json --allow-write=target/acceptance --allow-run=PINNED_CLI,ACTUAL_DENO target/verify-candidate.js PINNED_CLI PINNED_CONFIG candidate C3 all
```

`native` or `public` may replace `all` for a separately labelled checkpoint.
Public children get their actual pinned config and read/write access only to
CDC `target/acceptance`; the parent process itself imports no compiler module.
Capture the real command stdout/stderr to `target/acceptance/candidate.log`.
The durable raw receipt is `target/acceptance/candidate/observations.json`.

Retain the parent's already reproduced real C1/C2 matrices and full gates as
separate evidence. This population adds independent specificity; it does not
replace all source/reader/formatter/macro/kernel/browser/embedded/package,
size/benchmark, guide or Book acceptance. Reconcile every stage and held
boundary against the final source diff, not just the aggregate driver exit.

## Paired Book read

The current §10.8 draft accurately distinguishes None's missing argument from
a missing payload, explains explicit typed-bind repair and erasure, treats a
throw as no normal result, and passes nested expected context inward. It keeps
the shipping-desk pattern example concrete rather than claiming L3 generic
pattern proof. The extra `+` on the final heading was reported and is now
corrected in the working draft. Minor wording: “returns a number ... and a
string” in the two-path introduction actually means constructs Ok with a
number and Err with a string; the shown code and subsequent explanation make
the intended Result clear. No additional proof claim was found in this read.
