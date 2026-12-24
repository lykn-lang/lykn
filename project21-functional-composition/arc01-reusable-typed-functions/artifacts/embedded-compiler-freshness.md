# A rebuilt CLI can reuse an older compiler

[Arc01](../arc-plan.md) · [S02](../slice02-stored-function-signatures/slice-plan.md)

Open tooling finding from the S02 development build on f388e149.
Treat compiler delivery separately from callback semantics and the browser
size refactor. The CLI runs the embedded Deno compiler for macros. This
does not mean every native operation uses the cache.

## Reproduction

The first S02 make check reached the cold-cache M6 test and failed on
a stale tracked copy. The library embeds its own tree under
crates/lykn-lang/embedded/packages/lang so the published crate can stand
alone. Updating packages/lang alone left the former copy unchanged.
Copying expander-core.js verbatim and rebuilding fixed M6. Both trees
then contained the same 47 tracked files. M6 directly checks a subset.

I saved the release-mode binaries on either side of that copy. Both
report lykn 0.6.0. SHA-256 for the older binary is
`42a6eecb7a516f326e9b9982039a295e4d98a63342edf3e597395ed869a02bac`
and for the newer binary is
`019cb39975a796ed741ab1f3385846b51640ecf9ba0cbe9506208b88ced811af`.

Use a standalone directory with both binaries and this probe.lykn.

```lykn
(macro delivery-twice (x) `(+ ,x ,x))
(console:log (JSON:stringify (delivery-twice 21)))
```

Use two initially empty disposable absolute cache roots and preserve
the installed Deno cache separately. With Deno 2.9.6 I ran these in order.

```sh
XDG_CACHE_HOME="$PWD/shared" ./older compile probe.lykn -o older.js
XDG_CACHE_HOME="$PWD/shared" ./newer compile probe.lykn -o warm.js
XDG_CACHE_HOME="$PWD/fresh" ./newer compile probe.lykn -o fresh.js
```

Read expander-core.js under lykn/embedded/0.6.0-compiler-split/packages/lang
in the indicated cache after each call.

| Run | SHA-256 of extracted expander-core.js |
| --- | --- |
| Older, shared cold | df4a3d5919656c729ec4445c5221a9fe1fbd1514ffa3a17120da636f76cab12c |
| Newer, shared warm | df4a3d5919656c729ec4445c5221a9fe1fbd1514ffa3a17120da636f76cab12c |
| Newer, fresh | 86a8ddf4e48855f10af8a0a19de8d1920e5a41e964cc9e97efb5d5af324f018b |

Only that file differed between the extracted trees. The fresh copy
matches the new compiler. Both newer compilations produced identical JS
(`bdeec6a9d6b92c8564dc8d4a4de96ad75442b27143b3f9442d4bdd356a18531d`).
Running warm.js printed 42. This proves stale input without asserting a
different runtime result for this macro.

## Recommended engineering work

1. Give packages/lang sole authoring authority. Generate the crate copy
   explicitly and deterministically. Compare the complete relative path
   set and contents early in Make, direct workspace Cargo builds and CI.
   Report differing, added and missing paths concisely, with a refresh
   command. Never modify tracked sources from a build script. Keep the
   published crate self-contained and test it outside the workspace.
2. In crates/lykn-lang/src/expander/embedded.rs, current readiness tests
   the version sentinel, deno.json and deno.lock. The lock serializes
   extraction but cannot distinguish compiler builds. Include a stable
   digest of the entire ordered payload (framed relative names and bytes)
   in the cache directory identity. Ensure a change including an addition
   or removal triggers Cargo rebuild. Keep extraction locking and completion
   marking, check missing or damaged files, and avoid deleting a different
   running compiler's directory. Scope cleanup separately.
3. Exercise A → B → A with the same version and metadata, parallel A/B,
   cold and warm use, incomplete caches, and standalone package delivery.
   Compare all materialized files and exercise a macro sensitive to an
   actual compiler change. Measure warm-start overhead.
4. For local development, prefer the worktree bin/lykn refreshed by
   make fresh-artifacts. Show build and payload identity in diagnostic
   output so an old installed CLI is easy to identify. Until cache identity
   lands, use an isolated XDG_CACHE_HOME per build for macro validation.
   Avoid deleting shared caches.

The generation, cache redesign and diagnostic changes are proposals.
No cache change is included in S02a.
