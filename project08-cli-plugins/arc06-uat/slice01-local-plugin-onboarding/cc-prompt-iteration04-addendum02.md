# Correction04 addendum02 — actual resolver-child test seam

2026-12-12; active04 remains executed pass3/5. Preserve issued04/addendum01.

CC found, and CDC independently confirmed in immutable5083dad
packages/lang/macro-imports-deno.js265–340, that unprefixed bare macro names
use the existing tier2 project.json lookup. Only jsr/npm/http scheme branches
call resolveSpecifier; a syntactically valid unknown jsr specifier can resolve
before later registry admission. A public unmapped bare name therefore cannot
be presented as resolver-child execution without changing product semantics.

Use the existing native test module to invoke the actual Lykn-compiled resolver
child directly with an unmapped bare specifier and normal config/argv/child-only
JSON request. Assert exit1, clean JSON error, empty stdout and no Uncaught/stack;
label this exactly child-unit proof. Retain separate public/compiler-path
mapped-missing-target and invalid-map clean-error/no-output controls. No product
hook, JS harness, new resolver grammar or public bare-name routing is requested.

Delivered to active CC after source verification, with root informed. The prior
attempt/constraint stays in execution history; there is no budget reset or
additional prerequisite approval/readiness hold.
