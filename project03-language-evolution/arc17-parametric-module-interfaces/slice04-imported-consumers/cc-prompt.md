# IC-01 and IC-02 · resolved consumer from source

Read the [plan](slice-plan.md) and its three upstream records. Work
privately from 86eccc36. Communicate a concise API proposal first,
then implement incrementally, sharing a real Surface example with
the other compiler. No edits to planning, guides or Book. Preserve
focused tests and logs under target/m1/s04/native or public.
Do not run shared full gates. Report exact tests, changes, limitations
and unresolved cases. CC proposes. Independent CDC verifies in cdc/.

Native CC owns the Rust library, CLI and native tests. Use a dedicated
opt-in local route for check and compile. Reuse S03 for a reproducible
source-to-staged-products path and compare actual installed files.
Do not require hand-written wire data, make arbitrary writes or guess
assertion modes. Respect the actual consumer output location. Use the
existing v1 loader where appropriate. Leave browser bundling to the lead.

Public CC owns packages/lang JS, its embedded equivalents and JS tests.
Provide a separate synchronous packages/lang/modules.js compile entry.
Keep new heavy logic unreachable from ordinary roots. Use the S03 host
unit and product input shapes and strict checked mode. Offer a safe way
to get actual products from producer source. Reject stale products,
invalid edges, option keys, unsupported modes, typed interop and graph-only
authority. Leave manifests, packages/browser, ordinary selection errors,
classic build and packaging to the lead. Report the anticipated base cost.

Both routes use strict surface source with explicit named imports and
real literal edges. Use the verified dependency graph. Include unused
imports. No reinterpreting a failed v2 read as v1. Do not evaluate
modules for evidence. Cover current module identity, normalized boundary
names and exact locals, shadowing, duplicate paths, installations,
private field references, multiple type arguments, checked and stripped
where supported, mixed ABIs, runtime and wrong-use controls. Preserve
the accepted local, untyped and exact v1 routes. No weakening to any or
nominal-only checks. Never infer applied arguments from a token alone.
Keep unimplemented behavior explicit. Coordinate additional corrections
via the lead after proposal.

Use Lykn for all authored helpers, scripts, orchestration, validators,
evidence processing, JSON and command construction. No Python execution
is permitted. No Ruby, Fennel, hand-written JavaScript tooling or other
substitute. Use shell only for direct invocations and simple filesystem
lifecycle. Ordinary product code and tests keep their existing languages.
Observe AGENTS.md, the collaboration framework and relevant guides.
Keep failed attempts. No Git writes, network, licence changes, Node,
npm or new dependencies by delegated contributors.
