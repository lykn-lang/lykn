# Proposed finite C1 disposition; full Slice05 remains open

**Status: proposed bounded hold, pending independent review and CDC
reconciliation.** Root's corrected C1 packet and exact stock gates have passed.
This is the author's finite-C1 report only; it is not Slice05 acceptance, a
ledger close, or evidence that A/B/full core parity has completed.

## C1 work and evidence boundary

The C1 candidate product is the actual Lykn runtime and README at source commit
`0d15c309a1c6a841217eadf50820cb053d563db9`. Its five Lykn validation fixture
modules were committed at `daff71b8ba2eacd4aa2db2f4ffbfb02b682448f9`; the
first exact upstream run exposed one real miss in the adapted formnovalidate
trigger. The source-shaped fixture correction is isolated in
`1429f94103d9eca22afb4cffcf1a0010694c53e4`, changing only that case's form
trigger and submit button. The earlier failure remains part of the record.

On corrected source, all nine actual served assets returned successfully;
full concrete-reload graphs linked five ESM and three global modules. Product
package hashes match the unchanged runtime/browser/mod and adapter-derived
IIFE. Root's corrected source-first native packet passed 25/25 in each of
upstream, ESM and classic, with all 57 keys initially zero and reconciled after
17 expected sends per mode. Root also reports exact-candidate absent-dist
`make test-suite` 1,662/76 and canonical `make check` (+482 documentation
checks), both exit 0 and clean. The root-owned receipt is sealed at SHA256
`657192f84ae1595bf8c99f58b1e32d9da27b3393632b8de819ff2976b67b7491`;
independent review and CDC reconciliation remain pending.

The finite page denominator is 25 named checks and 19 receiver keys per mode,
with 17 expected requests. A root-controlled native click runs each page once.
Per mode the runner performs 27 actual programmatic DOM clicks and two actual
focus calls; those are separately disclosed from the root action. Source-faithful
checks, native-API adaptations and the native GET-body boundary are detailed in
[reproduction.md](artifacts/reproduction.md).

## Proposed disposition

| Slice obligation | Proposed status | Evidence boundary |
| --- | --- | --- |
| Finite C1 validation, multipart and request-options packet | Proposed bounded pass; independent review and CDC reconciliation pending | Corrected root run passed 25/25 in all three modes; preserve prior 24/25 upstream run at `daff71b8` |
| Full RV-01 collection/includes/priority/order | Open | C1 is not A evidence; A's 68 declarations remain |
| Full RV-02 filtering/proxy/public values and multipart composition | Open | C1 covers only native File/multipart follow-through; broader A proxy/values assertions remain |
| Full RV-03 evaluated values/headers | Open | B's 49 declarations and shared mixed cases remain |
| RV-04 native validation/options/dialogs | Open | Finite C1 passed root's 25/25 packet; native confirm/prompt C2 candidate acceptance remains unavailable |
| RV-05 complete primary/mixed assertion disposition | Open | The 143-row map and mixed-file follow-through are not fully verified |
| RV-06 exact final package, affected regressions and canonical gates | Open | Current root reports exact-candidate absent-dist suite and canonical Make green; full package/regression census and independent acceptance remain pending |

This report proposes no `done` state for a Slice05 ledger row. The root and
reviewer/CDC records must be reconciled before the finite C1 packet is treated
as independently accepted. The C2 blocker is
an actual in-app native prompt limitation: pinned upstream reports
`prompt() is not supported.` The native confirm bridge worked in a distinct
upstream-only check, but no C2 candidate run occurred. Preserve the C2 dialog
assertions and all unexecuted A/B/mixed obligations. No alternate browser,
scripted dialog result, built-in override, or scope waiver is proposed.

## Provenance and owners

The root-owned receipt is `artifacts/root-ui-receipts.md`, SHA256
`657192f84ae1595bf8c99f58b1e32d9da27b3393632b8de819ff2976b67b7491`. The independent reviewer owns `artifacts/reviewer-report.md`;
CDC owns `artifacts/source-assertion-map.md`, `cdc-verification.md` and
`cdc-retrospective.md`. This author report remains proposed until those records
and the corrected root receipt are reconciled.

## Arc bubble-up

- **Assigned capability and delivered scope:** this Arc03 C1 tranche delivered
  native validation, multipart handling and request-option behavior in the
  source-first runtime, with a 25-check Lykn fixture run in upstream, ESM and
  classic modes. Product remains on the unintegrated branch
  `codex/project09-arc03-core-parity-values-verified` at `1429f941`; no merge,
  push or release occurred.
- **Discoveries:** the original formnovalidate case requires the native
  default form-submit trigger and a real submit button; the previous click
  trigger ran before submitter tracking. The in-app bridge can expose a native
  confirm in its documented pending-click flow, but pinned upstream reports
  `prompt() is not supported.` and no real prompt handle/value is available.
- **Remaining scope:** all 143 primary assertions and shared/mixed-file
  assertions still need their complete mapped dispositions. A's 68 declarations,
  B's 49 declarations, remaining C and mixed assertions, and C2's seven confirm
  plus two prompt cases stay assigned and open. This bounded C1 result does not
  close any of RV-01 through RV-06 or establish full Arc03 parity.

## Record inventory

Supporting artifact inventory (eight files):

1. `artifacts/reproduction.md` — CC intake, commands, results and remaining owners.
2. `artifacts/root-ui-receipts.md` — root's native UI, HTTP, asset and gate record.
3. `artifacts/reviewer-report.md` — independent review.
4. `artifacts/source-assertion-map.md` — CDC declaration and mixed-file mapping.
5. `artifacts/native-prompt-blocker.md` — actual in-app prompt limitation.
6. `artifacts/c2-native-dialog-bridge-protocol.md` — bounded bridge procedure.
7. `artifacts/remaining-batch-contract.md` — original remaining-batch contract.
8. `artifacts/primary-case-index.txt` — immutable 143-case index.

`closing-report.md`, `cdc-verification.md` and `cdc-retrospective.md` are
first-class slice-root records, not supporting artifacts in this inventory.
