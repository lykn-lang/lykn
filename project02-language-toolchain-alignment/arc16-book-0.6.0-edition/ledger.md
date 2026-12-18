# Arc ledger

Extracted from arc-plan.md on 2026-09-06 without changing the historical rows, dispositions, or explicit not-yet-opened status.

## 6. Arc Ledger

Capability: the 0.6.0 Lykn Book edition is release-ready, and the book pass has either fixed or routed every language/tooling defect it surfaced.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|----|-----------|--------|--------------|--------|--------|----------|-------|
| A-1 | slice01 pre-book decision gate closed | ptr: slice01 closing-report + cdc-verification | serious | arc-plan | **done** | [`slice01-pre-book-decision-gate/closing-report.md`](slice01-pre-book-decision-gate/closing-report.md) + [`slice01-pre-book-decision-gate/cdc-verification.md`](slice01-pre-book-decision-gate/cdc-verification.md); commit `00b3338` plus CDC follow-up | decisions before edits |
| A-2 | every pre-book decision gate has a final disposition | arc close: compare §5 gates with operator decisions and routed homes | serious | arc-plan | **done** | [`closing-report.md`](closing-report.md) defect-routing table; slice03/slice04/slice08/slice11 close reports | no design silent drops |
| A-3 | book/writers-guide instructions are reconciled with the confirmed layout and current toolchain | read sibling `AGENTS.md`, writer-guide diffs, and slice02 close | serious | arc-plan | **done** | [`slice05-book-instruction-bootstrap/closing-report.md`](slice05-book-instruction-bootstrap/closing-report.md) + [`slice05-book-instruction-bootstrap/cdc-verification.md`](slice05-book-instruction-bootstrap/cdc-verification.md); book commit `4a82c62d97c15f3201e66d642c7270545bb1f45f`; writers-guide commit `491df62edb763a29981092be082ff7a6fcaace09` | instruction layer reconciled and independently verified |
| A-4 | book code fences/examples are reachable by an automated gate | run the chosen book fence/test command and record extracted/passing/failing counts | serious | `D-2607-R4NW` + B0-G | **done** | [`slice06-book-fence-reachability/closing-report.md`](slice06-book-fence-reachability/closing-report.md) + [`slice06-book-fence-reachability/cdc-verification.md`](slice06-book-fence-reachability/cdc-verification.md); final close reran whole-book `--fence lisp` at 177 files / 428 blocks / 19 skipped / 428 passed / 0 failed; [`slice12-edition-close-and-release-gate/cdc-verification.md`](slice12-edition-close-and-release-gate/cdc-verification.md) reproduces the final gate | class-(b) composition row reproduced by final close and CDC |
| A-5 | stale 0.5.x/tooling/book drift inventory rows are either fixed, no-op, or deferred with re-entry | arc close: compare refreshed inventory against slice closures | serious | inventory | **done** | [`slice12-edition-close-and-release-gate/closing-report.md`](slice12-edition-close-and-release-gate/closing-report.md); stale-caveat/link/version sweep clean after book commit `de0342c` | anti-silent-drop row |
| A-6 | chapters touched for 0.6.0 language/tooling changes match shipped behavior | chapter-scope tests plus source sweeps against current lang guides/SKILL | serious | P-20 | **done** | slice09/slice10/slice11 close + CDC reports; final whole-book `--fence lisp` gate passed 428/0 and was CDC-reproduced in [`slice12-edition-close-and-release-gate/cdc-verification.md`](slice12-edition-close-and-release-gate/cdc-verification.md) | reproduced at arc scale by CC and CDC |
| A-7 | final book outputs build and render in supported formats | run mdBook HTML/EPUB build and any configured book checks | serious | P-20 | **done** | `mdbook build -d book` passed; HTML `/Users/oubiwann/lab/cnbb/lykn/book/html`; EPUB `/Users/oubiwann/lab/cnbb/lykn/book/epub/Lykn.epub`; EPUB contains 8 fonts, stylesheet, 52 chapter images, cover assets, and edition marker | known mdbook-mermaid 0.5.2 vs mdBook 0.5.3 warning remains non-blocking |
| A-8 | arc16 bubbles up honestly to arc09 | arc closing-report updates project-plan/status and names remaining blockers, if any | serious | project-management | **done** | [`closing-report.md`](closing-report.md); project/status surfaces updated; arc09 marked next/open for release planning | release gate handed off; P-12 remains arc09 |
| A-9 | implementation-first rule honored before book prose | arc close: show accepted 0.6.0 implementation findings from dogfood are closed or explicitly deferred before book/writers-guide/chapter slices depend on them | serious | operator clarification 2026-08-08 | **done** | slice03 closed/CDC-verified for `D-2608-BINW`, `D-2608-TDSL`, `D-2608-BREC`, `D-2608-RIMP`, and `D-2608-SOWN` floor; slice04 closed/CDC-verified for `D-2608-XPRT`, `D-2608-LBND`, and `D-2608-COND`; slice08 fixed `D-2609-FNRT`; slice11 fixed `D-2609-FOVL`; slice12 found no new implementation blocker | prevents prose from masking unsettled language |

## Closure

Closed by CC on 2026-09-12 and CDC-verified on 2026-09-12. Rows: 9. Done: 9. Deferred: 0. No-op: 0. Pending: 0.

Coordinated2026-12-13 checkpoint only: [Project08 Arc06 S04](../../project08-cli-plugins/arc06-uat/slice04-consumer-onboarding-book/ledger.md)
corrected bookc29c39c0 has affected-content and actual reader PASS; its current
bookcwd doctest gap `D-2612-BDOC` remains held for separate disposition. No S04
closure or recomputation/reopening of these historical nine rows/428 examples.

Final coordination2026-12-13: S04 closed9/9 at same bookc29c39c0 after corrected
checkout-resident validation, actual docs431/0/19skip, sole final PASS/root IAB.
BDOC setup resolved, DWRT open; these historical9/9/428 rows remain unchanged.

Coordination2026-12-17: [Project12 Arc04S01](../../project12-language-workflow-hardening/arc04-verified-adopter-recipes/slice01-provider-testing-contract/closing-report.md)
delivers source6564824f/Bookc34ff52 testing/CLI lessons. Current changed fences8/8,
real provider4/4/frozen4/4, tools15, normal HTML/EPUB446CRC/context/nav plus exact
public Pages/latest EPUB receipts are independently verified. This is a bounded
new result, not a recomputation of historical9/9/428 or human edition acceptance.

Coordination2026-12-17: [Project12 Arc04S02](../../project12-language-workflow-hardening/arc04-verified-adopter-recipes/slice02-literal-http-headers/closing-report.md)
delivers source22c/Booka1 literal protocol lessons. Exact helper15/keyword16,
changed fences6/2existing fragments, tools15/normal446CRC/context/navigation and
exact CI/public/integrated/planning58cb9450 receipts pass. Historical nine rows/
428 examples and separate human edition acceptance are not recomputed/reopened.

Coordination2026-12-17: [Project12 Arc04S03](../../project12-language-workflow-hardening/arc04-verified-adopter-recipes/slice03-supported-deployment-recipe/closing-report.md)
delivers sourcee407/Book16d complete FILE/static-layout lessons in chapters30/31/38.
Actual directory/debug negatives, stripped/native relocation/four HTTP resources,
23 current fences/tools15/normal formats/CRC/links/nav and exact CI/public/
integrated/planning0d0b8a64 pass. Historical9/9/428 and human edition acceptance
remain unchanged; small layout proof is not full earlier UI/DOM assembly.

Arc04 assembled follow-through2026-12-17: fresh DIFFERENT selected CDC accepts
current sourcee407/Book16d provider/header/deployment coupling11/HTTP14, six-file
Book union30 (3/1/7/9/3/7) and whole185files/480passed/19existing exclusions.
Current normal six-lesson formats/links/navigation, six publicHTML and six final
EPUB chapter payloads match. [Actual assembled record](../../project12-language-workflow-hardening/arc04-verified-adopter-recipes/cdc-verification.md)
retains tool/helper failures and strict-child-env corrected proof. Fresh final
actual-record assessment ACCEPTS real published01d6511a assembled close/retro/
receiving/delivery/planning checkpoint, closing all7arc/30child criteria. Historical edition
rows/counts/human acceptance stay separate and unchanged.
