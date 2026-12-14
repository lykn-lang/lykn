# Arc03 Slice02 close: DOM queries and inheritance

**Accepted.** The distinct reviewer accepted all six bounded ledger criteria
(DQ-01–DQ-06) at exact source commit
`388ce36794c6cf5127f8db61d6faa3ad1a717d96`, branch
`codex/project09-arc03-core-parity-verified`. CDC independently read the report
and concurred. This closes S02's assigned query/inheritance slice only; it does
not accept full Arc03 or the 862-declaration core denominator.

The primary independent disposition is
[`artifacts/reviewer-report.md`](artifacts/reviewer-report.md); the root-owned
native/gate record is [`artifacts/root-ui-receipts.md`](artifacts/root-ui-receipts.md).
This close preserves rather than replaces CC's earlier proposed report at
[`artifacts/closing-report.md`](artifacts/closing-report.md), and the full
iteration/reproduction trail at [`artifacts/reproduction.md`](artifacts/reproduction.md).

## Accepted criteria

| ID | Disposition | Evidence basis |
| --- | --- | --- |
| DQ-01 | Pass | Reviewer reconciled all17 `hx-target.js` declarations individually. S01 retained witnesses apply to adjacent, `this`, invalid-target, and `data-*` alias cases; S02 covers exact parent, closest/find/inner, next/previous (including wrappers/no-selector), ordering, and untouched competitors. |
| DQ-02 | Pass | Source-shaped baseline/single/multiple/all/same-element first-five disinherit cases, local override and two-level precedence, live ancestor mutation, and discriminating higher-ancestor unset-stop pair. Corrected own fixture result is at ed5888b9; corrected unset proof is at388ce367. |
| DQ-03 | Pass | All five `hx-inherit` declarations were exercised at the live request boundary, including disabled, wildcard, named, wrong-name negative, and multiple-name behavior with actual target/select/swap consequences. |
| DQ-04 | Pass within the bounded query boundary | Native open ShadowRoot local/global/host target behavior and host-attribute noninheritance; static generic root/document/window contract and a real non-Element targetError guard. No full shadow-event parity claim. |
| DQ-05 | Pass | Independent fresh generated-manifest consumer, compiled Lykn consumer, no-import graph, actual Deno IIFE and build/dist were reproduced at1c3aaea6; product/runtime/package sources were unchanged through388ce367. Root's exact no-dist `make test-suite` and canonical `make check` passed on388ce367. |
| DQ-06 | Pass | The27 assigned declaration map preserves individual dispositions, shared witnesses, failures/corrections, source identities, and future owners. Native-action totals are not treated as declaration counts. |

The immutable upstream source is htmx 2.0.11 commit
`fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`, with browser asset SHA-256
`d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`.
The assigned CLI is `/private/tmp/lykn-p09-a03-tools.eZbgXx/lykn` SHA
`419ea3e2801ba68da853f63bc0b4b2095250d4a44be999afa6e6c30b4d656034`; Deno
2.9.6 is `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno` SHA
`b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.

## Exact final gates and native denominator

Root ran both gates in a clean detached checkout at exact388ce367. Standalone
`make test-suite` began with `target/lykn/dist` absent and exited0: 1,662 tests,
76 steps, zero failures. Canonical `make check` exited0 with the same suite plus
482 documentation tests and the repository's real build/lint checks. Logs:
`/private/tmp/lykn-p09-a03-gate.ssmkTR/s02-388ce367-no-dist-test-suite.log` and
`/private/tmp/lykn-p09-a03-gate.ssmkTR/s02-388ce367-make-check.log`.

The root receipt records 101 native clicks and 101 independent actual HTTP
receiver reads across frozen attempts, including preserved failed attempts and
corrective reruns. Those totals are deliberately separate from the27 assigned
declarations. All native requests were against the real loopback Lykn fixture
and paired with the pinned upstream page where recorded; product asset hashes
were fetched over HTTP. The final representative classic proof used the actual
bundled IIFE. No generated JavaScript was edited.

## Preserved failure history and remaining owners

- The first `query-find` fixture had no matching descendant and yielded only a
  negative targetError. The corrected positive and negative source-shaped cases
  are preserved at2ebc3d21.
- The first parent fixture at1a64a514 selected a sibling despite its label; it
  is withheld. The actual button-parent topology and untouched competitor pass
  at0b02925c.
- The first same-element disinherit fixture at268508ba selected a stale generic
  response due to a duplicate Lykn match arm. It is retained as a failure;
  corrected upstream/ESM proof is ated5888b9.
- The first unset route lacked a farther configured target and could not
  distinguish stop from skip. Only the two-mode higher-ancestor discriminator
  at388ce367 is accepted.
- A bounded compiler-output candidate from the first build/bundle attempt was
  independently reproduced from a clearly labeled reconstructed Lykn form.
  It is preserved in the reproduction record as a compiler follow-up, not a
  final product defect or authorization to edit the compiler.
- The reviewer retracted an unproven ShadowRoot `parentElement` crash theory;
  no native crash was established.

`hx-disinherit.js:84` remains with S04 trigger composition. Boosted disinherit
cases at lines100,117,131 remain with S08. Generic root/document/window
query results remain for actual trigger/from or extension consumers. Complete
configuration/meta/styles/wildcard startup and full shadow-event behavior are
owned by the next Arc03 slice and later owners; SSE remains Arc04. Literal
`hx-target="unset"` markup was not claimed: the accepted terminal-unset witness
uses `hx-disinherit="hx-target"` above an independently configured higher
ancestor. Full Arc03 and source-only product completion remain open.

## Artifact inventory and bubble-up to the arc

Durable artifacts are reproduction.md (intake/commands/source map and compiler
witness), reviewer-report.md (independent assessment), root-ui-receipts.md
(primary actual native/gate observations) and closing-report.md (preserved CC
proposal), all under artifacts/. Canonical close, CDC verification/retrospective
and issued prompts stay at slice root, separate from supporting artifacts.

S02 delivers the assigned local query/inheritance capability at388. Full Arc03
composition remains open; no release integration is claimed. Source-shaped
placement and stop controls corrected fixture weaknesses without changing the
six-row contract. Narrow compiler discovery D-2612-RSIF stays open/unrouted in
backlog with a working port-local source spelling. The silent-drop walk retains
trigger/boost/public consumer and full-core owners above. The arc requires only
status/evidence updates, not a structural scope change, before S03 continuation.
CDC reconciliation and retrospective are in cdc-verification.md and
cdc-retrospective.md.
