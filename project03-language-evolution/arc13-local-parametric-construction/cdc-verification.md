# L2 independent CDC verification

2026-12-21. Author/context: `/root/l2_cdc`, independent of native/Public
implementation and product repairs. **PASS for the original 24 construction
cells and ten added reachability/ABI cases on the corrected final pair.**
No remaining blocker in this independently executed population. The parent's
full repository gate and rendered Book inspection remain separate acceptance
evidence; their completion is not inferred from this matrix pass.

## Exact candidate and independence

- Compiler source: `c11e41bf88dc3ad737304cb107819621aca9a437`.
- Actual native CLI SHA-256:
  `79adcd2b4a455025e7ecb527953f9f457b9d5aeb76dadb4fdb678ec332ebee83`.
- Public component: `98b868e28b4f369e7a6b18652b85f72eec837e09`;
  actual built expander SHA-256:
  `b9932859c4de1082bdf6222c92c0ecf1f3e2daaaf6b3cf4ef3ef12221b652246`.
- Paired Book: `60da4c0a275446f087259f9fd9a839067c890d35`.

The native executable, candidate config, all built Public modules and browser
modules were fingerprinted before and after the run. All **41 actual built
inputs** are byte-identical in `target/acceptance/c11-before.json` and
`c11-after.json`. There was no reviewer build, source mutation, shared-build
operation, commit, promotion or publication. Only CDC scratch was written.
All authored generators, command construction, JSON, orchestration and verdict
logic are Lykn. Child processes are the actual compiler/Deno APIs, never mocks
or second implementations of compiler behavior.

## Reproduced acceptance

`matrix.lykn` materializes the original four cases by six contexts, intact.
`acceptance-edges.lykn` adds the ten previously missing branch/ABI dimensions.
`verify-candidate.lykn` checks exact runtime outputs and primary semantic error
categories. Every successful emitted program runs in its own real Deno process.
No unused-binding warning, unsupported-stage rejection or runtime exception is
accepted as an incompatible-payload diagnostic.

Final result, from the actual driver:

```text
c11-final-pair C3 all {"sources":34,"observations":204,"executions":92,"failures":0}
```

This is 170 native-check/checked/stripped/strict-Public/browser outcomes plus
34 separately recorded non-strict-Public generic rejections. All 92 executed
programs succeed with exact expected stdout. There are 23 positive sources and
11 static negatives; the emitted-program count is 23 times four output modes.

| Original cell | Return context | Parameter context | Normal join | Full typed bind | No context | Conflicting context |
| --- | --- | --- | --- | --- | --- | --- |
| Some 42 | reproduced | reproduced | reproduced | reproduced | inferred number | incompatible payload |
| None | reproduced | reproduced | reproduced | reproduced | unresolved Option.T | incompatible Some branch |
| Ok 42 | reproduced | reproduced | reproduced | reproduced | unresolved Result.E | incompatible payload |
| Err missing | reproduced | reproduced | reproduced | reproduced | unresolved Result.T | incompatible payload |

Every cell has the expected status on all five supported semantic routes.
Unresolved diagnostics name the exact owner/parameter. The non-strict route
is deliberately not relabelled as strict generic support. Full cell sources,
commands, exits, streams, primary errors and runtimes are preserved in the raw
receipt below.

The additional cases reproduce literal-true and literal-false if reachability;
typed and nested expected context with dead incompatible alternatives; refusal
to use dead Some/Err branches to solve T/E; ordered cond reachability; a live
nested conflict; and actual runtime ABI. The ABI case verifies one empty
singleton shared at two static arguments, frozen empty value, writable payload,
protected tag, hidden protected Symbol brand, same owner token across Option
instances, distinct token for Other, ordinary prototype, erased own-key counts
and an actual subsequent payload write. This preserves the current writable
profile; it makes no F1 freezing claim.

## Findings and final dispositions

The preserved history is in `c2-checkpoint.md`; failed receipts were not replaced.
All of the following were reproduced before repair and pass in the final matrix:

- Public cond dead branches no longer supply missing arguments or introduce
  false conflicts. Native cond no longer misreports an absent else path here.
- Native compile/strip preserves the incompatible payload as the primary error
  in the original None conflicting-context cell.
- Native formal expected context reaches a direct local call nested inside an
  ordinary get/console expression, for Some, None, Ok and Err.
- Native checked formal guards no longer test lexical T/E as runtime type names.
  The Some/Ok/Err parameter programs now execute, rather than passing compile
  and failing with “expected T/E”. Their stripped and Public controls also pass.

The final native guard repair was inspected in `1692be52`: it retains nominal
owner/case and fixed field checks while omitting already-proved lexical
parameter-field predicates for an applied annotation. The final `c11e41bf`
classifier delta was inspected: only the named single-clause path admits
applied returns; legacy non-keyword classification is retained and malformed
lists/multi-clause applications keep deliberate rejection. The original matrix
then exercised the consumed output, not just those source shapes.

The parent's larger 70-source replay, declaration checks, macro provenance,
nested malformed annotation, inline-export regressions and full make-check
remain separate evidence. They are not silently counted among these 204
observations. Earlier `a981c90a` was rejected by this reviewer for three checked
runtime failures; its full gate also failed. Neither is treated as final proof.

## Book, cost and remaining gates

Read the paired source diff for §10.2 and §10.8. The explanation distinguishes
missing type evidence from empty payload, uses complete typed-bind repairs,
explains erased singleton sharing and nested expected context, and keeps the
shipping-desk generic-pattern discussion concrete. The C3 example teaches
return/formal context without claiming generic function polymorphism or
imported proof. The earlier heading typo and number-versus-Result wording
were corrected. No pedagogical proof mismatch remains in this reading.

The parent owns actual rendered Book verification after the reviewer's browser
surfaces were unavailable and a native-browser call expired. This record does
**not** claim reproduced visual HTML/EPUB review. Parent-reported Book render,
archive/example checks and 95,848-byte browser result are attested here, not
fresh reviewer runs. The unchanged Public component preserves the relevance
of that measured 96 KiB gate, subject to the parent's final artifact check.

At the final read, the parent's `target/check-c11e41bf.log` ends with
`495 passed | 0 failed` documentation tests and “All checks passed
(build + lint + test)”. This is inspected parent-run gate evidence, not a
second reviewer invocation. The parent must record its command exit and render
outcome before whole-scope close. This independent matrix pass does not
close PA-03/04/06/07, generic match substitution, imported/trusted signatures,
producer-profile migration, generic functions, package rollout or release.
No promotion authority is implied.

## Evidence and reproduction

- [Raw final evidence](artifacts/replay/independent/observations.json).
- [Driver stdout](artifacts/replay/independent/c11-final-pair.log).
  The failure stream was empty.
- Input fingerprints [before](artifacts/replay/independent/c11-before.json)
  and [after](artifacts/replay/independent/c11-after.json).
- [Oracles and scope](artifacts/preflight/verification-criteria.md).
- [Preserved baseline](artifacts/preflight/preflight.md) and
  [findings](artifacts/preflight/c2-checkpoint.md).

The following invocation retains the original CDC scratch paths and uses the
cache environment documented in the criteria.

```sh
deno run --cached-only --no-config --allow-read=target/matrix/cases.json,target/acceptance/edges.json --allow-write=target/acceptance --allow-run=/private/tmp/lykn-pt-l2.20yrFqgr/compiler/bin/lykn,/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/tools/deno target/verify-candidate.js /private/tmp/lykn-pt-l2.20yrFqgr/compiler/bin/lykn /private/tmp/lykn-pt-l2.20yrFqgr/compiler/project.json c11-final-pair C3 all
```
