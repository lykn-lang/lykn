# Slice 13 native application build output isolation

2026-12-18. The [approved first native increment](../cc-prompt-iteration01.md)
is implemented on private branch `codex/s13-trusted-initialization-purity`
at `df4673399c0c069edaeef44d577e63123d1920ea`, based on the promoted
`89b1ad72f16d4d7a0e18a15e3bc55c9924ff862b`. Planning approval was
committed as `b7075da2`. Luna 6 High implemented the change and
Sol 6.1 High independently verified it. No promotion or Python.

## Delivered boundary

```sh
lykn build --with-stable-intrinsics
```

The flag is invocation-only and conflicts with `--browser`, `--dist`
and `--npm` at argument parsing. The native CLI shares the existing
workspace build loop and chooses a private destination for this path.
It builds each complete generation in a temporary sibling, writes
`build.json` and exposes the result by directory rename. A failed
generation has no advertised success path. The command reports a
completed directory of this form.

```text
target/lykn/app-build/stable-host-v1/<generation>/
  build.json
  packages/<member>/...
```

The receipt records `mode: stable-host-v1`, `compilerVersion: 0.6.0`
and `emission: conservative`. Compiled JavaScript and declaration
bytes use the existing writer, including relative Source import
resolution. Ordinary builds, dist inputs and compiler default host
semantics use their existing paths. The flag does not yet emit
purity hints. Compiler provenance and the final optimized-route Book
lesson stay in their existing Slice 13 gates.

## Verification

| Check | Result |
| --- | --- |
| Focused source modules | 13 tests passed with pinned Deno 2.9.6. Includes generated relative imports running as ESM, opt-in conflicts, previous generations, removed inputs, failed build and retry, output symlink rejection and ordinary dist. |
| Separate real application replay | Tracked ordinary build/dist hashes matched throughout the opted operations. Opted ESM and DTS bytes matched the ordinary build. A syntax failure in the second workspace member left the first generation intact. Retry made a distinct generation and omitted the retired file. The ordinary macro staging still copied ordinary JS after the opted build produced different bytes. |
| Independent review | Sol independently ran the final CLI against a relative Source graph, late failure and retry, existing and dangling output symlinks, conflicting flags, a workspace member named `build.json`, and ordinary dist with a canonical build alias. The final debug binary SHA-256 was `73775229ba197441106ae58b46b57fa92a515c126b9022f4c376b7633c6d2901`. |
| Canonical gate | `make check` exited 0 on the exact corrected commit. The build, Clippy, Rust workspace tests, 1,803 JavaScript/Lykn tests (104 steps), and 491 compiler documentation tests passed. |
| Browser compiler size | Official Deno 2.7.7 gate passed locally at 85,904 gzip bytes against 92,160, the same measured size as the promoted source. |

The canonical suite ran its existing npm packaging dry-run test. The
isolation replay itself used the actual Lykn and Deno executables.

The first canonical try found a redundant Rust closure. Commit
`df467339` applies the focused Clippy correction to `e9c40480`.
The final runtime comparisons were rerun using the corrected actual
CLI. Reproduce the focused checks from
`crates/lykn-cli/tests/source_module_imports.rs` at the candidate.
Local logs are under `/private/tmp/lykn-s13-build-isolation.q4iWTqak`.
The checkpoint satisfies the build-isolation portion of the
[ledger](../ledger.md). TI-01 through TI-05 remain open.
