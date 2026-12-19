# Deferred ADT work and current owners

## Search boundary

Inventory taken from committed `planning` at
`971379bbf3a9d2ad94edda10797caf2ccd5a46de`. Screened the indexed Project01–10
homes, their project, arc and slice plans, both backlog homes and linked
decision and verification records. The committed tree census contains 266
paths matching the canonical plan/backlog names or the root backlog folder,
including historical imported plan records. The screen used ADT, algebraic
data, sum and variant types, constructors/owner identity, matching,
exhaustiveness, parametric types, occurrence typing and prelude terms.
Inspected the relevant owner plans and historical handoffs. Scope notes in
old backlogs survive as provenance. The current disposition uses a newer
closing receipt or roadmap when available. Project09 work continued in
parallel after this pin.

## Deferred, paused or unresolved

| Work | Disposition and re-entry | Owner and evidence |
| --- | --- | --- |
| Qualified local construction and nominal membership | Accepted design. Local implementation remains paused in the Arc04 roadmap after retiring the partial S03 execution container. S08/S09 carry separate native/public resolved owner/case facts, S10 typed boundary prerequisites, S11 coherent local nominal activation, S12 declarations/local consumers, and S13 trusted initialization purity. Current local tag guards are weaker. | [Project03 Arc04 roadmap](../../../../project03-language-evolution/arc04-qualified-adts/arc-plan.md), [accepted contract](../../../../project03-language-evolution/arc04-qualified-adts/slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md), [NE-T02 and NE-D02](../../../../project03-language-evolution/BACKLOG.md#ne-t02--user-type-annotation-guard-is-only-tagged-object-shaped) |
| Binding identity and generated-name hygiene | Project03 split shared source/binding/discard and emission prerequisites into Arc05. Use accepted individual checkpoints where applicable. Exact lexical identity and native/public/declaration composition are distinct obligations. | [Project03 Arc05](../../../../project03-language-evolution/arc05-binding-semantics-and-hygienic-emission/arc-plan.md), [historical S03 carry-forward](../../../../project03-language-evolution/arc04-qualified-adts/slice03-local-qualified-nominal-core/slice-plan.md) |
| Imported ADT identity, layout and cross-module exhaustiveness | Historical MVP deferral now has a concrete owner. S01 needs real nonexecuting module/interface resolution, aliases/reexports and actual runtime ABI. The current audit directly reproduced the field-binding boundary in a two-module consumer. Closing #9 covers the same-module export case. | [Project03 Arc06 S01](../../../../project03-language-evolution/arc06-adt-modules-and-library-integration/arc-plan.md), [MVP deferrals](../../../../project01-mvp/arc03-surface-language/arc-plan.md) |
| Selective emission, bundle costs and production integration | S02 retains the already-defined two-strategy evaluation and frozen operator checkpoint. S03 covers chosen production lowering, escaping namespace, actual build/dist/consumer and a repinned JSON decoder. Distinguish trusted initialization from effects of application values and guards. | [Project03 Arc06 S02–S03](../../../../project03-language-evolution/arc06-adt-modules-and-library-integration/arc-plan.md) |
| Public API, declarations, guides, Book and human source review | Arc06 S04–S05 retain range-based audit and conditional doc/human handoff. Include browser/public/native API evidence, generated TS declaration consumers, source migrations and assertion-mode limits. NE-D02 records the concrete zero-field guide example. Project07 retains its original guide, Book and human authoring obligations. | [Project03 Arc06 S04–S05](../../../../project03-language-evolution/arc06-adt-modules-and-library-integration/arc-plan.md), [Project07 Arc02](../../../../project07-core-library-research/arc02-lykn-authoring-evidence/arc-plan.md), [Project07 Arc03](../../../../project07-core-library-research/arc03-findings-and-integration/arc-plan.md) |
| Parametric ADTs, branch narrowing and stronger static checking | DD-17/DD-21 defer polymorphic payloads, occurrence typing and propagation beyond limited checks. Guide 05 still records parametric support as future. No active standalone owner or scheduled release surfaced for a general parametric type-system design. A nominal owner token and a generated discriminated declaration are distinct from typed value flow. The A6 typed-AST discussion is compiler architecture research. | [DD-17](../../../../project01-mvp/arc03-surface-language/artifacts/design/06-final/0022-dd-17-type-match-algebraic-data-types-and-pattern-matching.md#open-questions), [DD-21](../../../../project01-mvp/arc03-surface-language/artifacts/design/06-final/0026-dd-21-type-analysis-and-exhaustiveness.md#open-questions), [Project03 backlog](../../../../project03-language-evolution/BACKLOG.md) |
| Match syntax, diagnostics and performance | Historical questions include array patterns and coverage, simultaneous subjects, cell misuse, side-effecting guards, unreachable-warning severity and pattern matrix performance. Or-patterns and pin patterns were considered and rejected in DD-17. The active roadmap does not automatically reopen them. The top-level/function coverage split and false guarded reachability warning supply current audit cases regardless of future syntax. | [DD-17](../../../../project01-mvp/arc03-surface-language/artifacts/design/06-final/0022-dd-17-type-match-algebraic-data-types-and-pattern-matching.md), [DD-21](../../../../project01-mvp/arc03-surface-language/artifacts/design/06-final/0026-dd-21-type-analysis-and-exhaustiveness.md) |
| Runtime prelude and optional combinators | DD-17 designed Option/Result runtime prelude injection. The current release supplies pattern metadata and no runtime constructors through that route. No dedicated shipped Option/Result package or active implementation plan surfaced for a common ADT API. The distinct collection-prelude discussion was held for design and later recommended against a datum-last prelude. It does not settle Option/Result policy. | [DD-17 prelude decision](../../../../project01-mvp/arc03-surface-language/artifacts/design/06-final/0022-dd-17-type-match-algebraic-data-types-and-pattern-matching.md#option-and-result--stdlib-with-compiler-recognition), [owed 0.7.x rows](../../../../backlog/owed-0.7.x-rows.md), [Project03 threading slice](../../../../project03-language-evolution/slice03-threading-macros/slice-plan.md) |
| Record and constructor teaching | D-2607-5MJC asks for a one-case record with emitted multi-field layout. Current Guide 00 and Book Chapter 10 demonstrate multi-field sum cases. A dedicated single-case record and emitted JS example remains a distinct editorial acceptance target. | [Root discoveries](../../../../backlog/discoveries.md#d-2607-5mjc--record-types-and-multi-field-constructor-layout-undocumented) |
| JSON/YAML authoring and data boundaries | Original JSON decoder research, recursive/value/interop checks, format semantics, optional module packaging and guide/Book/human review remain Project07's obligations. Re-pin original tests to accepted compiler inputs. Project11 can use the use cases and conclusions as evidence. | [Project07 roadmap](../../../../project07-core-library-research/project-plan.md), [Arc02 authoring](../../../../project07-core-library-research/arc02-lykn-authoring-evidence/arc-plan.md), [Arc03 findings](../../../../project07-core-library-research/arc03-findings-and-integration/arc-plan.md) |
| htmx applied ADT caller | Project09 Arc07 S01 independently proves owner-local matching through the real build/dist fixture and in-app browser on `72c7e3e5`. HA-03/04 remain open. The S02 reference receipt is upstream-only and the product caller or evidence-backed no-op remains unestablished at this scan. Imported matching belongs to Arc06 if an actual call path needs it. | Local Project09 Arc07 acceptance at planning commit `f0729b9a2fb6395a34e6a0d185b2416f132753ad`; [published Project09 package roadmap](../../../../project09-htmx-port/project-plan.md) |

## Runtime constructor reproduction from Slice 26

On `release/0.6.x` at `5718221306e695cb4cc4d126e5c3e570d6d1f2a7`,
native `lykn check examples/surface/data-types.lykn` succeeds. With Deno
2.9.6 and the real locally built `@lykn/consl`, running the same example
exits 1 at the first `Some(42)` call with `ReferenceError: Some is not
defined`. The example describes Option as auto-imported. The prelude
registers its constructors for analysis, while the emitted module needs a
runtime binding for construction.

This reproduces the existing prelude finding in a shipped example. Route
the example’s runtime and documentation correction through the deferred
Option/Result work. Slice 26 covers explicit match fallbacks.
[Discovery D-2612-SOME](../../../../backlog/discoveries.md#d-2612-some--adt-example-calls-an-unbound-some-constructor) ·
[Pinned example](https://github.com/lykn-lang/lykn/blob/5718221306e695cb4cc4d126e5c3e570d6d1f2a7/examples/surface/data-types.lykn)

2026-12-19 routing update. [Arc06 S01 and S03](../../../arc06-option-result-and-propagation/arc-plan.md#prelude-migration)
own the refresh and migration under [RP-07](../../../arc06-option-result-and-propagation/ledger.md).
Keep the original failure as a control until the planned regression passes.

## Reconciled historical items

- **NPAT and ZVAR.** D-2611-NPAT and D-2611-ZVAR captured genuine nested
  local matching and public parenthesized zero-field defects in older source.
  Project03 Arc04 S02 later closed the bounded repair and recorded independent
  0.6.x integration at `0829e892`. The pinned audit reran the relevant positive
  fixture in both compilers. These fixes are evidence for local forms, with
  nominal activation and public unknown-constructor behavior still separately
  scoped. [Root discoveries](../../../../backlog/discoveries.md#d-2611-npat--nested-constructor-patterns-emit-unbound-references) · [Project03 S02 close](../../../../project03-language-evolution/arc04-qualified-adts/slice02-existing-adt-correctness/closing-report.md)
- **Exported local ADT #9.** Project08 owns the regression pair, and
  Project09 owns the htmx integration witness. The pair is present in the
  current audited release and passed in both compilers. The historical
  `export` design question has a concrete local answer and a still-open
  imported-identity boundary. [Project08 Slice03](../../../../project08-maintenance/slice03-exported-adt-pattern-bindings/closing-report.md). The Project09 S01 close is preserved in the local planning commit cited in the htmx row.
- **Other backlog neighbors.** RTCK covers return-check documentation.
  JSCF records a composed generated-JS issue rather than an ADT feature,
  and A6 targets a typed compiler AST. Keep links where the actual contract
  overlaps. Those entries give no evidence of a generic ADT API. [Root backlog](../../../../backlog/discoveries.md) · [Project03 backlog](../../../../project03-language-evolution/BACKLOG.md)
