# Lykn-authored macro companion feasibility

Preliminary read-only scratch research during Arc01 implementation.
Pinned release source 44630d6c93f9e0a162894435f075a72b386a495e,
Deno 2.9.6 and existing public compiler cache. No production source
changes or dependency additions.

Scratch macro module `@lykn/option-probe` contains:

- `mod.lykn` — (surface-macros "macros.js")
- `macros.lykn` — one shared typed Lykn function selected(args,index)
  and two surface macro callbacks first-option and second-option
  registered with the existing macroEnv:set facility.
- Existing macro-module metadata and a minimal workspace manifest.

`lykn build` compiled macros.lykn to macros.js. `lykn dist` staged
the original Lykn sources, generated companion and package metadata.
The actual native and public compiled consumer of the staged
mod.lykn printed `41 42`. Its generated body was only
`console.log(41, 42);` (public adds a trailing newline).
The helper and callbacks therefore execute during compilation
and add no runtime code to that witness. The emitted code ran
offline with no runtime permission grants. Source-local (pre-build)
resolution of the generated companion, helper sharing across
separate packages, general schema semantics and FS package contracts
are still open. The probe does not establish a shipping package
or a general first-class named-argument facility.

The attached archive preserves the authored files, exact build/staged
outputs and both emitted consumers without dependency/cache bodies.

Archive SHA-256:
`8ecb0bcea58f3235f8e234b88c2ba22a98238fdddcc112564e38c690878278da`.

## Cross-package shared helper follow-through

A second scratch workspace declares a shared Lykn helper package
`@lykn/options-probe` and two separate Lykn macro modules
`@lykn/first-probe` and `@lykn/second-probe`. Each compiled companion
imports selected from the same generated helper JS module. The
generated ESM companion requires a script bundle to execute in
the existing synchronous new Function loader.

An attempted Deno 2.9.6 bundle with --no-config --no-lock --no-npm
--no-remote --format=iife produced a bundle but printed an internal
npm esbuild darwin-arm64 0.25.5 tarball download. This route does not
meet the selected no-Node/npm build boundary and is excluded from
the proposed implementation. No new dependency was authored.

The previously independently verified source-built native esbuild
0.25.5 from Project03/slice06 has actual executable SHA-256
`b26c07a69bc734c1661ee3180bc2a8b71ee860826a866393e94c519cda46fe1f`.
A direct native invocation bundled both generated Lykn companions
as neutral IIFEs with their shared helper. Metafiles and exact
generated unbundled/standalone outputs are retained. The two
bundles measured 706 and 708 bytes; after deliberate bundling of
owned generated build artifacts and ordinary lykn dist, native and
public compilation of the two staged macro modules produced only
console.log(41, 42); plus a public trailing newline. Actual Deno
execution printed 41 42 and needed no runtime grant. Native emitted
consumer was 21 bytes. No compiler/schema/filesystem package
implementation was involved.

This proves cross-package source helper reuse and the delivery
shape, not an automatic builder integration. Product support must
make clean-clone development and package staging reproducible,
including the native tool's approved pin/availability, explicit
companion bundle opt-in and existing package output ownership.
Avoid overlapping Project03's general application tree-shaking
toolchain design; this is a compile-time script companion only.
Keep ordinary runtime and macro Source workflows unchanged.

Cross-package archive SHA-256: `a62d238efa06cda5e34bcb5f68643fba0866268b9d1c97a5722cdd9ae2c7c543`.
