# S12 implementation assignment

2026-12-17. Follow the [plan](slice-plan.md), [ledger](ledger.md),
[approved transition](../slice11-local-qualified-nominal-activation/artifacts/legacy-to-v1-transition-proposal.md),
[D11 evidence](../slice11-local-qualified-nominal-activation/artifacts/d11-export-provenance-verification.md),
and S01 Runtime ABI and Source forms sections. Read the assigned
source/Book AGENTS, relevant Rust or JavaScript/Deno skill and tests,
the Lykn skill and applicable guides under `docs/guides`. Record exact
reading and scope. No Python execution or authoring for any purpose.
Use native shell and real project tools. Author research helpers in
Lykn. Use real compilers, tests, ESM consumers and package artifacts.
Product worktree mutations have one writer at a time. Use scratch
real archives for disjoint parallel legs. No release or remote changes.

## Native compiler, runtime and declaration ownership

On source baseline `972b49f2`, trace existing expanded Source
`validate_exports_declarations` and `classify_exports`, then reuse
`LocalTypes`, the D11 lexical root-bind evidence and its scope
analysis. Represent one structured declared-type export request
separately from bare value items. Top-level strict Source only.
Keep legitimate raw kernel exports and legacy strict/bare exports.
Missing/imported/nested owners, invalid shapes, duplicate requests
and duplicate emitted names fail before the writer. An exact real
local type may be requested before its declaration or after real
macro expansion. Treat inline type exports as their existing lane.
Mixed case detection uses D11 binding provenance, so a genuinely
independent ordinary binding still wins as it did before. Namespace
and compiler ABI names must pass real physical-name collision checks.

Pass the resolved selection from analyzed unit to existing
`emit_active_local_type` and the native DTS emitter. Explicit
selection activates that owner without a qualifying use. Existing
private request-based activation stays intact. Emit one namespace,
one token and the exact same case identities as actual kernel ESM
bindings for both assertion modes. Reuse runtime normalization,
protected hosts and descriptor builders. A safe emission shape is
to export aliases of existing resolved namespace, token, and own
case bindings rather than rematerializing values or using source
spellings to guess owner relationships. Publish no new binding for
the untouched private lane. Keep late qualifier/TDZ reads and
existing semantic guards. The DTS emitter binds public type/value
under the same normalized name, with versioned token and each case's
exact readonly tag, unique-symbol brand and writable field record.
Repair the genuinely phantom ordinary named-case overload through
D11 provenance. Keep checked guards, legacy DTS, and resolved field
types. Test owner-equals-case and case identity precisely.

## Public and browser compiler ownership

Extend classifier structural export-item parsing and the real
Pass 2 top-level output path. Resolve the request through the existing
sealed module owner facts and exact source export occurrences in
`surface-type-context.js`. Avoid a second expansion. Reuse
`recordEmission` and the same actual declaration replacement predicate
for v1 and existing qualified private uses, keeping inline owners
separate. Build actual namespace/token/case kernel exports in the
real writer, with existing generated names and capture defenses.
Preserve earlier request inspection, lax or fragment behavior,
binding provenance, internal marked `get` reads, and script-mode
export checks. Keep all changed embedded mirrors byte-identical.
Browser compile-to-ESM is a supported producer route.

## Bounded runtime declaration staging ownership

Read current source `dist.rs` at the exact baseline. `stage_runtime`
uses a current owned JS inventory and revalidates sources before
staging. Pair *current compiler-owned* Lykn outputs with the fresh
compiler declaration emitted for that same relative output.
Never resurrect a stale declaration left in build after source
removal or JS replacement, or declare outputs from nested members.
Keep deliberate no-declaration, JS-only and plugin/source asset behavior
where present. Leave inference stubs for genuine JS-only files under
their existing rules. Do not overwrite an already admitted companion.
Use the existing literal files validation, current outputs and metadata
projection. Inspect whether adjacent declarations resolve for npm and
Deno without changing export conditions or registry policies. Keep
macro-module changes outside this runtime repair unless independently
required to preserve pre-existing behavior.

Use existing publishing harness and real `lykn build`, `lykn dist` and
Deno. Installed npm payload is restricted to actual generated
literal `files` plus the manifest. Verify package root and explicit
subpath, genuine positive and separate negative DTS consumers, JS-only
inference and types after replacing a source or toggling generation.
No registry or publish action.

## Paired Book and combined acceptance

Edit the existing Module Design and CLI staging sections on the
private Book branch. Teach standalone `(exports (type Outcome))`
producer and actual JS import, nominal TypeScript type/value and
how staged declarations arrive. Include an executable local example
and a tested multi-file consumer. Explain owner/case polarity and
existing flat/inline behavior. Keep Chapter 10 default activation
work with S11. Verify current Book tooling, fences and renders using
the exact candidate and preserve baseline failures honestly.

Sol independently reviews exact patches and reruns representative
full-route checks: native checked/stripped, Public/browser, writer
of native kernel JSON, cold embedded, direct and staged TS/ESM,
canonical `make check` and the unchanged browser size gate. Product
commits have explicit owned paths and both coauthor trailers. Scope
gaps, failures and promotion status go to the ledger.
