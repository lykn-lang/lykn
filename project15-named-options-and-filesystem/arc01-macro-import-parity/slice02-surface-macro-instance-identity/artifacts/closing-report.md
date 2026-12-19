# S02 CC candidate handoff

Source base `26d9863974cbff9b4b46657039aac437018636c6` on
`codex/named-options-fs` in `lang/.worktrees/named-options-fs`.
Root owns Git and planning disposition. The candidate is proposed-done
pending independent CDC. [Source hashes](source-sha256.txt) include
untracked fixtures. [Receipt archive](cc-receipts.tar.gz) SHA-256
`60f01c9225b6d11e34ddb0f53db15e555772f15ae0cc3db39a2695226a91af82`.
Extraction and comparison of the source patch and hash inventory passed.
The archive includes original and reverse S01 probes, emitted code,
full gate logs and failed attempts. Scratch paths need relocation on replay.

## Implementation and API

The native evaluator owns a map for each subprocess-scoped numeric module
handle. A module reuses its handle across surface directives. Cached
compiled macros retain the handle and original name. Surface callbacks
capture their own map, including local and imported compiled functions
bound through the existing macro factory. The public loader likewise
passes an owned map to each companion and retains it through closures.
Same-directory modules receive separate handles. There is no global-name
fallback for missing handles or registrations.

The publicly exposed Rust `CompiledMacro.js_body` field was replaced by
`implementation: MacroImplementation`, with `Lykn` and `Surface`
variants and an opaque `SurfaceModuleId`. All in-repository constructors
and consumers were updated. This is a Rust API source compatibility
change for external code constructing or reading that struct. The Lykn
syntax and ordinary macro evaluation contract are unchanged.

The exact touched source paths and hashes appear in the inventory.
The Rust changes are confined to expander mod, cache, deno, env, pass0,
pass1 and pass2. Native integration tests, public integration tests,
the canonical and embedded macro loader, and the new
`test/regression/surface-macros/instance-identity/` fixtures complete
the change. No guide or Book syntax change is needed for private
implementation identity. The existing explicit import/export guidance
and Arc04 Book census remain applicable.

## Intake and scope

Read source AGENTS, Lykn skill, guide09, guide00 macro/module sections,
Rust/JS/Deno and testing guidance, the S01 closing and CDC review, and
the S02 plans and ledger. Inspected native expander, cache, protocol,
public loader/registration and testing companion. The existing
`packages/testing/macros.js` registers operations with `set` and does
not use `get` for callbacks. The discriminating companion fixture
explicitly looks up its own helper. The public loader previously passed
a shared map subsequently restored to the caller, which made that
callback fail. Native previously tracked only globally newly added names.
The private protocol changes preserve existing host permissions and do
not implement a general macro interpreter.

## Attempts and gates

- Before implementation the accepted S01 witness failed native
  compilation with `macro 'greet' not exported by ./surface-b/mod.lykn`.
  The new native collision tests failed 0/2 for the same reason.
  Public baseline passed 3/4 and failed the callback lookup with
  `macroEnv.get(...) is not a function`.
- An intermediate public retry used stale built artifacts and a
  repeated expansion without resetting the caller macro environment.
  It failed. The test now resets the caller environment while retaining
  the module cache, and `make fresh-artifacts` refreshed the compiler.
  The fresh public test passed 6/6.
- Native macro integration passed 15/15, and the direct protocol test
  passed 1/1. It checks unknown handle, unknown name and successful
  lookup after both errors.
- The first direct public cached-only replay failed before compilation
  with `npm package not found in cache: "esbuild"` because the changed
  XDG root selected a different Deno cache. An owned copy of the
  existing cache fixed the setup. The empty output from that failed
  compilation was run once and exited 0, which is not a valid result.
- Exact S01 forward and reversed imports compiled and executed on
  native and public. Both printed `Hello, A` then `Other, B`.
  Native checked and stripped variants passed. A separate same-directory
  program printed the same lines and `1 1 41 42` for native checked,
  native stripped and public. It covers separate counters and access to
  local and imported compiled bindings. Tests also cover same-module
  directive replacement and cached callbacks.
- Relative/file-URL aliases reuse the native cached instance and print
  `Hello, A` and `Hello, C`. Public rejects the duplicate module path
  in one expansion, as before. Public persistent cache across expansions
  is tested independently with caller reset.
- `make check` exited 0. Rust suites and individual denominators are in
  the full log. JS/Lykn passed 1809 with 117 steps; documentation passed
  491. Cargo was offline. The existing canonical gate can perform its
  own dependency/registry checks, so this is not a network-free claim.
- `make check-cited-paths` exited 0 with 64 documents and 601 historical
  citations. This validates committed HEAD citations, not the uncommitted
  patch.
- `make bundle-size-check` exited 0, gzip 84960 bytes against the
  92160-byte cap, historical baseline 27630. Existing astring
  export-condition warnings remain.
- `make build-dist` exited 0 and staged five packages. A real staged
  testing package alias compiled and ran through both compilers,
  printing `staged testing passed`. The source, embedded, staged and
  cold materialized loader all hash to
  `bedb1f8691eb2515bb8876b9f24d07c21aab4be6478037446c6cca9a66a401aa`.
  The existing native legacy filesystem probe and runnable alias
  example also passed. Browser file-backed import failed with the
  expected unsupported-boundary diagnostic.

## Proposed row disposition

- SI-01 — Original collision, reverse order and same-directory
  distinct instances pass native/public source and runtime checks.
- SI-02 — Same-module directives, overwrite, captured helper,
  local/imported compiled bindings, cache reuse, failed lookup recovery,
  native protocol errors and staged testing all pass. Native and public
  retain their different cache lifetimes and duplicate-path policies.
- SI-03 — Targeted tests, canonical checks, cited paths, bundle cap,
  staging and cold extraction pass. No new user syntax or runtime
  permission is introduced. Independent CDC replay and root acceptance
  remain outstanding.

No release integration, publication, FS library implementation or
general compile-time helper interpreter was attempted.
