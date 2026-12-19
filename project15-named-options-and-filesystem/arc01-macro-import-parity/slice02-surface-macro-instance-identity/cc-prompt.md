# CC assignment — module-owned surface macro registrations

Duncan authorized the bounded Arc01 implementation in Autonomous
Mode. Luna 6 High CC, independent Sol 6.1 High CDC. Source task branch
codex/named-options-fs, .worktrees/named-options-fs. Initial intended
base is accepted S01 source 26d9863974cbff9b4b46657039aac437018636c6;
root confirms current actual base and grants exclusive source/build
lease before dispatch. Root owns Git mutations/planning. Read project,
arc, slice plan, ledger, and the S01 closing and independent review.
Read source AGENTS, relevant complete Lykn skill/guide09 and macro
guide00 plus Rust and JS/Deno guidelines as applicable, and record
actual intake. No Python, new dependencies, source edits elsewhere,
or general macro-runtime redesign.

## Exact contract and design shape

Unpack S01 CC receipt independently. In the witness
cc-receipts/probes/surface-collision.lykn, two modules each register
greet via an existing DD-52 surface-macros companion. Native S01
reports greet not exported by the second, while public prints
Hello, A followed by Other, B. Native env.rs loader uses a single
global macroEnv map and reports only newly added keys. Even the
S01 corrected original-name dispatch could select a later overwriting
registration. This is module-owned compile-time identity.

Inspect existing expander/mod.rs CompiledMacro/MacroEnv,
pass0.rs/cache.rs/pass1.rs/pass2.rs, deno.rs and env.rs evaluator
protocol, public macro-imports-deno.js/expander-core.js registration
and packages/testing/macros.js, actual surface fixture callers and
tests. Census current uses of macroEnv.get/has/set and multiple
surface directives. Resolve implementation identity from a module
instance associated with the existing canonical path cache, not
a caller alias, registration spelling alone, or a lossy path string.
Suggested native shape: allocate a private per-subprocess surface
module ID once per loaded module with any surface directives;
Deno evaluator owns a map of module ID → registration map and
passes that module's map into each existing companion loader.
Protocol load identifies the module and returns newly registered
names; protocol eval identifies the original module ID and original
registered name. Store the surface identity in an explicit typed
implementation variant alongside ordinary compiled Lykn JS body.
Remove string-prefix dispatch if practical. Preserve ordinary macro
body and source scope, original names, module cache lifetime and
associated runtime imports. If the necessary internal Rust surface
changes a public exposed struct/type, account for exact consumers
and carry API impact explicitly. Use existing helpers; avoid extra
global registries and unsafe name concatenation.

Public currently saves/restores a shared macroEnv around each module.
Companion functions are gathered by explicit registration and aliased
as function objects. Verify both same-name modules and a companion
callback that accesses its own registered helper via macroEnv.get
after caller imports. If the shared map is captured incorrectly,
use an owned module registration map/closure at the existing loader
boundary, keeping applicable imported/private declarations, same-module
directives, and final export membership consistent. Avoid changes if
actual public closure/registration behavior already proves the contract.
Do not expand into a general compile-time macro function/module
interpreter. Preserve legacy existing uses and browser filesystem
import rejection; unsupported imported compile-time helper calls
remain separate design questions for Arc03.

## Discriminating tests and gates

Freeze expected outputs from exact initial witness. Reproduce original
Hello A/Other B under both native and public, reverse import order,
different source modules under the same physical directory if feasible,
same-module multiple surface directives and cache hit aliases in their
actual supported paths, ordinary macro names with same spelling, and
module-local helper closure if supported by existing companion API.
A failure/second compilation must not leak a module's registration.
Distinguish native per-expansion cache and public persistent cache,
including same module through relative/file URL as applicable.
Exercise the existing staged/installed @lykn/testing registered
operations and aliased calls, original S01 privacy/legacy/explicit
export/ordinary member behavior and browser unavailable boundary.
Compare real checked/stripped/native and public outputs; preserve
package and embedded transport. Keep raw failed tests and setup
attempts before correcting; record exact runtime oracles and actual
permissions, native/JS validators and all command exit receipts.
Run applicable targeted tests, full make check, cited path, actual
DD37 cap and meaningful staged/cold delivery checks. Never weaken
tests, use observed output as oracle or modify emitted JS manually.
Read and account for current Book source guidance; private protocol
change does not introduce public syntax.

CC owns touched paths and local evidence only; root owns explicit
named commit. Return exact source path/hash inventory, proposed-done
SI row walk, evidence packet with verified extraction and concise
closing-report. If broader module-closure or helper composition
requires a new explicit design, retain exact witness rather than
hiding it in this repair.
