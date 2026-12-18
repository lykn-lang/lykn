# Iteration 03 — Native stable-intrinsics application bundle-removal gate

Operator authorization, 2026-12-18. Autonomous Mode with Sol 6.1 High
coordination and independent review, and Luna 6 High execution. Begin at
native compiler `720c9027ae2a7850c2674b4b505e8bfec07f0d00`. The
[writer checkpoint](artifacts/native-initializer-provenance.md) and
[approved host boundary](artifacts/stable-host-build-proposal.md) define
the route. This assignment measures the existing candidate. Promotion
is held.

- Create real Lykn workspace fixtures with a public unused owner in a
  separate producer, a retained fielded factory, live shared support,
  and a real side-effect import. Cover unshadowed captures, actual
  shadowed-root data-module support, exclusive support, and shared
  support in the same module as the dead owner. Keep names and ABI
  sentinels distinct. A side-effect module or an unused module that
  actually participates in ESM evaluation must be observable.
- Fix source, compiler, real esbuild 0.27.4, Deno 2.9.6 and CLI arguments.
  Build ordinary and isolated `--with-stable-intrinsics` generations
  from the identical files. Execute both unbundled in a fresh standard
  Deno realm. Bundle each generated entry with the real esbuild binary
  and `--bundle --format=esm --platform=neutral --tree-shaking=true
  --minify --metafile=PATH --outfile=PATH`. Preserve readable companion
  output with the same flags and no minification, record file hashes,
  byte counts, contributing inputs, residual data edges and observable
  runtime traces. Run the real minified bundles in fresh Deno processes.
- Check the whole graph. A pass requires unused namespace, token,
  case bodies, ABI projections and exclusive host operations to
  disappear from executable bundled output. Distinguish any input
  still present in the metafile with zero contributions from residual
  executable code. Verify live shared captures, fielded factory,
  nominal identity, side effects, argument/guard order and TDZ with
  retained controls. Keep default host-observer cases outside the
  stable-host assumption. Report a failed criterion as adverse even
  if the emitted bundle shrinks or its runtime trace matches.
- Preserve unaltered produced JS. If adverse, use source, readable bundle,
  and metafile evidence to locate the retaining edge and record the
  next design question. No compiler or Book modifications in this
  measurement, no Arc06 layout selection, no push or publication.

Author research tooling in Lykn with direct shell/CLI invocation for
existing tools. No Python execution or exception, handwritten substitute
scripting, fake services, mock bundler/loader, edits to generated JS, or
second implementation. Preserve source fixtures and observations.
