# Exported ADT field bindings closing report

Luna/high implementation attestation with CDC delivery evidence, recorded
on 2026-12-13. The local regression candidate
`1a1cb0520ea81b7576bc9bd1604023aba33d951a` is based on GitHub
`release/0.6.x` at `9e67f980`. The original issue already works at that
release pin. The candidate commits a targeted test for the behavior.

| Row | Disposition | Evidence |
| --- | --- | --- |
| EA-01 | Done | The exact reported function returns 42 in native and public execution for both declarations. The new pair catches the old native failure and exercises the same compiler entry points. |
| EA-02 | Done | Runtime checks verify renamed locals, field reads once in declared order, and negative guard fallback. Existing recursive, zero-field, macro hygiene and isolated-compilation controls passed with the full gate. |
| EA-03 | Done | Fresh staged public and browser packages, the real browser bundle, and cold materialized compiler output pass on the exact fixture pair. The existing surface and project-structure guides document typed matching and inline type exports. Guide changes were a no-op. |

The [assignment](cc-prompt.md), [independent review](cdc-verification.md)
and [retrospective](cdc-retrospective.md) record the close.
[Reproduction and verification](artifacts/reproduction-and-verification.md)
is the sole supporting artifact.

## Bubble-up to Project 08 and consumers

This supplies a tested answer to #9 for the native and public paths
and their delivered artifacts. The regression is a local candidate.
Project 03 Arc04 can retain its existing nested/zero-field and local
type ownership acceptance. Arc06 continues to own cross-module ADT
interfaces. P07 and Project 09 can rely on the pinned same-module
typed field result when authoring code with an inline exported type.
The other ADT feature acceptance records keep their original scope.
