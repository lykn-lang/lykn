---
project: project03-language-evolution
arc: arc04-qualified-adts
slice: slice08-native-resolved-owner-case-unit
status: closed
version: "0.14"
---

# Native resolved owner and case unit

2026-12-14. [Final independent verification](cdc-verification.md#final-s08-native-consumer-and-slice-verification)
closes NO-01–05 at published task source `1435a806`, based on local
and GitHub release `fc7b5277`. [Closing report](closing-report.md) and
[retrospective](cdc-retrospective.md) carry the native semantic preparation
to its existing Arc04 and Arc06 consumers. S09–S13 remain roadmap work.

2026-12-13. The operator resumes the next roadmap slice in the established
Autonomous Mode with Luna 6 High CC and separate Sol 6.1 High CDC. The
binding prerequisite is [accepted and integrated](../../arc05-binding-semantics-and-hygienic-emission/closing-report.md).
Author in `.worktrees/contract-predicate-lowering` on
`codex/adt-native-owner-unit` from pushed `8a9a4e74db06e3e1ae5e2ceea7a469e53fa0f43a`,
tree `372ee31e3e8406759a8af6159ffd63968a791a5b`. The previously accepted task
branch remains available as `codex/qualified-adt-core` at `1081f5a7`.

## Outcome

Native source prepares one owned semantic unit for check, emission and DTS.
Within that unit, lexical queries must eventually distinguish owner and
case identities across equal short names, immutable aliases, shadowing, and
forward declarations. The [accepted contract](../slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md)
and [retired S03 owner design](../slice03-local-qualified-nominal-core/artifacts/b2b-owner-unit-preparation.md)
provide the authority. Reconcile historical source references against current
code. Qualified construction, patterns and nominal runtime activation are
Arc04 S11. Public analysis and later module/ABI work keep their assignments.

## First increment

The first increment is [independently accepted](cdc-verification.md) at
`d8e75d817d9e66eba6839c8ff6c5d12f23914140`. NO-01/02 are done. Native
`check`, compile and compile-with-DTS now share pre-emission semantic
preparation. Inline exported type declarations participate in top-level
constructor analysis. The actual dist runtime passed. Current flat DTS
declarations were verified at file compile and workspace build. The
existing dist declaration entry is a re-export stub.

The operator requires linear Git history for release integration. Rebase
task commits on the verified release tip when needed, verify the rebased
candidate and integrate with a fast-forward only.

### Opening evidence

The original B2-UNIT work already couples compile, dist and DTS with an
opaque `AnalyzedUnit`. In the current CLI, `check_strict` exits after
classification, and `cmd_check` reads the file twice. In native collection,
`Analyze::collect` registers a bare `SurfaceForm::Type`. The equivalent
inline `SurfaceForm::Export(Type)` reaches JS and DTS while its constructors
remain invisible to static matching.

On the released binary, bare incomplete matching gives `check` exit 0 and
`compile` exit 1 with a non-exhaustive diagnostic. Inline export changes
the compile diagnostic to unknown constructor. A mismatched typed literal
also passes `check` and fails `compile`. The frozen observations are in
[the baseline packet](artifacts/baseline.md). The first usable increment
joins the current pre-emission semantic path and corrects top-level
registration before typed occurrence work. The initial assignment is
[cc-prompt.md](cc-prompt.md).

## Subsequent S08 proof

The first native preparation increment now lives in local
`release/0.6.x` at `ead939c3` after
[independently verified linear integration](artifacts/release-linear-integration.md).
The operator's subsequent fast-forward push put the same commit on GitHub.
The [first typed delivery](cc-prompt-iteration01.md) starts there with
[typed local declaration and case identities](artifacts/native-owner-case-design.md).
Separate read-only Sol readiness found the tranche feasible and
confirmed foreign-unit isolation, collision and DTS visibility oracles.
Sol independently [accepted the declaration and case checkpoint](artifacts/typed-native-cdc-verification.md)
on the exact tree `f01fa452`, final source pin `345cdfcd`. The native
table supplies the existing analyzer and DTS emitter. The
[bounded proof correction](cc-prompt-iteration02.md) established actual cloned
lookup after a unit move, payload retrieval in both units, and a successful
fresh analysis after an error. NO-03 remains open for actual lexical
owner queries.

[Published release integration](artifacts/release-typed-owner-checkpoint.md)
fast-forwarded GitHub `release/0.6.x` to `345cdfcd`. The operator opened
[native lexical field capture](cc-prompt-iteration03.md) from that fetched
release tip. This bounded delivery captures aliases and forward owners at
the annotation's top-level declaration frontier and gives those facts a
real consumer in native tagged-union and constructor declarations. Sol
reviewed the exact source boundaries and shadowing/fallback proofs.

The [independently accepted lexical field checkpoint](artifacts/native-lexical-field-cdc-verification.md)
is `792bd5c597c7be3984b67cc8beaf201f3e1bc08f`, tree `43a7653e`.
Native declaration fields and constructor parameters use the captured
owner's name for direct, grouped, forward and macro-produced aliases.
Independent CLI replay passed in checked and stripped mode. The tested
JavaScript and kernel JSON artifacts matched the baseline byte for byte.
The [independent replay](artifacts/native-lexical-field-cdc-replay.tar.gz)
has SHA-256 `c107f013e1c2c13dd11b22caf75752216ed3eab134bcc95c1e7fee8a92837a50`.
The [CC return](artifacts/native-lexical-field-cc-return.md)
and [CC replay](artifacts/native-lexical-field-cc-replay.tar.gz) preserve
the implementation evidence and the cold JSR retry.
The [TypeScript consumer replay](artifacts/native-lexical-field-dts-consumer-replay.tar.gz)
records three previously unresolved aliases that pass after capture.
NO-03 has field evidence. Headers, nested scopes and the remaining
owner/case occurrences retain their proof obligations under NO-03/04.

[Release composition](artifacts/release-lexical-field-checkpoint.md)
rebased the accepted patch onto the two newer release maintenance
commits. The independently checked and published release advance runs
from `9e67f980` to `72c7e3e5`. The operator opened
[native function header and nested scope lookup](cc-prompt-iteration04.md)
at the latter pin with Luna 6 High CC and Sol 6.1 High CDC.
The [design](artifacts/native-header-and-nested-owner-design.md) sets
the header frontier before parameter introduction and preserves
original nested syntax occurrence paths.

[Independent review](artifacts/native-header-owner-cdc-verification.md)
accepts the bounded header and nested-scope checkpoint at
`63c98b462d20266650eed01e73549b2fb5e2f167`, tree `4ded26c0`, on
`codex/adt-native-header-scopes`. Actual native TypeScript declarations
consume parameter and return owner captures. Nested proofs exercise
ordered body and bind scopes, the supported `do` and match paths, and
reclassification of original occurrences. The raw declaration correction
preserves the owner barrier and keeps a value-bound head a call. The
[CC return](artifacts/native-header-owner-cc-return.md) and
[CC packet](artifacts/native-header-owner-cc-replay.tar.gz) retain both
deliveries and failed attempts. The
[independent replay](artifacts/native-header-owner-cdc-replay.tar.gz)
has SHA-256 `88707b2440bf5bf15aac041ad5aa970542ee7fe9c67bdebc91771c4c3206916f`.

The [release composition](artifacts/release-header-owner-checkpoint.md)
published the verified rebase of the header checkpoint as `ba2c6d8d`.
The operator opened [remaining nested regions](cc-prompt-iteration06.md)
at that pin in Autonomous Mode with Luna 6 High CC and separate
Sol 6.1 High CDC. The [executable-region design](artifacts/native-nested-region-design.md)
extends the same private scope facts to the remaining callable,
expression, control-flow and class entry points under NO-03/04.
Sol held the first candidate `54de31b4` after reproducing a scope-map
copy regression, identifying an executable fact on an ignored class
member, and finding mismatched scope projection for explicit kernel loops.
[Delivery 07](cc-prompt-iteration07.md) covers the bounded corrections.
Sol 6.1 High [accepted the corrected nested checkpoint](artifacts/native-nested-region-cdc-verification.md)
at `cc4adeee`. The independent replay covers actual native routing, output
parity and ordinary execution. Its three-way timing recovered the published
baseline on the retained scaling fixture. The checkpoint is published on
`codex/adt-native-nested-forms`. NO-03/04 retain their remaining consumer
proofs and NO-05 retains the full slice closure.

[Delivery 08](cc-prompt-iteration08.md) opens the remaining native
consumer work in the same slice. The [re-entry evidence](artifacts/native-consumer-reentry.md)
records the fresh GitHub release pin and a failing TypeScript consumer
of native scalar and grouped binding declarations. The assignment pairs
that declaration consumer with private typed lookup of admitted native
case patterns.

- Collect typed local declaration and case identities with unit ownership,
  explicit normalized-key and collision facts, actual source occurrence
  binding, forward queries, alias capture and ordinary shadowing. Explain
  how legacy registry admission and new private facts coexist until
  activation, including macro-produced and export-wrapped declarations.
  Independent replay reproduced a pre-existing keyword transport boundary:
  a macro-produced fielded `Export(Type)` reaches the native classifier
  with `expected type keyword` on the baseline and accepted first pin.
  The separate zero-field macro expands, registers, checks and executes.
  Carry the fielded witness into the macro case/field-role assessment.
  [Independent receipts](cdc-verification.md)
- Thread captured contexts through headers, grouped binding pairs and match
  clauses. Prove nested reconstruction sees the original scope. Preserve
  frozen source frontiers through analysis errors and subsequent units.
- Exercise check, JS, stripped kernel JSON and actual declarations with the
  same owner facts when those facts have real consumers. Preserve ordinary
  object-call and context-free raw kernel behavior. Do not infer completion
  of original LC-02/05 from the first increment.

## Assignment history

| Date | Assignment | Predecessor | Purpose | Disposition |
| --- | --- | --- | --- | --- |
| 2026-12-13 | [Initial prompt](cc-prompt.md) | — | Shared native preparation | Accepted |
| 2026-12-13 | [Delivery 01](cc-prompt-iteration01.md) | Initial prompt | Unit-owned declarations and cases | Accepted with delivery 02 |
| 2026-12-13 | [Delivery 02](cc-prompt-iteration02.md) | Delivery 01 | Handle move and recovery proofs | Accepted |
| 2026-12-13 | [Delivery 03](cc-prompt-iteration03.md) | Delivery 02 | Declared-field owner capture | Accepted |
| 2026-12-13 | [Delivery 04](cc-prompt-iteration04.md) | Delivery 03 | Header annotations and nested lexical frontiers | Held at `519b626b`, accepted with delivery 05 |
| 2026-12-13 | [Delivery 05](cc-prompt-iteration05.md) | Delivery 04 | Genuine raw declarations as owner shadow barriers | Accepted at `63c98b46` |
| 2026-12-14 | [Delivery 06](cc-prompt-iteration06.md) | Delivery 05 | Remaining native nested executable regions | Held at `54de31b4` |
| 2026-12-14 | [Delivery 07](cc-prompt-iteration07.md) | Delivery 06 | Scope borrowing, raw class member admission and explicit kernel loop frontiers | Accepted at `cc4adeee` |
| 2026-12-14 | [Delivery 08](cc-prompt-iteration08.md) | Delivery 07 | Binding declaration consumer and typed flat case lookup | Accepted at `1435a806` |

## Version history

- 2026-12-14 v0.14. Close the five native preparation criteria after
  exact independent verification. Preserve the broader public, nominal,
  module, and API/documentation owners.

- 2026-12-14 v0.13. Continue native declaration and case consumers from
  a fresh GitHub release base, preserving the concurrent plugin release.

- 2026-12-14 v0.12. Accept and publish the bounded native nested-region
  checkpoint. Record its exact source range for the API and documentation
  audit and preserve the remaining consumer and closure proofs.

- 2026-12-14 v0.11. Retain the held nested-region candidate and assign
  scope borrowing, raw class member admission and explicit kernel loop
  corrections.

- 2026-12-14 v0.10. Publish the rebased header checkpoint and open the
  remaining native nested-region work.

- 2026-12-13 v0.9. Accept the bounded header and nested-scope checkpoint
  with the raw-declaration barrier correction. Retain the remaining
  native occurrence and slice closure gates.

- 2026-12-13 v0.8. Preserve the header candidate hold and issue a bounded
  raw-declaration barrier correction.

- 2026-12-13 v0.7. Publish the rebased lexical field checkpoint and
  open native header and nested scope preparation.

- 2026-12-13 v0.6. Accept native lexical field capture and route its
  declaration output changes to the API and documentation audit.

- 2026-12-13 v0.5. Publish the independently verified declaration and case
  checkpoint and open native lexical lookup for declared fields at the
  confirmed release pin.

- 2026-12-13 v0.4. Accept the typed declaration and case checkpoint and
  preserve the lifetime proof correction. Carry the diagnostics to LI-04.
  Lexical owner queries and nested reconstruction retain their proof gates.

- 2026-12-13 v0.3. Record the linear history rewrite and independently
  validated fast-forward of native preparation. Issue the first typed
  local declaration and case delivery without closing later NO-03 proofs.

- 2026-12-13 v0.2. Accept NO-01/02, record actual flat declaration/dist
  boundaries and retain the fielded macro witness for NO-03. S08 stays active.

- 2026-12-13 v0.1. Open S08 from released BS-09 and stage the first
  pre-emission analysis increment. Retain typed resolution and nested
  reconstruction as open S08 obligations.
