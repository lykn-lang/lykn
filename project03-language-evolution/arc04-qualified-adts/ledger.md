# Qualified ADTs arc ledger

2026-12-19. [Private S13 composition](slice13-trusted-initialization-purity/artifacts/release-composition.md)
reproduces native LC-06 evidence on the refreshed release. The measured
package and default Book examples contribute to LC-07. They do not settle
the TDZ contract, Public optimization, imported identity or promotion.

2026-12-19. [S13 native host capture removal](slice13-trusted-initialization-purity/artifacts/native-host-capture-removal.md)
adds private evidence for LC-06 at `c5528704`. [TI-01–05](slice13-trusted-initialization-purity/ledger.md)
remain open for composition, including the paired Book. Project11 PA-07
will compare erased owners against the accepted representation. This
future comparison gives no additional closure or promotion authority.

2026-12-17. [S12 closes](slice12-public-adt-exports-and-declarations/closing-report.md)
with compiler `89b1ad72` and Book `56ccd982` published and verified.
Its five rows pass, including exact public ADT exports, owned
package declarations, the size check, hosted CI and Book deployment.
S11 default activation and the wider Book migration, S13 purity and
Arc06 imported-owner composition retain their original gates.

2026-12-17. [S10 closes its bounded handoff](slice10-typed-boundary-prerequisites/closing-report.md)
with compiler `538b90af` and Book `37cf4340` published and verified.
[Promotion evidence](slice10-typed-boundary-prerequisites/artifacts/d28-promotion.md).
TB-01 and TB-03 retain their accepted dispositions. TB-04 and TB-05 close
on the measured compiler/Book composition and exact handoff. TB-02's
remaining geometries are deferred under Arc04. The S11–S13, LC-04/05 and
Arc06 obligations retain their recorded owners and evidence requirements.

2026-12-15. [S10 void admission](slice10-typed-boundary-prerequisites/artifacts/release-void-promotion.md)
closes TB-03 at release `c12e0da7` and Book `28d1e050`. Checked and stripped
admission and explicit-return preservation passed independent verification.
Generator and iterator design, remaining S10 composition, nominal activation
and wider consumer obligations remain open.

2026-12-14. [S10 checkpoint](slice10-typed-boundary-prerequisites/cdc-verification.md)
accepts builtin runtime guards and the first selected clause-body
object projection increment at task `d3e130c0`. Formal parameters
and iterator-crossing paths remain in S10, with nominal activation
remaining in S11.

2026-12-14. [S09 is on release](slice09-public-resolved-owner-case-unit/artifacts/release-public-owner-case-promotion.md)
at independently validated `7a5db687`. [S10 opens](slice10-typed-boundary-prerequisites/ledger.md)
with its five typed guard and boundary prerequisites. The original
LC-04/05 and QA-03 retain their wider qualified-feature scope.

2026-12-14. [S09 closes](slice09-public-resolved-owner-case-unit/closing-report.md)
with the five criteria verified at task `b6903e12`. S10 and S11 receive
the exact public whole and fragment owner/case facts. QA-03 and LC-02/05
retain their full qualified feature and consumer obligations.

2026-12-14. [S08 is on release](slice08-native-resolved-owner-case-unit/artifacts/release-native-owner-case-promotion.md)
at independently validated `1435a806`. [S09 opens](slice09-public-resolved-owner-case-unit/ledger.md)
from that published tip. QA-03 retains the complete public and qualified
feature and consumer obligations.

2026-12-14. [S08 closes](slice08-native-resolved-owner-case-unit/closing-report.md)
at task `1435a806`. The five native preparation criteria pass independent
review. The accepted owner/case, lexical-scope, and declaration evidence
feeds the S09 public preparation and later S10–S13 roadmap. QA-03,
LC-02/05 and the Arc06 module and library obligations remain open.

2026-12-14. [S08 native nested regions](slice08-native-resolved-owner-case-unit/artifacts/native-nested-region-cdc-verification.md)
are independently accepted at `cc4adeee`. The private native pass records
owner facts at executable nested locations and preserves the checked
ordinary outputs. QA-03 and the remaining S08 consumer and closure proofs
stay open.

2026-12-13. [S08 typed declaration and case checkpoint](slice08-native-resolved-owner-case-unit/artifacts/typed-native-cdc-verification.md)
is accepted at `345cdfcd`. Native analysis and declarations consume the
unit-owned identity table. Actual lexical owner queries and any nominal
activation still have their separate proofs under S08 and S11.

2026-12-13. [S08 NO-01/02](slice08-native-resolved-owner-case-unit/cdc-verification.md)
close at `d8e75d81`. QA-03 remains open, including typed identities and their
actual downstream consumers. The native source behavior range goes to Arc06
LI-04.

2026-12-13. [S08 opens](slice08-native-resolved-owner-case-unit/ledger.md)
from pushed release `8a9a4e74`. The first assignment targets native
pre-emission preparation and inline-exported type registration. QA-03 and
original LC-02/05 remain open pending their complete consumer evidence.

2026-12-13. [Arc05 BS-09 composition](../arc05-binding-semantics-and-hygienic-emission/closing-report.md)
supplies the completed native/public binding prerequisite for the local ADT
roadmap. The original QA and LC dispositions and remaining acceptance
checks stay with their recorded owners.

2026-11-13 v2.0: original statuses are unchanged. Arc05 owns general binding
work; Arc04 S08–S13 own the remaining local ADT core; Arc06 owns former
downstream S04–S07. These are recorded roadmaps, not opened source slices.
Implementation remains paused. Original QA-04–06 continue to verify the whole
promised outcome using the named Arc06 deliveries, not pointers alone.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| QA-01 | Constructor, pattern, identity and emission contracts are settled | S01 contract and protocol review with explicit decisions and limits | correctness-grade | Operator, NE-T02 | done | Independent [S01 final design review](slice01-contract-and-emission-design/cdc-verification.md#iteration04-final-design-acceptance--2026-11-11) accepts candidate 4d4aef29's contract/proposal only. No software, experiment or production-layout acceptance. |
| QA-02 | Nested and zero-field constructor behavior agrees across compilers | Original NPAT/ZVAR witnesses and discriminating regressions | correctness-grade | D-2611-NPAT/ZVAR | done | [S02 independent verification](slice02-existing-adt-correctness/cdc-verification.md) reproduces correctness at task 0829e892 across native/canonical/embedded paths and accepts final metadata at b61c9968. All five PC rows done; no release or qualified-feature claim. |
| QA-03 | Qualified source and public runtime entry points work coherently | Native/public/CLI/module consumers, guards, diagnostics and declarations | correctness-grade | Operator | open | [Local core roadmap S08–S13](arc-plan.md), [binding prerequisites](../arc05-binding-semantics-and-hygienic-emission/ledger.md) and [module LI-01](../arc06-adt-modules-and-library-integration/ledger.md). Accepted B2-LX/B2-UNIT and other S03 checkpoints remain bounded inputs; no qualified feature acceptance. |
| QA-04 | Build, package, size and JSON research consumers compose | Actual selective/escaping namespace builds, API checks and repinned original decoder comparisons | correctness-grade | Micro-deployments, Project07 | open | [Arc06 LI-01/02/03/06](../arc06-adt-modules-and-library-integration/ledger.md), former S04/S05 ownership; original experiment checkpoint retained. |
| QA-05 | Full API/documentation impact is accounted for | S06 changes/consumers/reference audit and explicit remaining owners | correctness-grade | Operator post-work audit request | open | Former S06 now [Arc06 LI-04](../arc06-adt-modules-and-library-integration/ledger.md); coordinate Arc01 CI-07. |
| QA-06 | Required documentation and human source review are integrated | Conditional S07 proof and actual operator dispositions | serious | Operator, Project07 AE-05 | open | Former S07 now [Arc06 LI-05](../arc06-adt-modules-and-library-integration/ledger.md); separate book and actual human acceptance remain. |
