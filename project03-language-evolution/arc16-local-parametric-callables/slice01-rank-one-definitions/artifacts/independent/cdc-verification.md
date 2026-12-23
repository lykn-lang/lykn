# Independent C1 verification

**Disposition: ACCEPT the settled bounded C1 increment.** No blocking finding
remains in the reviewed candidate. This is independent implementation and paired
teaching verification, not authorization for C2, module delivery, propagation,
publication or release.

Reviewer: fresh Sol 6.1 High CDC context `/root/c1_cdc`, separate from native CC,
Public CC and the coordinating/documentation context. The reviewer authored and
executed the adversarial consumers independently and made no product changes,
shared builds, index updates or commits.

## Reviewed identities

| Input | Identity |
| --- | --- |
| Source | `codex/p03-a16-c1`, `4c124abfc76759fdeacb4bb2e174676fe4f6971c` |
| Source delta, `git diff HEAD^ HEAD` | SHA256 `567e77215de3971af6f5c8b38af176cfb74650348b873f862e6274e259e1abfe` |
| Paired Book | `codex/p03-a16-c1-book`, `94724827f3424b7f4a59a4379353147858e67f95`, clean |
| Copied final CLI | SHA256 `53c3d7d35d70d75ed4d94d34bce958805df47fbff805ec10616a7e597f62448f` |
| Source/embedded/build/dist Public implementation | Identical SHA256 `46856de36b3a3cc19e256f014b5d8d5576024cad705c8baeffca4327684efd80` |
| Copied final classic bundle | SHA256 `1787e119812b865da8d8eae5e4f7059871fd70796a6690ea868911aedcb5e354` |

The committed source delta is byte-identical to the frozen gate4 patch reviewed
before the coordinating context committed it. Product hashes also match the
coordinator's final component receipts.

## Reproduced results

All **706 final observations pass**, with zero unexpected admissions,
rejections, runtime results or panics. The corrected flat `let`, boolean changed
recursion and real `:else` cond probes are present in the final manifest.

| Independent run | Main | Extra | Total | Failures |
| --- | ---: | ---: | ---: | ---: |
| Native check/checked/stripped plus strict build Public/browser | 295 | 10 | 305 | 0 |
| Dist-config replay of the same five routes | 295 | 10 | 305 | 0 |
| Standalone classic bundle | 59 | 2 | 61 | 0 |
| Seven exact source guide/Book fences, five build routes | — | — | 35 | 0 |

The adversarial denominator is 59 main rows plus 2 separately retained
follow-ups. It is not 671 distinct programs: native controls are deliberately
rerun in the build/dist passes. The 35 teaching observations remain separate
from the adversarial matrix.

Admissions execute actual generated code in fresh Deno processes and match
exact expected stdout. Rejections require compile exit 1, no runtime execution
and no panic. The classic driver records thrown compilation failures rather
than depending on a native exit code. Native `check` is static-only; Public,
browser and classic do not expose a native assertion-stripping switch.

### Ledger coverage

| Row | Independent disposition and evidence |
| --- | --- |
| C1-01 | Verified scoped/independent binders, malformed signatures, arity, the exact unused-binder migration case, ordinary compatibility, data-key control and no panic. Inspected source classifier/binder/lexical changes and green full-gate compatibility tests, including nested/class-method diagnostics. |
| C1-02 | Verified uncalled and numerically called bad definitions, hidden branches, dynamic/foreign evidence, independent parameters, same-instance recursion, changed/mutual recursion and fail-closed unsupported return shapes. |
| C1-03 | Verified fresh independent calls, repeated-argument and expected-result agreement, nested ADTs, contextual empty Option, holes, invariance and the two repaired mutation/alias failures. |
| C1-04 | Verified exact stored signature, alias reuse, wrong arity, incompatible calls and rejection of bare/broad/object/foreign escape. |
| C1-05 | Verified the final native/build/dist/browser/classic consumers, diagnostic corrections, actual execution, one erased identity function and embedded parity. Inspected completed full-gate, size and component-pin records separately from personally reproduced checks. |
| C1-06 | Verified seven exact authored fences, rejection/repair narrative, erased-type boundary, generated HTML/EPUB prose/code and local navigation on the paired Book revision. |

### Diagnostic correction03

The final compiler names A and the owning function for repeated-argument and
expected-result conflicts, includes both incompatible types and their origins,
names the unresolved empty-result slot with typed-bind guidance, and identifies
the mutually recursive group directly. Native retains relevant source locations.
Public retains argument/result origin descriptions. Exact raw messages are in
the final observation records. Earlier insufficient diagnostics remain archived.

Unsupported shapes remain honest fail-closed results. In particular the Public
path rejects multiple top-level body expressions at the bounded head shape,
and generic-body `try`/scoped `let` as unsupported operations. Those negative
controls do not claim admission of those shapes or completed higher-order C2.
The supported-admission controls show no remaining over-rejection.

## Source and paired teaching review

The reviewer inspected all changed files and the affected classifier, binding,
lexical owner, rigid-term, inference, stored-slot, mutation and erasure paths.
The implementation uses structural parameter identities, fresh call
substitutions and one monomorphic stored instance. No example-specific branch,
runtime type argument or specialization was found. In all five executable
routes, the identity witness emits one plain `function identity(value)` and
uses it at both types.

The Book now presents a truthful identity, a definition rejected without calls,
its repair, a stored concrete instance, and empty Option context. Its old
`(double n)` definition is checked under the explicitly recorded unused-binder
rule. Source guide 06 distinguishes concrete runtime checks from erased A.
Both added chapter links resolve in the generated HTML and EPUB. The two EPUB
chapters, navigation and manifest passed targeted `unzip -t` inspection.

HTML/EPUB review was direct artifact inspection, not a screenshot claim. The
in-app browser was unavailable; native viewer selection was rejected by
automatic approval review, and the coordinator confirmed direct artifact
review as the permitted method. No external browser was used.

## Wider gates inspected

The coordinator's `target/c1-lead/gate4/make-check.log` ends with the canonical
all-checks-passed result. It records 1,431 native language unit tests, the other
Rust targets, 1,897 JS/Lykn tests with 121 steps, and 498 documentation blocks
passed with 17 contextual skips. These full-gate executions were inspected,
not rerun by the independent context.

The official fixed-baseline size log records **107,105 gzip bytes**, within the
unchanged 108 KiB budget. Existing astring export-condition warnings are
retained in that log. Component pins are green. Book tooling's 15 tests and
render/integrity records were inspected alongside the independently checked
lesson/output artifacts.

## Commands and durable archive

All helpers and evidence processing were authored in surface Lykn and compiled
with the clean base CLI at
`lang/.worktrees/p11-a04-unused/target/release/lykn`. Executable helper sources,
fixture manifests, raw checkpoint/final observations and mechanical stage
summaries are preserved in [cdc-evidence.json](cdc-evidence.json). The archive's
SHA256 is `4f1547932698b2b2d64e8c4d05a56f257611d50792a29755b76810735fe0fcd8`.
Its 18 stage records retain the baseline, both previews, extra counterexamples,
gate1 and final gate4 observations. The [checkpoint record](cdc-checkpoints.md)
preserves every finding and fixture-correction rationale.

The working source root for the following exact commands was
`/Users/oubiwann/lab/lykn/lang/.worktrees/p03-a16-c1`:

```text
deno run --cached-only --no-config --no-lock --allow-read --allow-write=target/c1-cdc --allow-run target/c1-cdc/replay.mjs /Users/oubiwann/lab/lykn/lang/.worktrees/p03-a16-c1 /Users/oubiwann/lab/lykn/lang/.worktrees/p03-a16-c1/target/c1-cdc/lykn-gate4 gate4 /Users/oubiwann/lab/lykn/lang/.worktrees/p03-a16-c1/project.json
```

The same invocation used label `gate4-extra` with explicit
`target/c1-cdc/extra-manifest.json`, and label `gate4-lessons` with
`target/c1-cdc/lesson-manifest.json`. The dist runs used labels `gate4-dist` and
`gate4-dist-extra` and config
`/Users/oubiwann/lab/lykn/lang/.worktrees/p03-a16-c1/target/lykn/dist/project.json`.
Those stage labels and raw records identify the exact consumers and outputs.

The classic bundle was copied before consumption and concatenated with the
independently compiled `classic-driver.lykn`, then run with:

```text
deno run --cached-only --no-config --no-lock --allow-read=target/c1-cdc --allow-write=target/c1-cdc --allow-run target/c1-cdc/gate4-classic.mjs /Users/oubiwann/lab/lykn/lang/.worktrees/p03-a16-c1/target/c1-cdc gate4 target/c1-cdc/manifest.json
deno run --cached-only --no-config --no-lock --allow-read=target/c1-cdc --allow-write=target/c1-cdc --allow-run target/c1-cdc/gate4-classic.mjs /Users/oubiwann/lab/lykn/lang/.worktrees/p03-a16-c1/target/c1-cdc gate4-extra target/c1-cdc/extra-manifest.json
```

Helper authoring failures and fixture mistakes were corrected before their
results were counted as meaningful evidence. Warnings from the existing base
CLI's unused-binding analysis were retained; they did not suppress checks.
Independent acceptance applies to this exact source/Book pair and bounded C1.
