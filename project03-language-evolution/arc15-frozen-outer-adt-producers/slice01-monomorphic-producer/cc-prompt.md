# F1.1 · approved implementation assignment

2026-12-21. The Operator approved Slice 01 after the
[F1 plan](../arc-plan.md). Start from compiler `c11e41bf`, Book `60da4c0`,
and the [actual writable controls](../artifacts/preflight.md). Use
`codex/p03-a15-frozen-outer-producer` and `codex/p03-a15-frozen-outer-book`
in isolated worktrees. Sol 6.1/high coordinates and independently verifies.
Luna 6/high owns the native and Public/browser implementation lanes.
Use Lykn for new probe drivers and real generated output for verification.

## Shared producer option

- Native `lykn check` and `lykn compile` pair
  `--adt-producer-profile frozen-outer-v2 --adt-producer-owner Reading`.
  Candidate compile writes JS to stdout, including with assertions
  stripped. Deliberate shell redirection into a fresh directory keeps it
  separate from ordinary `-o`, build, dist, and publish output.
- Strict Public `lykn` and browser `compileLykn` take
  `{adtProducerProfile: "frozen-outer-v2", adtProducerOwner: "Reading"}`.
  Unknown/missing profile inputs, unsupported modes, ambiguous declarations,
  exports of the selected type, and nonmonomorphic targets must reject.
  Calls without either option use the original profile.
- Resolve one direct private defining declaration before activation.
  Use existing namespace emission, captured host references and
  descriptor construction. Freeze the completed outer object before its
  first return. Keep the token/singleton ABI and borrowed measurement
  reference. Diagnose attributable direct member writes, including via a
  simple immutable local alias. Test lexical shadowing and a second owner.
- Native owns Rust source and CLI options. Public owns maintained JS,
  browser wrapper, embedded mirrors and JS-focused cases. Coordinate
  before editing a shared file. The arbiter owns the paired Book, staged
  composition and final commits. Use repo Lykn guides and the domain
  Rust or JS/Deno guidance as applicable.

## Result and oracles

Execute tests on the actual release control and the paired candidate. Read
the [witness table](slice-plan.md) before adding coverage. Require real
same-type writes to fail statically for attributed sources and test
unattributed mutation through the emitted object's own descriptors.
Use a changed descriptor and a different prototype in the reflective
falsifiers. Capture the actual strict and sloppy JS outcomes, side effects
and singleton/owner identity. Use the same case construction and output
checks through native checked and stripped, strict Public and browser.

Replay workspace, existing embedded compiler, and actual staged browser
entrypoints. Compare the bytes of an ordinary producer emitted before
and after a candidate build; verify stale destination avoidance and
per-invocation options. The first working candidate must pass the full
96 KiB browser recipe. Then run the full compiler gate and the paired
Book's default fences and candidate-specific native executions. Reproduce
the final source pins independently and report unsupported scope.

The migration check covered current write controls in the compiler and
the paired Book. The two existing ADT payload writes in §§10.7 and 14.4
remain writable controls. Chapter 14.4 gains the same-source profile
comparison, and §10.2 links the producer decision to the experiment.
Later slices own public v2 ABI and declarations, generic producers, and
the composed F1 evidence that opens L3.
