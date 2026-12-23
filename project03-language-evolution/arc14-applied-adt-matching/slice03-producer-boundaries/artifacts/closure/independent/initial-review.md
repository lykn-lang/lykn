# Independent CDC close review in progress

Sol 6.1 High independent reviewer context `/root/close_cdc`, assignment
`cc-prompt-iteration11.md`. No product edits, commits, push, GUI or delegation.
Compiler source is clean integrated `5b895dcd23c02cd6c585ded44525483c4b51ed63`;
Book source is clean paired `9c769baf9405f0ae01360d013f4afa51acae874e`.
This records the first independent findings, not slice acceptance.

## Fresh reproduced controls

The exact surviving S02 files `opaque-failed-guard.lykn`,
`pure-formal-typed.lykn`, `pure-formal-bad-sink.lykn` and
`direct-throw-guard.lykn` were copied unchanged and executed independently:
four files × two profiles × native check/checked/stripped and strict
Public/browser = 40 observations per baseline/candidate. All forty retained
compile statuses, run statuses and stdout values agree between stages.
The two stages share each native executable; Public/browser use real staged
dist import maps. This does not recover the historical 31-source packet.

Outcomes remain precise:

- Opaque failed guard: ordinary rejects statically; selected frozen Option
  accepts and prints `7` on every executable route.
- Typed guarded formal: native ordinary rejects its checked return proof;
  frozen native and both Public/browser profiles accept and print `7`.
- Bad guarded-formal sink: native ordinary check accepts, checked throws
  TypeError and stripped prints `7`; native frozen rejects statically.
  Both Public/browser profiles admit checked code then throw TypeError.
  Runtime assertions do not establish static rejection.
- Direct throw in guard: check accepts; every executable route/profile
  retains the inherited SyntaxError. It remains a separate defect.

The unchanged S02 generator freshly generated depth-32 complete/gap inputs.
Native checks at both revisions and both profiles yield 8/8 expected outcomes:
complete accepts, gap reports missing List:Cons. No timing claim is made.

Baseline source inputs `crates/`, `packages/`, `project.json` and `deno.lock`
compare byte-identical against independently extracted `git archive 36da0b14`.
The baseline CLI is coordinator-built and used read-only, not independently
built by this reviewer. Its SHA256 is
`1fd2cf5de76a4bd44d00d2eeae5a44acd534fae666dba376eec289006e781aa1`.
Integrated CLI SHA256 is
`9d53769778359a035f2554e0e8c9899ed32a06430e4ef86fd5e3b523a22af1e4`.

## Paired Book delta

Reviewed the full two-file `c4db3d1..9c769baf` diff, surrounding §10.7,
§10.8 and Chapter 14, and Guides 00/05's matching, proof, frozen producer and
numeric boundary sections. The added expected-result lesson teaches normal
arms and a conflict at its constructor without broadening the local boundary.
The revised reconstruction retains one captured value and shows that changing
the host afterward leaves the new case intact.

Independent extraction reads the actual runnable and compile-fail fences.
Eight sources (Good, Bad, conflict, zero, string, NaN and both infinities),
two profiles and five routes pass 80/80 expected observations for each real
build/dist stage. Each stage includes 56 successful runtime executions;
native check rows and ten static conflict rejections are counted separately.
Native runs exercise checked and stripped assertions. Public/browser are strict.
The conflicting payload diagnostics identify number versus string at Result:Err.
Manual stripped-output inspection confirms the explicit type/equality checks
remain and use the captured candidate. Book source remains clean after review.

An extra exploratory unary `(- Infinity)` control revealed an inherited
Public/browser lowering discrepancy (prints positive Infinity). The minimal
baseline Public control confirms it predates S03. Final guard validation uses
`Number("-Infinity")` through surface Lykn. Earlier failures remain in the
archive, and the coordinator was asked to route the separate discovery.

## Outstanding review

The 28 replacements alone cannot establish complete historical parity. The
retention close must map the S02 promises, retain exact surviving files and
inherited failures, distinguish reconstruction from recovery, and explicitly
disposition any unsupported or unrecovered behavior. Coverage cannot be
inferred from aggregate totals. The completed replacement, closing report,
ten-row ledger and arc roll-up remain under review.
