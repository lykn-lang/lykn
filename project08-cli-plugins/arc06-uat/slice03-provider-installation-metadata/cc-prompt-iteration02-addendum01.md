# S03 correction02 dated addendum01 — shipped v2 reference

2026-12-13, BEFORE correction02 readback acceptance/edits. Preserve issued
114-line correction02 unchanged. Fresh F02 is existing source-reference
completeness (S03-08/A06-07), explicitly confirmed by root. No schema/product
choice, new limits or budget reset: sourceused1/5→2/5 after combined readback.
Book remains frozen with complete intake retained.

Current shipped docs/guides/15-lykn-cli.md592–622 has a v2 sample/categories,
but no complete presence/bounds/resource grammar. Full approved contract is
only planning schema-contract221. Add a concise authoritative source-guide
reference alongside that example; book may remain workflow-focused. Fresh
[report F02](../artifacts/initial-batch-composition-review.md) records exact gap.
No new document framework/metadata API or invented unpublished GitHub link.

Read/refine directly against APPROVED schema-contract and actual config.rs75–373,
package_store.rs Descriptor and generator/source/dist ownership. Required guide:

- Distinguish source lykn.plugin and generated descriptor version1/2, unchanged
  catalogue/context/tool-lock1 and ordinary package SemVer. Old hosts fail closed;
  no invented0.6 release floor or public-v2 claim. Publicfixture0.1.0 staysv1.
- Source required version/entrypoints list; assets optional default[] (not null).
  Descriptor required version/package/packageVersion/entrypoints map/assets array.
  Source identity is enclosing package metadata, not nested source plugin fields.
  Retain existing identity/export/regular-file/assets admission; no shape redesign.
- V1 commands MUST be absent, including null/[] invalid. V2 commands omitted/[]
  means fallback; present-null invalid. Up to32 declarations; strict command name
  required1–128 ASCII `[a-z][a-z0-9-]*`, required advertised public executable
  entrypoint, optional nonnull nonblank summary1–160 Unicode scalar values,
  optional nonnull capabilities array0–32 default[]. Unknown fields/kinds, duplicate
  names and normalized requests, malformed UNSELECTED declarations reject.
- Exact read/write `{kind,base:"consumer",path}`, env `{kind,name}`, net
  `{kind,host}` shapes. Path1–4096 UTF8 bytes; one optional './' stripped; clean
  relative slash components, explicit '.' project-directory supported with consent;
  no absolute/drive/backslash/control/empty/traversal/wildcard/comma. Only consumer
  base, no home/env/provider expansion. Existing-target/lexical FS-root refusal
  both installation routes, scoped nonroot symlink allowed, no future-FS guarantee.
- Env1–128 ASCII `[A-Za-z_][A-Za-z0-9_]*`; SDK names LYKN/LYKN_PLUGIN_CONTEXT
  automatic, not extra requests. Net1–259 ASCII current alnum/dot/hyphen host,
  optional ASCII-digit port0–65535; no wildcard/IPv6 extension. Preserve spelling.
  New summary/resource excludes Unicode controls plus061C,200E/F,2028/29,
  202A–E,2066–9; ordinary Unicode paths otherwise supported. State units explicitly.
- Selection: sole declaration infer; multiple require exact --command or uniquely
  filtering --entrypoint; supplied selectors agree. --as only installed alias,
  cannot disambiguate profiles. Bare-export fallback ONLY advertised export with
  no matching declaration; cannot bypass matching consent. Same-export profiles
  share program/tail; no inserted argv, declaration-ID or new context fields.
- Exact repeated --grant acknowledgement for EACH selected request, even if
  --runtime-arg already permits it; no ancestry/case/coverage inference, duplicate/
  extra/unsupported tokens reject. Assets/SDK env automatic. Missing consent add
  AND preview2 before persistent prep/activation. Safe displayed literal tokens.
  Correct current 'A command can run only after...' wording: INSTALLER rule,
  not universal runtime consent protocol. Legacy/manual registrations retain
  consumer-owned runtime policy; Deno permissions enforce actual runtime access.
- These new limits are V2 METADATA ONLY, not new bounds on manual/v1/--as/
  scaffolder names or existing runtime policy. Build validates/emits normal JS/
  assets; dist emits metadata/descriptor. Local source/meta edits require author
  rebuild, no compiled freshness hash. Local/stagedv2 vs actual publicv1 explicit.

Use an organized table/short paragraphs, source examples valid as data; no new
unbound lisp doctest or skip marker. Check guide examples against actual fields/
current help with existing native/public routes; full normal gate/docs run from
main correction supplies current evidence, no extra validator. Include guide as
explicit named source commit path with package.rs repair/tests. No permission
loop or unchanged-guide restart: return brief source-cited acknowledgment of this
approved-doc delta with C02 readback, then proceed once CDC transfers source lease.
