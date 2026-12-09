# S02 correction01 followup02 — optional published import metadata

Written clarification within correction1/5; all previously issued prompt and
followup bytes remain unchanged. No new candidate reset or external authority.

R5 must not turn deno.json into an undeclared mandatory provider file. The
binding descriptor/registry exports/verified assets and compiled graph define
the package adapter. Current published_imports unconditionally reads that
filename, but a normal published compiled graph can require no additional map.

When the verified manifest has no deno.json, use no additional imports (an
explicit empty map is fine) with no ambient config fallback. If the manifest
declares that file, missing/corrupt bytes still fail native inventory; this
clarification does not excuse a missing declared file. Ignore publisher
permissions/tasks/workspace and consumer config as already required.

Add a mapless compiled/qualified-import fixture, the verified relative-alias
positive and escaping/out-of-inventory negative from R5. Native Deno continues
to resolve the actual graph and consumer-owned lock. CC acknowledged this
interpretation before implementation; actual tests/reproduction are pending.
