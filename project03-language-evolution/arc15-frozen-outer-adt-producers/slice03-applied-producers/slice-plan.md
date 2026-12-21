---
project: project03-language-evolution
arc: arc15-frozen-outer-adt-producers
slice: slice03-applied-producers
status: complete
version: "1.0"
planned-release: null
---

# F1.3 · applied frozen-outer producers and L3 handoff

[Verified privately](closing-report.md) on compiler `51bc61c1`
and Book `cbe99707`. See the [ledger](ledger.md) for evidence.

Authorized on 2026-12-21 in Autonomous Mode. Start from the verified
[F1.2 pair](../slice02-monomorphic-exports/closing-report.md),
compiler `9ff3fcae`, Book `f7a2d1e`. The L2 writable release control
is compiler `c11e41bf`, Book `60da4c0`. Use Sol 6.1/high CDC and
Luna 6/high for independent native and Public implementation lanes.
Compiler branch `codex/p03-a15-applied-frozen-outer`. Book branch
`codex/p03-a15-applied-frozen-outer-book`.

## Scope

Allow the existing trial profile to select a direct authored local
L2 generic declaration. Preserve L2 construction, expected-type,
recursive-owner and erased ABI rules. All instances share the evaluated
owner and zero-field singleton. Freeze selected outer cases in both
native assertion modes and the Public/browser runtime. Keep declared
fields and tag descriptors, protected brand, prototype and nested
references. Retain source diagnostics for direct attributable writes
and runtime enforcement for reflection.

Use existing CLI owner selection and API options. Keep the ordinary
writable profile, other owners, v2 monomorphic export packages and
generic export rejection. Local applied producers use the trial
stdout/JavaScript APIs. Module delivery, imported type evidence,
changing the default, release integration and L3 pattern inference
remain separate.

## Acceptance

- Replay the [original L2 verification matrix](../../arc13-local-parametric-construction/artifacts/preflight/verification-criteria.md)
  with the same sources and static oracle. Compare default on the
  accepted baseline and candidate. Exercise both profiles through native
  check and checked/stripped execution, strict Public and actual
  browser APIs over workspace and staged packages. Retain the separately
  labelled non-strict controls. Select the intended defining owner,
  which can differ from the owner named by a nested diagnostic.
- Carry through the original ABI fixture, with the expected runtime
  differences for freezing and reflective mutation. Verify direct
  write rejection and nested referent mutation separately, together
  with erased arguments, one singleton per owner, independent
  evaluations, regular recursion and unchanged unselected owners.
- Run real build/dist, classic browser execution, the unchanged
  96 KiB gate and the full compiler suite. Verify Book §10.8 from
  its actual published source fence in both profiles and checked
  and stripped emission. Render HTML and EPUB and inspect in-app.
- Record the private F1/L3 handoff with both profiles, exact pins,
  evidence of each acceptance gate and the remaining L3 approval
  and migration gates. Independently verify the compiler and Book
  pair before closure.
