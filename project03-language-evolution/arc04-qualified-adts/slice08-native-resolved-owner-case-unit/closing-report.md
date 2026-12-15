# Native resolved owner and case unit closing report

The operator subsequently authorized the [S08 release promotion](artifacts/release-native-owner-case-promotion.md).
GitHub `release/0.6.x` now contains the three reviewed S08 commits
through `1435a806`. The original task-branch closure below retains its
source and evidence context.

## Final disposition

Sol independently accepted the source at
`1435a8065dedfec3105a372af7f638969e54e775`, tree
`39d01e681f55a92e5d1c1355cf5634c83b42f79d`, on the published
`codex/adt-native-owner-consumers` branch. The task is based on the
synchronized release `fc7b5277`. [Final source verification](artifacts/native-consumer-cdc-review.md)

| Criterion | Closing evidence | Disposition |
| --- | --- | --- |
| NO-01 | One native preparation route supports check, compile, and DTS. The original parity proof remains accepted; the final replay confirms diagnostic and artifact parity across the native modes. | done |
| NO-02 | Bare and inline-exported native type registration uses the same registry. Original declaration and dist evidence carries forward with fresh flat-match, prelude, and duplicate controls. | done |
| NO-03 | Source-derived alias capture and the admitted local case point to the same owner. The exact declaration payload resolves in its own unit, and another owner and same-shaped foreign unit are distinguished. Earlier forward, shadow, normalized-key, and failure-recovery evidence remains accepted. | done |
| NO-04 | Native field, function header, grouped binding, match clause, and nested expression evidence supplies the applicable check, compilation, and declaration consumers. The final sidecar read of `Packet.size` passes and the missing field fails; the scoped JS, kernel JSON, warnings, and ordinary runtime controls pass. | done |
| NO-05 | Exact independent gates, replay, this closing record, the [retrospective](cdc-retrospective.md), and the parent and Arc06 handoffs reconcile the slice. The [five-row verification](cdc-verification.md#final-s08-native-consumer-and-slice-verification) records the close. | done |

### Bubble-up to the arc

The [Arc04 ledger](../ledger.md) and [roadmap](../arc-plan.md) receive
the native typed preparation prerequisite for public S09 and later
activation S11. S09 remains queued. The existing S10 typed-boundary,
S11 qualified runtime, S12 declaration and local consumer, and S13 trusted
initialization assignments still cover the remaining feature. Original
LC-02/05 and QA-03 remain open at their recorded wider scopes. The fielded
macro transport and qualified-pattern controls retain their observed
limits for those downstream scopes. No arc resequencing follows.

The [Arc06 ledger](../../arc06-adt-modules-and-library-integration/ledger.md)
receives the exact `4c3d5e44..1435a806` consumer changes and the
`fc7b5277..1435a806` task composition for LI-04. LI-05 continues to own
finding-driven docs, book, and human code-shape work. The prior source
and release receipts remain valid at their original pins.

### Durable evidence inventory

The [ledger](ledger.md) and [assignment history](slice-plan.md#assignment-history)
retain the baseline, original shared native preparation, typed identity
and recovery, declared fields, headers and raw barriers, remaining nested
regions, both held candidates, and the corresponding release receipts.
Delivery 08 adds its [re-entry and before replay](artifacts/native-consumer-reentry.md),
[CC replay](artifacts/native-consumer-cc-replay.tar.gz),
[independent review](artifacts/native-consumer-cdc-review.md) and
[independent replay archive](artifacts/native-consumer-cdc-replay.tar.gz).
Their test-source and command receipts preserve the checked, stripped,
consumer, and expected-rejection evidence. The compiled tool products are
reproducible from the source pins.

## Original CC proposal before independent review

Status: CC proposes this bounded delivery complete for Sol review. No CDC acceptance or release integration is claimed. The exact source commit is `1435a8065dedfec3105a372af7f638969e54e775`, parent `4c3d5e448be2dcf31fe42b47da0c2d0bb6ab913b`; it changes only the six authorized analysis/DTS source files. Sol's exact post-commit canonical run remains pending.

## NO-01 through NO-05

| Row | Current disposition | Evidence and remaining scope |
| --- | --- | --- |
| NO-01 | Done by earlier accepted increment. | `cdc-verification.md` records shared native semantic preparation and check/compile parity. Delivery 08 adds no separate preparation path. |
| NO-02 | Done by earlier accepted increment. | `cdc-verification.md` records bare and inline-exported type registration. The accepted type registry and flat runtime behavior remain the baseline for this delivery. |
| NO-03 | Open; additional partial native consumer evidence. | Prior accepted declaration/case identity and lexical field/header/nested-region receipts remain inputs. Delivery 08 captures only admissible scalar module-bind annotations at source-form/pair locators, and associates a unit-owned `CaseRef` with the existing admitted flat constructor entry. The final focused test joins the captured alias owner to the admitted `Packed` case, validates the case against its own unit forms, reads its `size` payload, distinguishes `OtherCase`, and rejects same-shaped foreign handles. Actual Deno sidecar, native match, and check/compile consumers pass. The complete NO-03 occurrence/query matrix and broader same-unit feature closure remain open. |
| NO-04 | Open; additional source-frontier evidence. | Grouped bindings advance pair by pair; direct and inline-exported scalar annotations use the owner visible before that pair introduces its binding. Existing accepted nested reconstruction evidence remains partial. This delivery does not make nested bind annotation guards into DTS consumers and does not close all applicable reconstructed-scope routes. |
| NO-05 | Open. | Full S08 disposition, independent review, final closure report/retrospective, and all downstream owner handoffs remain required. Sol's current exact-tree review is pending. |

## Delivery 08 evidence

- Focused current-source runs: lexical owners 23/23 with the existing Deno-permission macro test excluded; local types 4/4; DTS 33/33; native match checking 16/16; CLI native semantic preparation 5/5; CLI semantic roles 62/62; compile-with-DTS route 1/1. After the final test-only owner/case strengthening, local types passed 4/4 and `cargo fmt --all -- --check` passed.
- A local `make check` passed on the rebased `d6984c1a` composition before the final test-only strengthening and before the unrelated upstream plugin test fixture repair. It passed build, citation, Clippy, formatting, Lykn syntax (21 files), Lykn lint (226 files), Rust/CLI and JS/Lykn suites, and documentation tests (482 passed, 0 failed). The first restricted attempt stopped at macro expansion with `Operation not permitted`; the same command passed under approved Deno subprocess execution. Sol is rerunning the canonical gate on the exact committed composition.
- The composed pre-feature CLI (SHA-256 `5907a94c19dc8dbdfd9f6c66513c95ac26a4ff755862b4d8225c12ebc34dc4ce`) reproduces the explicit `// @deno-types` sidecar failure with two TS2304 missing-name errors. Candidate CLI (SHA-256 `0e13f506596f7ce13ee69b4560c023ec184a4bcca561ff3f5e60d96445eecee6`) emits `Packet` for both native direct and grouped binding annotations. Checked and stripped JS and kernel JSON compare byte-for-byte with the composed baseline; their warning-line multisets match. Checked and stripped DTS agree with each other. Deno checks the actual sidecar consumer reading `size` successfully and rejects `doesNotExist` with TS2339 on `Packet`.
- A supported flat nested-pattern runtime fixture checks and compiles successfully. Checked and stripped execution both print `42`. Native check and compile reject mixed-owner roots, incomplete matches, unknown constructors, and duplicate flat constructor names with matching diagnostic bodies and exit status 1.
- Review scratch package: `/private/tmp/lykn-s08-candidate-d6984c1`; its archive is `/private/tmp/lykn-s08-cc-replay.tar.gz`.

## Evidence inventory and handoffs

Reuse, without rewriting, the accepted source and review records:

- First native preparation: `cdc-verification.md`, `typed-native-cdc-verification.md`, and `artifacts/typed-native-cdc-replay.tar.gz`.
- Native field consumer: `artifacts/native-lexical-field-cdc-verification.md`, `artifacts/native-lexical-field-cdc-replay.tar.gz`, and `artifacts/native-lexical-field-dts-consumer-replay.tar.gz`.
- Native headers and nested scopes: `artifacts/native-header-owner-cdc-verification.md` and its replay; `artifacts/native-nested-region-cdc-verification.md`, `artifacts/native-nested-region-cdc-replay.tar.gz`, and `artifacts/native-nested-region-independent-consumer-replay.tar.gz`.
- Preserved hold and correction history: `artifacts/native-nested-region-hold-54de31b4.md`, `artifacts/native-nested-region-hold-54de31b4.tar.gz`, `artifacts/native-nested-region-cc-iteration07.md`, and its replay package. Do not replace or relabel the held attempt.
- Delivery 08 opening receipt: `artifacts/native-consumer-reentry.md`. Current candidate outputs and exact consumer fixtures are in the scratch package above.

Arc04 keeps S09–S13 on the roadmap and retains QA-03 and LC-02/05 at their full original criteria. Qualified syntax, nominal runtime/guard activation, public API expansion, and broader module/ABI support are not part of Delivery 08. Route the new actual native binding/DTS consumer and case-registry behavior to Arc06 LI-04's API/declaration/output audit; carry any guide, book, or human disposition to its existing owner. Arc06 LI-01–06 and Arc04 QA-04–06 remain open. No docs/book changes, release integration, push, or publication occurred in this task.
