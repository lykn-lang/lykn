# ADT implementation sequence across Projects 03 and 11

## Current opening order

**2026-12-21 · [L0 promoted](../../project03-language-evolution/arc11-annotation-and-function-head-diagnostics/artifacts/promotion-receipt.md).**
The compiler branch `release/0.6.x` now includes `ee48ef22` and Book
`main` includes `c711761`. Open L1 separately on a verified descendant.
The entries below preserve earlier decisions.

**2026-12-20 · [L0 verified privately](../../project03-language-evolution/arc11-annotation-and-function-head-diagnostics/closing-report.md).**
Integrate the paired diagnostic fixes before basing L1 on the release.
Start L1 with lexical parameter scope, arity, duplicate parameters and
regular recursion. Carry both corrected lessons into the §10.8 work.
F1 remains separately gated on producer compatibility. Neither has begun.

**2026-12-20 · [S04 accepted](../arc03-parametric-type-contract/closing-report.md).**
[Project03 Arc11](../../project03-language-evolution/arc11-annotation-and-function-head-diagnostics/arc-plan.md)
owns both L0 corrections. No generics or frozen producers in that delivery.

**2026-12-20 · [S04 design return](../arc03-parametric-type-contract/slice04-integration-and-staged-delivery/closing-report.md).**
Review the [Project03 scopes](../../project03-language-evolution/artifacts/parametric-delivery.md).
Start with L0a and L0b. The v1 imported-owner milestone can progress
independently. Later M1 validates metadata and M2 proves helper returns.
Earlier entries below preserve the decision sequence.

**2026-12-20 · [S03a accepted](../arc03-parametric-type-contract/slice03a-immutable-adt-defaults/artifacts/representation-decision.md).**
Require fully frozen outer cases under a versioned producer contract.
Preserve old mutable producers during transition. Proceed to S04 design.
Carry [Chapter 10](../arc03-parametric-type-contract/slice03a-immutable-adt-defaults/artifacts/book-receipt.md)
and the Chapter 14 migration example into the relevant receiving slices.
[Effects and higher ranks](callback-effects.md) remain separate research.

**2026-12-20 · [S03 accepted](../arc03-parametric-type-contract/slice03-callable-relationships-and-gradual-boundaries/artifacts/callable-decision.md).**
Review [S03a immutability](../arc03-parametric-type-contract/slice03a-immutable-adt-defaults/slice-plan.md)
before S04. Preserve [the private lesson](../arc03-parametric-type-contract/slice03-callable-relationships-and-gradual-boundaries/artifacts/book-receipt.md)
and test both D-2612-FHED and D-2612-RLST before enabling syntax.

**2026-12-20 · [Arc03 S02 accepted](../arc03-parametric-type-contract/slice02-type-constructors-and-parameters/artifacts/syntax-decision.md).**
Use Option A and typed bind in [S03](../arc03-parametric-type-contract/slice03-callable-relationships-and-gradual-boundaries/slice-plan.md).
Preserve [`:where`](where-constraints.md) for later review.
Repeat the [return controls](../arc03-parametric-type-contract/slice02-type-constructors-and-parameters/artifacts/release-controls.md)
before enabling any new type slot. S04 still owns integration decisions.

**2026-12-20 · [Project03 Arc10 promotion](../../project03-language-evolution/arc10-adt-subject-evidence/artifacts/promotion-receipt.md).**
The [Arc03 S01 baseline](../arc03-parametric-type-contract/slice01-current-types-and-consumer-witnesses/closing-report.md)
is accepted. Use release compiler `c2fdff16` and Book `262e1d3e`
for local evidence. Keep the [original comparison](../arc03-parametric-type-contract/slice01-current-types-and-consumer-witnesses/artifacts/selected-case-control.md)
on `746202ca`. The [620-program comparison](../../project03-language-evolution/arc10-adt-subject-evidence/slice06-public-parity/artifacts/accepted/composition.md)
establishes the local family boundary. Repeat those decisions with type
arguments and trusted module results when the relevant consumer exists.

| Project03 checkpoint | Project11 consumer | What still needs proof |
| --- | --- | --- |
| S01 evidence model, S02 bind/let | PT-04/07, PA-03 | Bind the family by lexical identity. A parameterized use also needs substitution. |
| S03 singleton, S04 same-owner joins | PT-06, PA-05 | A shared token does not resolve the absent argument of None or determine one generic instance at a join. |
| S05 mutations and escapes | PA-06, PG-07 | Revalidate payloads independently of the tag. Imported helpers require Arc06 LI-01 and a trusted callable result. |
| S06 parity | PA-04, PG-04, Arc06 Result consumer | Repeat actual diagnostics across routes and show a named Result in the Book after the relevant typed consumer is accepted. |

The S13 [composed private candidate](../../project03-language-evolution/arc04-qualified-adts/slice13-trusted-initialization-purity/artifacts/release-composition.md)
supersedes the historical pre-composition note below. It is outside the
Arc10 release baseline. Keep the top-level TDZ decision separate.

**2026-12-19.** [Project03 S12](../../project03-language-evolution/arc04-qualified-adts/slice12-public-adt-exports-and-declarations/closing-report.md)
shipped explicit public exports and declarations, including S11's qualified
use path. S11 default activation remains separate. [S13](../../project03-language-evolution/arc04-qualified-adts/slice13-trusted-initialization-purity/ledger.md)
is active through the private native host-capture checkpoint at `c5528704`.
Refresh against [release/0.6.x at 746202ca](https://github.com/lykn-lang/lykn/commit/746202caef35ea18e27a3a20d7bff6b9fd4a3076)
before composition. Keep the esbuild TDZ decision separate and promotion held.

| When | Work and dependency | Paired Book lesson |
| --- | --- | --- |
| In parallel with S13 | Project11 Arc03 S01–04 designs the first contract. Arc06 S01 tests the private API design against concrete local families. Project03 Arc06 can design imported interfaces. Each uses its own evidence and scope approval. | Outline one file example and freeze the original control. Keep draft syntax out of released lessons. S13 retains Chapters 33, 34 and 16. |
| After the local propagation decision | Arc06 S02 needs lexical return and cleanup evidence. It can proceed independently of generic implementation. | Show explicit matching and equivalent lexical exits, including an unsupported position and async failure. |
| After Arc03 approval | Arc04 delivers local declarations, construction and matching. Arc05 S01–02 then checks generic definitions and callbacks. | Chapters 10, 13 and 14 follow one success-type transformation, ambiguous constructor repair and a foreign mutation. |
| Once imported owners are verified | Arc05 S03–04 extends Project03 Arc06 LI-01 with a version decision and separate trusted-helper proof. The local work can proceed while LI-01 is open. | Chapters 16 and 10 contrast a constructor, a verified helper and JS-only declarations. |
| After API acceptance, typed modules and package gates | Arc06 S03 delivers optional packages and prelude migration. S04 joins S02 and S03 for generic imported propagation. S05 compares the real consumer with Project07 AT-01. | Show opt-in imports and the file pipeline from exceptions through matching, combinators and propagation. Verify both success and error paths. |

Each delivery pairs its own runnable lesson and reviewed diagnostics under
[AD-05](../project-plan.md#lykn-book-delivery). Project03 owns compiler and
interface changes. The package owner is assigned before delivery. Project07
keeps its original trial and authoring review. This sequence opens no work.

## Earlier milestones and planning context

**Parametric roadmap added, 2026-12-19.** The later library candidates below
now have concrete Project11 planning owners:
[Arc03 type contract](../arc03-parametric-type-contract/arc-plan.md),
[Arc04 local parametric ADTs](../arc04-local-parametric-adts/arc-plan.md),
[Arc05 parametric callables and module interfaces](../arc05-parametric-callables-and-modules/arc-plan.md),
and [Arc06 Option/Result and propagation](../arc06-option-result-and-propagation/arc-plan.md).
The last arc preserves the existing Arc02 API proposal and adds a concrete
local propagation proof that can proceed before generics. Its typed shared
library and imported propagation consume the applicable Arcs04–05 results.
The original compiler sequence, accepted local work and planned imported
interfaces remain inputs. Project03 owns compiler delivery. Project11 owns design and
composed acceptance. All four new arcs are planned.

**S26 compiler and Book promoted, 2026-12-15.**
The [promotion receipt](../../project03-language-evolution/arc01-compiler-semantic-integrity/slice26-explicit-any-match-fallback-census/artifacts/promotion-receipt.md)
records release `425d4c2d` and Book `72fd7b4b` for the direct `:any`
fallback rule.

**S26 accepted locally, 2026-12-15**

[Close](../../project03-language-evolution/arc01-compiler-semantic-integrity/slice26-explicit-any-match-fallback-census/closing-report.md)
records the narrow native rule, all 25 measured migrations and six Book
sections at source `425d4c2d` and Book `72fd7b4b`. Eight production rows are verified.
Both canonical source checks and actual native, warm-package and Book gates
pass. Existing runtime flaws remain explicit. No broader open-value policy,
public parity, constructor repair, integration or publication follows.

**S26 production iteration authorized, 2026-12-15:**
Operator reviewed the census and opens
[iteration01](../../project03-language-evolution/arc01-compiler-semantic-integrity/slice26-explicit-any-match-fallback-census/cc-prompt-iteration01.md)
for plain direct resolved:any source-fallback enforcement, all25measured
migrations and6Book files, through independent local closure. Fresh dedicated
source57182213/Book2c90; PE-01…08 open. Existing Some runtime mismatch is tracked
separately. No broader open/public/nominal/library/ABI policy, promotion/push,
parent closure or next implementation is authorized.

**S26 census checkpoint, 2026-12-15:**
[Independent result](../../project03-language-evolution/arc01-compiler-semantic-integrity/slice26-explicit-any-match-fallback-census/artifacts/checkpoint-report.md)
measures25projected direct:any missing-fallback sites in20baseline-valid
compiler inputs across13files, from1215actual inputs. Five census rows are
verified, without live diagnostics or Book edits. Review caller fallback
behavior and the4Book caller pages outside the future10§5/§7 teaching pair
before authorizing implementation. No blanket all-unproved, public, nominal,
library or ABI change; no next dispatch or publication follows this result.

**S26 census opening, 2026-12-15:**
[Project03 S26](../../project03-language-evolution/arc01-compiler-semantic-integrity/slice26-explicit-any-match-fallback-census/slice-plan.md)
investigates direct explicit:any formal fallback migrations on isolated57182213,
with read-only Book2c90 and future10§5/§7 pair. Five OC rows cover real native
observation, full denominators, actual baseline candidate CLI validation and an
independent Operator checkpoint. No enforcement, Book edit, all-unproved policy,
promotion/push or new implementation follows before review. Earlier S25 delivery
and broader open/public/nominal/imported/library/ABI owners remain distinct.

**S25 compiler and Book promoted, 2026-12-15.**
The [promotion receipt](../../project03-language-evolution/arc01-compiler-semantic-integrity/slice25-native-closed-match-coverage/artifacts/promotion-receipt.md)
records release `57182213` and Book `2c90f1a8` for bounded native
closed-family coverage.

**S25 local delivery accepted, 2026-12-14:**
[Close and bubble-up](../../project03-language-evolution/arc01-compiler-semantic-integrity/slice25-native-closed-match-coverage/closing-report.md)
records eight reproduced NC rows at source b58e10eb/Book2c90f1a8. Gate A
ad8281de proved the narrow envelope/migration census before Gate B activated
native full-owner diagnostics in retained positions. Independent real source,
warm consumer, unchanged JS/runtime and paired Book/render/IAB gates passed;
no caller migration was needed. Both candidates are clean and unpublished.
The authorized endpoint is local close: no push, promotion or next opening.
Broader subject evidence, open/public/browser/staged coverage, Boolean/payload,
nominal/imported/library/ABI and human/edition acceptance remain separate.
The prior scope/opening entries below are historical checkpoints.

**S25 Gate A accepted, 2026-12-14:**
[Independent decision](../../project03-language-evolution/arc01-compiler-semantic-integrity/slice25-native-closed-match-coverage/artifacts/gate-a-cdc-review.md)
accepts clean local ad8281de; final native/extraction replay confirms0 projected
caller migrations. Current [Gate B assignment](../../project03-language-evolution/arc01-compiler-semantic-integrity/slice25-native-closed-match-coverage/cc-prompt-iteration01.md)
delivers native checking and six Book pages at Book6461a26 baseline, followed
by full real source/routes/Book gates and independent local closure. All eight
NC rows remain open. No new release/public/open/nominal/library/ABI authority;
later human/edition and promotion decisions remain held.

**Ordered S25 execution opening, 2026-12-14:**
[Project03 Arc01 S25](../../project03-language-evolution/arc01-compiler-semantic-integrity/slice25-native-closed-match-coverage/slice-plan.md)
starts Gate A dormant native proof/traversal and actual migration census on
e4d431b7. Independent Gate A acceptance gates diagnostic activation and the
six-file Book delivery at Gate B. Book baseline6461a26; eight NC rows open.
Native retained-region/producer/effect limits are explicit; no public/open/
nominal/ABI/library work, promotion, push or next slice follows this authority.

**Historical native coverage scope, 2026-12-14:**
[Project03 Arc01 S25](../../project03-language-evolution/arc01-compiler-semantic-integrity/slice25-native-closed-match-coverage/slice-plan.md)
plans one native closed-subject delivery with paired Book chapters10/33. First
prove the narrow subject-owner/membership/discriminant/effects envelope and
inventory affected native regions/callers; then enable native coverage through
the reviewed traversal and actual file/build/dist/run routes. Eight NC rows
remain open. Keep legacy unproved top-level diagnostics separate; do not enable
the old pattern-only policy recursively. The warning pair is now promoted at
source d5dba507/Book6461a26, per the
[S24 receipt](https://github.com/lykn-lang/lykn/blob/59b4ac9af0d5a6822d50f221e03e62ebc9f3dfcc/project03-language-evolution/arc01-compiler-semantic-integrity/slice24-structural-match-usefulness/artifacts/promotion-receipt.md).
This is planning only, with no mutation prompt or new publication. Open-value
fallback enforcement, broader provenance, public/staged/browser coverage,
Boolean/payload policy, nominal/ABI/imported/library and human/edition gates
remain separate. Published Arc04 S10 has two promoted checkpoints at62120687
and active delivery02; S11–S13 retain their own dependencies and authority.

**S24 local result before promotion, 2026-12-14:**
[Project03 Arc01 S24 verification](../../project03-language-evolution/arc01-compiler-semantic-integrity/slice24-structural-match-usefulness/cdc-verification.md)
accepts all five SU rows at source4725ad2 and Book6461a26 chapter10 §5.
The native unreachable-warning candidate is now delivered in bounded S23/S24
components: guard S23 promoted, structural S24 locally accepted pending future
promotion authority. Seven structural controls preserve emitted JS/runtime,
including structural-only compile acceptance and unmatched throw. This does not
deliver explicit open-fallback enforcement, uniform traversal/public parity,
Boolean/payload-domain policy or ABI/caller migration. Those existing candidates
and qualified/imported/library owners remain held/open. No next slice, push or
remote CI is opened. Earlier scope/proposal entries below are historical.

**Scope update before S24 implementation, 2026-12-14:** Guard work is promoted at
source115eb9a4 with Book26267637, per the
[S23 promotion receipt](../../project03-language-evolution/arc01-compiler-semantic-integrity/slice23-guard-aware-match-usefulness/artifacts/promotion-receipt.md).
[Project03 Arc01 S24](../../project03-language-evolution/arc01-compiler-semantic-integrity/slice24-structural-match-usefulness/slice-plan.md)
scopes the remaining structural-warning/Book §5 component only. Structural-only
acceptance/runtime stays unchanged; explicit open-fallback enforcement remains
later work. No implementation dispatch or new publication this turn.
Published Project03 Arc04 S09 is closed atb6903e12, according to planning5cb9ba18;
its public owner/case result and downstream S10–S13/Arc06 gates retain their
own integration authority. The older starting-point narrative below remains
historical context, not the current S09 or release status.

**S23 task close, 2026-12-14:**
[Project03 Arc01 S23 verification](../../project03-language-evolution/arc01-compiler-semantic-integrity/slice23-guard-aware-match-usefulness/cdc-verification.md)
accepts the guard component at source115eb9a4 with Book28643306 chapter10 §4.
Structural warning behavior and chapter10 §5 remain a distinct held component.
The source and Book are clean dedicated task candidates; no integration,
publication, wider coverage or library opening follows this close. The original
planning proposal and its remaining obligations below are preserved.

**Planning proposal, 2026-12-14.** Project03 owns the compiler and module
changes. Project11 owns the exhaustiveness contract, the Option/Result
proposal and the consumer evidence that would support a library decision.
Project11 implementation remains on hold. Candidate rows below need normal
scope and source approval before opening. Existing Project03 assignments
retain their own authority.

**Bounded opening, 2026-12-14:** Operator authorized the guarded-prior-row
component of the native warning candidate as
[Project03 Arc01 S23](../../project03-language-evolution/arc01-compiler-semantic-integrity/slice23-guard-aware-match-usefulness/slice-plan.md),
after exact release `7fb021a3` native replay. Its paired Book delivery is
chapter10 §4. Structural-wildcard warnings remain a distinct held component
with chapter10 §5; no candidate obligation is dropped and no library trial,
uniform coverage, public analyzer or source integration is opened.

## Historical starting point

The local Project11 plan has the contracts and the Book requirement. For
Project03 status, this map uses GitHub's immutable planning revision
`01758e0fbea23112c55a125e7462172baf148d0d`, which contains newer Project03
records than the local planning checkout.

- **Arc05 is complete.** The exact native and public naming work and its
  composition supply accepted prerequisites. The release composition is
  recorded at `8a9a4e74`. Use the recorded handoff before proposing new
  binding work. [Arc05 close](https://github.com/lykn-lang/lykn/blob/01758e0fbea23112c55a125e7462172baf148d0d/project03-language-evolution/arc05-binding-semantics-and-hygienic-emission/closing-report.md)
- **Arc04 S08 is complete and promoted.** Its native owner and case facts
  reach check, compile and declaration consumers. The three S08 commits
  through `1435a806` are ancestors of the observed `release/0.6.x` tip,
  `7fb021a320762b9cfc7059081071ae29d6b7d015`. These are preparation for the
  nominal feature. [S08 closure and promotion](https://github.com/lykn-lang/lykn/blob/01758e0fbea23112c55a125e7462172baf148d0d/project03-language-evolution/arc04-qualified-adts/slice08-native-resolved-owner-case-unit/closing-report.md)
- **Arc04 S09 is open.** It starts from promoted `1435a806` and uses an
  existing flat-pattern consumer to verify public owner and case preparation.
  The active assignment preserves legacy flat behavior. [S09 plan](https://github.com/lykn-lang/lykn/blob/01758e0fbea23112c55a125e7462172baf148d0d/project03-language-evolution/arc04-qualified-adts/slice09-public-resolved-owner-case-unit/slice-plan.md)
- **Refresh the exhaustiveness baseline at implementation intake.** The
  accepted 23-case matrix is pinned to `904b13a5`. Since then, S08 changed
  native owner lookup, match analysis and declaration consumers, and scoped
  let changed the source regions to account for. Source inspection still
  shows direct-form analysis dispatch and guarded rows participating in
  usefulness. The updated release needs an actual replay before the old
  diagnostic matrix becomes a new baseline. [Audit](../arc01-adt-capability-audit/slice02-exhaustiveness-audit/closing-report.md) · [Later native owner consumer](https://github.com/lykn-lang/lykn/commit/1435a8065dedfec3105a372af7f638969e54e775)

## Compiler sequence and Book work

Use the [qualified ADT roadmap](https://github.com/lykn-lang/lykn/blob/01758e0fbea23112c55a125e7462172baf148d0d/project03-language-evolution/arc04-qualified-adts/arc-plan.md)
for existing slice identities. Rows marked **candidate** are additional
scope proposals for the compiler owner. Detailed slice identity and scope
belong to the future implementation opening.

| Slice or candidate | Dependency and parallel work | Lykn Book deliverable |
| --- | --- | --- |
| **Existing Arc04 S09 — public owner and case preparation** | Continue its existing assignment after S08. Agree the facts consumed by later coverage and resolve them at their owning whole or fragment boundary. | Chapter 33 §§3–6. Explain source expansion, scoped owner facts and how native and public routes consume them. Use a same-module flat example that runs on the delivered source. Reserve qualified examples for S11. |
| **Candidate — correct native unreachable-arm warnings** | Smallest independent correctness increment after a fresh baseline and explicit opening. Use separate false-guard and partial-object witnesses plus an actually unreachable duplicate. It can run beside S09 from the released native baseline if the two lanes have disjoint source and fixture ownership. Route through the Project03 semantic-analysis owner and retain the existing guarded-match diagnostic evidence. | Chapter 10 §§4–5. Walk through why a false guard or an absent property reaches the fallback, then show a genuinely redundant arm and its diagnostic. |
| **Existing Arc04 S10 — typed boundaries** | Prepare its case inventory beside S09. Scope built-in guard parity and nested projection/effect checks independently where possible. Any work touching public helpers and finalizers shared with S09 uses an agreed handoff. Its accepted boundary proofs feed S11. | Chapter 10 §2 and Chapter 14. Show what a typed boundary checks, why an unrelated tagged object is insufficient, and which checks apply in the supported modes. Include a nested field with an observed failure. |
| **Existing Arc04 S11 — local nominal activation** | Join S08 and S09 owner facts, S10 boundary proofs and the accepted Arc05 naming/discard checkpoints. Co-deliver local construction, matching, guards and corpus migration. | Chapter 10 §§2–6 and Chapter 14. Teach qualified construction, bare zero-field values, nested patterns and same-spelled variants from different owners. Show what copying or JSON preserves and how to reconstruct an ADT after validation. |
| **Candidate — uniform local exhaustiveness enforcement** | Start the source-position inventory and paired fixtures early. Coordinate analysis traversal with S08/S09 facts and S11 scope boundaries. Native and public parity can be developed in parallel after the shared subject-evidence rules and fixture expectations are frozen. Stage enforcement against an inventory of existing partial matches. Keep the public claim held until equivalent native, public, staged and in-app behavior is verified. | Chapter 10 §§3–7, Chapter 13 conditional binding and Chapter 33 §§4–6. Move the same closed match into a statement, a return and a binding, then omit a case. Pair an open JS object with an explicit fallback and an intentional `if-let` or `when-let`. Teach exactly the delivered diagnostic categories and position guarantees. |
| **Existing Arc04 S12 — declarations and local public consumers** | Follows S11. Check local runtime and generated declaration contracts with actual CLI, TypeScript and supported public consumers. Declaration work and coverage parity can proceed on disjoint paths after agreeing owner and diagnostic inputs. | Chapters 14 and 33. Show a real checked consumer, what the generated declaration conveys, and how the runtime and static routes relate. Annotate the edition and actual compiler route. |
| **Existing Arc04 S13 — trusted initialization purity** | Uses the reviewed producer/writer contract and S11/S12 consumers. Supplies the initialization provenance that selective emission depends on. | Chapter 33 or its linked toolchain discussion. Use a small retained-effect example to explain which initialization can disappear and which application effects still run. Record what the production route actually does. |

The local exhaustiveness candidate has two concerns that can be sized into
separate assignments. First make traversal and closed-subject diagnostics
agree for the supported positions. Then enable the explicit open-fallback
rule with its caller and Book migrations. The rule applies uniformly once
delivered. Choose how to identify a finite Boolean domain and how precise a
nested missing-case witness must be before expanding their acceptance.
Use the original candidates and current compiler ownership when deciding
which files can safely overlap. [Exhaustiveness contract](exhaustiveness-contract.md)

## Imported ADTs and package delivery

The [Arc06 roadmap](https://github.com/lykn-lang/lykn/blob/01758e0fbea23112c55a125e7462172baf148d0d/project03-language-evolution/arc06-adt-modules-and-library-integration/arc-plan.md)
retains its dependency order. Interface design can proceed alongside local
work. Execution consumes the accepted local semantics and declaration ABI.
Selective delivery also consumes the applicable initialization provenance.

| Slice or candidate | Dependency and parallel work | Lykn Book deliverable |
| --- | --- | --- |
| **Existing Arc06 S01 — imported interfaces and ABI** | Local Arc04 closure and declaration ABI plus applicable Arc05 binding behavior. Prepare the interface design early. Verify aliases, barrels and distinct producer instances on actual module routes. | Chapter 16 §§2–6. Follow a type from producer to importing and re-exporting consumers. Explain how the original owner survives aliases and what happens when two producer instances are distinct. |
| **Candidate — close imported subjects returned by helpers** | Arc06 S01 establishes owner and case identity across modules. Plan a separate compiler decision for trusted function result facts and their runtime or static proof under the exhaustiveness contract. Imported constructors and results of library functions get distinct acceptance cases. Choose the owning slice during Arc06 planning. | Chapter 16 and Chapter 10 §7. Show an imported constructor, a helper whose declared result carries verified closure evidence, and an untyped foreign value handled with an explicit fallback. |
| **Existing Arc06 S02 — selective emission comparison** | S01 plus the accepted local core and the recorded Operator decision before running the frozen comparison. Keep the existing receipt obligations. | Prepare the Chapter 33 explanation of owner identity and retained effects for the eventual delivered strategy. Source the published examples from the production S03 outcome. |
| **Existing Arc06 S03 — build, package and decoder composition** | Follows S02's decision and verifies the real strategy with the relevant Arc04/05 inputs. Re-pin the original decoder. Coordinate with Project07, which owns the format research and actual JSON/YAML library decisions. | Chapters 14 and 16. Use real imports through build and staging in a fresh consumer. Demonstrate the missing-field, explicit-null and error cases without changing external wire shapes. Show the observed optional package loading behavior. |
| **Existing Arc06 S04 — API and docs audit** | Reconcile actual release-to-candidate routes and documented coverage after feature composition. Review can prepare site inventories earlier. | Check the shipped explanations across Chapters 10, 14, 16, 33 and 34. Reconcile prose, fences, output and browser-route claims against the exact candidate. |
| **Existing Arc06 S05 — docs and human review** | Implements the findings from S04 and reconciles earlier paired Book deliveries and Project07's original human-source obligations. | Finish cross-links, migration advice, rendered narrative and reader exercises. Keep each earlier feature's first truthful example with that feature's delivery slice. |

## Project 11 library candidates

| Candidate | Dependency and parallel work | Lykn Book deliverable |
| --- | --- | --- |
| **Private Option/Result API proof** | After API and trial scope approval, use current `:any` payloads and owner-local matching. This can run beside S09, warning work or module design in its own home. Measure whether common calls and error propagation are readable with real decoder and JS boundary use cases. | Draft the Chapter 10 §8 and Chapter 13 example as candidate material. Teach absence, explicit null and expected failure with one task. Mark draft syntax and package choices as proposals until delivery. |
| **Canonical optional packages** | After draft API acceptance, Arc04 nominal and declaration support, Arc06 imported interfaces and real package delivery, and the relevant exhaustiveness proofs. Resolve trusted helper results before promising exhaustive matches on their return values. Option and Result can have separate source owners after freezing shared function and callback conventions. Coordinate the shared Book passages. | Chapters 10 §8, 13 and 16. Show real opt-in imports and one runnable pipeline. Explain eager versus lazy fallback, preserved error context, and what users can check with the available payload types. |
| **Parametric ADTs and helper signatures** | Design can proceed beside the private API proof. The compiler needs a separately scoped Project03 type-system decision for type parameters, callback relationships, result evidence and consumer declarations. Option/Result supplies the use cases. Canonical dynamic-payload delivery can be a separate decision. A promised statically typed decoder pipeline consumes the parametric contracts first. | Extend Chapter 10 §8 and the typing lesson with a matched pair of pipelines. Show where the payload type changes and where the Result error type stays fixed. Demonstrate what the compiler rejects using the delivered syntax. |

[Option/Result proposal](option-result-api-proposal.md) · [Book delivery requirement](../project-plan.md#lykn-book-delivery)

## Original opening order (superseded)

Finish the active public S09 preparation. The smallest new compiler slice is
the native warning correction, on a refreshed baseline and with separate
controls for guards and object shapes. In parallel, prepare the private API
proof, the imported-interface design and Book outlines. Open the actual
library trial only after its question and scope are approved. For the public
library, the path runs through local nominal delivery and declarations,
imported identity and staged package proof, then the applicable route and
helper-return guarantees. Generics join that path only if the chosen delivery
promises typed payload composition.

Every implementation slice carries the applicable Book update and the pinned
Book/readability acceptance evidence. This map remains at the planning
stage, with implementation and release decisions held.
