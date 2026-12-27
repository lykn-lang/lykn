# S02b correction 02 · authoritative named-import grouping

Execute this correction of [refinement 01](cc-prompt-iteration01.md), then
return a frozen candidate to Sol CDC. This is the first correction after a
frozen-candidate review; retain the five-pass correction limit. RI-02/03/04
remain unresolved for named-import grouping. Lead owns Git and ledgers.

## Pinned finding and source route

Lead preserved candidate 1 in the index, tree
`79931c89e57ab6e7ca3c26957963788f04383d55`, staged binary-patch SHA-256
`75bbeb850a486a776625ea0d6263169f31771f38c7104db4d6c9fbef5e5ad93e`.
Do not stage or commit. Source is the constructor worktree/branch at baseline
`2400fa8b`, with candidate 1 staged; edit working tree only.

CDC reproduced these complete sources on the frozen candidate:

```lykn
(import "./missing.js" #a(Name))
(import "./missing.js" Default #o(Name))
```

Public, browser ordinary, native `check` and native `compile` accept both:
eight unintended admissions introducing synthetic named imports `array` /
`object`. Evidence is `target/a22-s02b-cdc/remaining-roles.{lykn,mjs}` and
`frozen-remaining-roles.log`. The local-type control there rejects correctly.
Lead independently confirms the emitted ESM in
`target/a22-s02b-lead/frozen/prefix.log`.

Native `classifier/forms.rs` guards imports in `classify_form_inner`, but
strict classification can take its import passthrough without that check.
`reader_intent` also returns after recognising import. Native codegen consumes
any list. The JS writer already checks `isSyntaxList`, yet the public result
proves the check is too late on the actual source path. Trace the retained
specifier container to its authoritative decoder; validate before lowering
erases origin, or preserve the container until validation. Do not add another
check only at an already-bypassed writer.

Inspect early raw module consumers too: JS `modules.js:edgesFor`, forwarding
admission in `producer-build.js`, and imported binding preparation use raw
list-shaped specifiers. Native resolved/source-interface module paths must
agree. Guard the selected named-specifier role before synthetic names enter
imports; share actual decoders/predicates where appropriate, without a global
form-name scanner.

## Repair and observable checks

- Reject all six reader-origin container kinds in supported named-specifier
  groups, including empty literals and default-plus-named imports. Use the
  authored native span and a useful grouping error. Retain ordinary malformed
  input diagnostics and existing import/profile boundaries.
- Preserve explicit `(array Name)`, `(object Name)`, aliases, default and
  side-effect imports. These remain legal names. Test source entry and a
  macro identity retaining the original import, not just canonical kernel IR.
- Preserve fresh generated/spliced lists and lists reusing an extracted head,
  quoted import data, dynamic-import value operands, and legitimate computed
  property expressions. Origin belongs only to its original container.
- Exercise supported raw/module profiles with a real provider/barrel where
  needed so the synthetic name could otherwise resolve. A missing-export
  error alone does not prove origin validation.
- Add durable source-boundary regressions and native check/checked/stripped
  controls. Explain the causal JS boundary on return. Refresh embedded code
  through the existing target.

Candidate 1's core matrix passed independently: 24 malformed controls across
four compile routes plus native check, and 16 legitimate programs running on
four routes/checking natively. Module/value and quoted/quasiquote preservation
probes passed. Independent workspace checking and native reader/origin/dispatch
and 7+5 module tests passed. Rerun affected evidence and final selected Deno
tests; retain unaffected evidence only with an explicit dependency/delta
assessment, never as a new run. New import controls need fresh proof.

## Intake and limits

Read this prompt, actual affected import paths and focused tests fully; give
a source-grounded readback before editing. No new AST redesign, runtime
metadata, legacy grammar, name bans, coordinate heuristics, dependencies,
broad S03 corpus or teaching work. Keep all original prompts and failures.

No Python execution is permitted. All research/adaptation helpers are
Lykn-only, bounded to reviewed paths and unshipped; no Ruby, Fennel,
handwritten JS tooling or Node. Product tests use existing languages. Evidence
stays in `target/a22-s02b-cc`; Cargo uses `target/a22-cc` with incremental off
and dev/test debug 0. Lead has returned the heavy build slot. No Git writes.
Return exact commands, exits, counts, causal explanation, changed paths and
new frozen delta identity. Do not start S03 before lead acceptance/handoff.
