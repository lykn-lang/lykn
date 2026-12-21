# L1 independent CDC retrospective

2026-12-21. Scope: the private compiler/Book pair accepted in `cdc-verification.md`; no claim about later parametric construction or public release.

## What helped

The explicit declaration-only stage gave the slice a defensible safety boundary. Alias, namespace, dynamic-member and export probes test that boundary with otherwise valid schemas; malformed declaration-only examples separately test the resolver. Keeping these populations separate prevented a broad module rejection from masquerading as correct binder, arity or recursion analysis.

Inspecting the real retained owner graphs was essential. Empty emitted JS can prove erasure but cannot prove that a field refers to the correct declaration or parameter slot. The Public graph assertions and strengthened native graph test distinguish a nearest binder from a visible monomorphic owner, ordered slots from name matching, and full alpha-renaming from binder-only renaming. The Book's shadow puzzle provides a useful teaching example and a discriminating implementation control.

The baseline census identified syntax roles rather than counting raw spellings alone. The apparent non-atom type candidate in a macro fixture is object-property data. Native macro and shadow controls also protect ordinary programs from an overbroad generic-candidate scan. These controls stayed in the final corpus alongside intentionally unsupported nested declarations.

The paired Book was reviewed as an executable lesson and an actual rendered artifact. It supplies concrete values for runtime examples and separate complete schemas for relationships, explicitly states the stage limit, and explains the wrong-arity repair. Replaying the skipped negative closes a gap that a green fence-only gate would leave.

## Friction and corrections

Browser size was a real integration constraint: L0 left little room and the final unchanged measurement passes by 16 bytes. Reviewing shared owner/builtin predicates offered a tightly scoped opportunity to avoid duplicated validation and inconsistent builtin sets. The result passes the existing budget; it supplies virtually no room for the next feature. Future work should measure this early and preserve the same measurement rather than reinterpret a near miss.

Early shared-process Public probing encountered persistent macro state. Those observations were preserved but excluded from the accepted baseline; final Public compilation uses fresh real processes. This is a concrete reason to isolate compiler invocations when studying source-stage behavior.

An independent verifier needed a correction for native empty-case diagnostic staging: native rejects before the new owner-resolution category, with its existing precise constructor-count error. The corrected assertion checks that reason explicitly and preserves raw observations. A verifier should discriminate the failure that matters without imposing accidental prose parity between separate maintained compiler paths.

Native and Public unsupported nested/macro diagnostics still have different stage wording. The final record states the actual distinction and does not claim universal message/span parity. Public no-location behavior likewise remains explicit. This honesty is preferable to turning an acceptance table into a stronger contract than the real APIs provide.

## Recommendations carried forward

1. Keep identity-bearing graph assertions beside erasure and runtime checks as L2 grows. Add real imported-owner identity only when its owning stage is authorized.
2. Preserve fresh output paths and inspect actual declaration sidecars. Empty generic JS alone cannot rule out stray or invalid `.d.ts` bodies.
3. Carry the alias/dynamic/export/macro/shadow controls into the next stage so new construction support does not silently widen source ownership or bypass checks in stripped mode.
4. Treat the 16-byte browser margin as an immediate planning constraint. Any reduction should retain real behavior and the established size recipe.
5. Keep canonical gate execution and independent verification separately attributed, with pin/hash checks before evidence reuse. The unchanged Public component made reuse sound here; a mutable component would require another run.

There is no evidence here for elapsed-time or productivity improvement claims. The independent pass found no remaining blocker in the authorized private L1 scope and requests no further Book edit. No methodology change is required to accept this slice; the recommendations above belong to subsequent scoped work.
