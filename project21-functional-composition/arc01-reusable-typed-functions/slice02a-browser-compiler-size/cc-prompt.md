# CC — focused browser compiler-size refactor

Resume the same Luna 6 High CC under Sol 6.1 High CDC for **S02a only**. Lead full
functional gate is green (2,449 Rust tests, 1,972 suite tests with 121 steps,
501 docs including M6).
Source remains `/Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks`,
`codex/p21-a01-callbacks`, HEAD `f388e149` plus frozen functional changes. Preserve
them all. Input identities: `target/p21-lead/packaged.sha256` and lead's saved
patch/example; no writes in target/p21-lead. See the [functional receipt](../artifacts/s02-functional.md)
at planning commit `52407ff5`. S02 and ST-04 remain OPEN.

Required-full: this prompt, slice plan/ledger and `../artifacts/size-options.md`.
Reuse loaded AGENTS / framework 3.2 / JS / testing contracts and S02 common authority
and tooling restrictions, reloading anything no longer reliable. Required source
sections: current `copyFactEnv`, finite/unproved markers, arm metadata users and
typed binding validation/registration in expander-core.js; complete changed
functions/callers and applicable existing tests. Conditional before classifier
edits: full `literalizeDiscardAliasKeys` and Fn/genfn preparation plus associated
formal/discard/generator tests. Give a concise source-cited readback/current
hash acknowledgment in `artifacts/cc-execution.md`, then proceed.

## Binding scope and recipe

Allowed product files: `packages/lang/expander-core.js`,
`packages/lang/classifier.js`, their exact mirrors under
`crates/lykn-lang/embedded/packages/lang/`, and directly related existing tests
in test/forms or test/expander (name touched tests in return). No other compiler
module without lead review. No Rust semantics, lesson or S02b/local propagation
work. No API/entrypoint/runtime/dependency/config/metric/cap changes.

1. Share duplicate finite/unproved marker operations and the three metadata
   copies. A private generic marker operation taking the store/env/name/presence
   and a single copy loop are recommended. Retain separate WeakMaps/Sets,
   nonempty/absent semantics, independent Set copies and exact shadow/install
   behavior. Preserve callback effects and invalidation; no broader inference.
2. Share proven fixed-signature preparation/registration and typed-binding checks
   only where already equivalent. Keep fresh generic instantiation, abrupt vs
   normal result, annotation provenance, and two-origin error diagnostics intact.
   No blind shortening of useful messages to save bytes.
3. If needed, remove/factor redundant child default/rest/spread descent in
   `literalizeDiscardAliasKeys`: the existing root cases already perform the
   same recursion. Preserve object-only alias key normalization, computed keys,
   initializer tails, source metadata and errors. Fn/genfn preparation is a
   further allowed fallback; preserve parameter owner-request order, yields,
   capture, tail-try and return differences. No general expansion rewrite.

Do one coherent change at a time, inspect it and test it before the next. Keep
only readable, behavior-preserving reductions; a size decrease is not semantic
proof. Do not rewrite unrelated code or move ordinary checking to an optional
module. Private helper mechanics are yours; report alternatives with evidence.

## Measurement, tests and cache discipline

Functional input: 847,332 raw / 391,240 minified / 115,097 gzip bytes. Hard cap
114,688 bytes (need at least 409 bytes from this input). Historical DD-37 reference
27,906 and S01 current 114,627
are separate identities. After each isolated change run the unchanged command:

```text
PATH="/private/tmp/lykn-a14-s03-restart.vAXSkAAR:$PATH" make bundle-size-check
```

Record raw/min/gzip, exit/warnings and comparison with both predecessor and full
functional input. Do not alter measurement scripts/tools/config, cap or bytes by
obfuscation, precompression, dependency hiding, feature removal or output loss.
Stop for lead review if coherent allowed reductions cannot meet the cap.

Mechanically cp each edited raw compiler file to its tracked embedded mirror
and cmp before tests/build; mirrors must have no independent semantic edit.
CC may run `bin/lykn build` for staged packages. Native macro-sensitive results
need a CLI containing the matching embedded payload, coordinated with lead,
and a **fresh absolute XDG_CACHE_HOME per changed payload**, preserving normal
DENO_DIR `/Users/oubiwann/Library/Caches/deno`. Verify extracted/source cmp after
execution. Version 0.6.0 cache reuse has a [separately confirmed defect](../artifacts/embedded-compiler-freshness.md); do not fix
cache code here or accept stale-cache results. No bin replacement by CC.

Reuse tests first: parametric-callables, higher-order-calls, contextual-callback-throw
and parametric-type-construction/callable suites for metadata changes. If
classifier touched, include relevant discard-bindings/remaining-discard-bindings,
ordinary/generator-formal-boundaries, generator, async-formal and source-formal
origin controls. Existing exact positives/negatives, 80 scope and 120 core inputs
are unchanged oracles; no new route harness/validator. Compare emitted output,
diagnostic text/locations, throws/effect order, aliases/captures and scope state.
Lead owns broader replays, final full check, committed citations and pinned size;
CDC independently verifies. Do not run make check/clean. Freeze and report once
focused checks and cap pass; do not expand simply because bytes remain.

All newly authored helper/script/orchestration/validator/evidence/JSON/command
logic must be Lykn. No Python execution/parity exception, Ruby, Fennel,
handwritten JavaScript/Node tooling or shell logic. Product JS tests/compiler
edits are allowed. Native CLI/shell is direct invocation/simple filesystem
lifecycle only. No Git mutation, remote action, Book or other-slice edits.

Return changed paths and input/output identities, isolated comparisons, actual
test counts/errors/warnings, any unrun checks and per-BS-row proposed dispositions
in this slice's `artifacts/cc-execution.md`. Preserve failures and five-cycle
correction limit. Scratch target/p21-cc/s02a; CDC owns target/p21-cdc/s02a.
Stop at S02a proposed-done or concrete blocker; no S02b or promotion.
