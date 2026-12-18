# S12 correction 01 — reject physical export collisions before emission

2026-12-17. Correct the exact recovered Public patch
`56480f300c8683dfebf2db75421051a4fdab0eb73fe865cf6904bf742626d159`
and apply the same native verification to the current implementation.
Scope remains the approved [initial assignment](cc-prompt.md).
Luna 6 High authors the correction and Sol 6.1 High reviews.
Strictly no Python. Each contributor uses their assigned files or
exclusive scratch. Promotion and default private activation remain held.

Real Public and browser consumers fail if an explicit owner request
and a bare export emit the same namespace. A second witness uses the
source identifier `\u005f_lykn_adt_v1_owner_Outcome`, which reaches the
same emitted ECMAScript identity as the generated token. Both actual
module loads reject the duplicate export.

Check actual emitted namespace and ABI identity before emission, using
the existing canonical identifier helpers that decode static Unicode
escapes. Keep exact source binding and owner resolution separate.
Reject duplicate public namespace names within one request or across
root exports. Reject bare bindings or escaped spellings that collide
physically with a versioned name. Preserve independent ordinary exports
and dormant case survivors. Compare contextual `type` item behavior
when a source binding uses that spelling, separately from authentication
of the outer Source `exports` form.

Use the two independently reproduced negative cases with actual Public
and browser Source compilation, plus native check and checked/stripped
compile. Retain the existing ordinary, macro and name-provenance controls.
Keep both JS mirrors byte-identical to their canonical files. Submit a
fresh pinned patch and receipt and rerun focused real tests. The Public
author remains in isolated scratch. No promotion or unrelated work.
