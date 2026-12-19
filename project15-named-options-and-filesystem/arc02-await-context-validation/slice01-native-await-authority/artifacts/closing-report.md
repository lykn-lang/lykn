# Native await validation candidate

CC proposes NA-01 through NA-03 done, pending independent CDC. Source base
`ee3ee6e42f984605b121e0e45bed2694ef76b463` on
`codex/named-options-fs` in `lang/.worktrees/named-options-fs`. Root owns
source commits and planning disposition. Public Source/browser validation
remains Arc02 S02.

## Evidence

[Source SHA-256 inventory](source-sha256.txt) includes all 11 changed or
new paths. Every hash was checked after the final gate. The
[receipt archive](cc-receipts.tar.gz) has SHA-256
`b523e2f80a9ea2559ab3cc64ea3c9af4f9a08e76b3ccefcab5779469fba3859d`.
It retains full failed and successful gate logs, targeted tests, original
tool records, baseline replay, source and emitted JavaScript probes,
workspace logs and tool versions. See its provenance note. Scratch paths
refer to the original execution environment.

Rust 1.97.0, Cargo 1.97.0, Deno 2.9.6 and Lykn 0.6.0 were used.
`make check` passed on attempt 8 with the local loopback access required
by an existing plugin test. It included 1,809 JS/Lykn tests across 117
steps and 491 documentation tests. Rust tests, lint, release build,
format, source and citation checks also passed. The log contains individual
Rust test denominators. The environment was
`XDG_CACHE_HOME=/tmp/lykn-s02-base/xdg-cold DENO_NO_PROMPT=1 DENO_NO_UPDATE_CHECK=1`.
`make bundle-size-check` passed with the default Deno cache and 84,960
gzip bytes against the 90 KiB budget. Its log retains esbuild warnings.
Fresh XDG materialization ran the macro-alias example and matched the
embedded macro-import mirror byte for byte. The new example printed 42.

## Implementation

The shared native validation group runs after the existing groups on
expanded, resolved forms, before emission or assertion stripping.
A private role walk uses the existing callable and class regions,
binding-default projections, object property roles and resolved heads.
Module and async bodies allow suspension. Synchronous bodies, formal
initializers and class field initializers reject it. Nested callables
establish their own context. Contract groups use the first selected
predicate, and generators have no postcondition. Unknown kernel escapes
remain the classifier's responsibility. Raw Rust kernel writer APIs
remain unchanged. The CLI's lax and .lyk routes share validation.

The matrix exercises 20 negative sources across check, normal compile,
stripped compile, kernel JSON and lax compile. Each failure checks the
diagnostic and preservation of an existing destination. Thirteen
positive cases execute both checked and stripped output in Deno.
Additional checks cover reserved-name priority, admitted kernel escapes,
unsupported class escapes, quoted data and .lyk. The historical
direct-formal-await and shadowed earlier sync-function cases now expect
preparation rejection. Their old runtime observations remain in the
preflight and prior source history. Nested async defaults, static await
keys and directive controls remain. The existing S28 async-expression
and contract suites passed, including scoped-let/try and promise values.
A real workspace rejected invalid build and dist with status 1 and
accepted the async version with status 0.

## Proposed ledger walk

| Row | Disposition | Evidence |
| --- | --- | --- |
| NA-01 | Proposed done | Native matrix, actual CLI routes, macro expansion, workspace build/dist |
| NA-02 | Proposed done | Executed positive controls, nested defaults, static keys, class methods and role selection |
| NA-03 | Proposed done | Historical oracle updates, S28 suites, example and guides, cold mirror, DD37 and full gate |

## Remaining boundaries

Public parity and Book corrections belong to later slices. The typed
async-generator `yield (await ...)` probe exposed a preexisting
synchronous yield-check IIFE on both backends, which Deno rejects.
An ungrouped awaited class base emits `extends await ...` and also
fails parsing. A grouped `seq` base executes. Quoted await data is
not scanned, as required, but the existing native raw quote emission
also produces invalid JS in the sync probe. The archive retains the
actual sources, outputs and failures. These lowering issues remain
separate compiler follow-up work. No code generation was changed here.

The first full gate attempts failed for untracked citation targets,
a Clippy warning, sandbox loopback access, the historical negative
oracle and stale binaries. All attempts remain in the archive.
