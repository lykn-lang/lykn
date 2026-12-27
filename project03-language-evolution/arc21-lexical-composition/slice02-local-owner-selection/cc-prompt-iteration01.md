# LC-02 · Local implementation assignment

[Plan](slice-plan.md) · [Ledger](ledger.md) · [Reviewed rule](artifacts/owner-review.md)
· [Shared controls](../../../project21-functional-composition/arc02-generalised-composition/slice02-three-family-selection/artifacts/comparison.md)

2026-12-26. Duncan approved `:implements ((>>= and-then))`, signature
inference of the one changing slot and automatic derivation of `>=>`.
The initial assignment produced review evidence. This starts implementation.
Sol 6.1 High CDC directs Luna 6 High CC and verifies independently. Work
only in lang/.worktrees/p21-a02-composition on codex/p21-a02-composition
from d0ef1e3d. The native and Public engines have independent checkers
and disjoint product files. CDC may use a second Luna 6 High CC for the
other engine to keep each context focused, with one common contract.
Coordinate builds. Native CC owns Rust, Public CC owns packages/lang
and JS tests. Lead coordinates generated mirrors and integrated checks.
Keep five correction passes after first complete handoff.

All new research, fixtures with logic, evidence comparison, harnesses,
generated probes and validators must be written in Lykn. No Python
execution permitted. No Ruby, Fennel, handwritten JS research helpers,
Node, or new dependencies. Only direct CLI commands and simple file
lifecycle in shell. Product code and permanent product tests use their
repository languages. Read AGENTS.md, lykn skill and relevant guides,
Rust or JS/Deno guidance. Preserve sources, failed conditions, commands,
results and restrictions. Never bypass a gate. No Git writes by CC or
CDC. All generated scratch under ignored target. Lead owns Git, scope,
integration and planning. No release promotion or external effects.

Implement the reviewed local proof, declaration validation and lexical
lowering in both compilers. Preserve normal generic body checks and
binding identity. Use the existing signature checker and lexical
infrastructure. Reject unproved shapes. Lower to ordinary direct calls
and captured unary closures, no runtime registry. Preserve left-to-right
stage evaluation once, early returns, correct shadowing and untouched
shifts. Never turn failed selected calls into arithmetic. Prevent a
local with the implementation spelling from redirecting a selected call.

For this local profile, treat the exact operator-only lexical import
from `@lykn/fp` as compiler-provided, erased before runtime resolution.
An import map must never be able to substitute a runtime function.
Support selective imports and aliases. `>>>` is ordinary forward
composition in the same opt-in. Keep other providers ordinary. No
imported ADT evidence, package publication or new module format.
Coordinate with CDC on mixed forms and refusals. Keep the browser
budget at 122,880 gzip bytes under pinned Deno. Measure early.

Use the paired GC-02 tests. Preserve the original CORD controls.
Address any order divergence that blocks composition without a broad
change to invalidation. Document limits outside the accepted scope.
CDC replays independently and supplies verification and retrospective.
Do not claim acceptance for a passing staged example alone.
