# Filesystem read macro

The optional `@lykn/fs` macro module expands `read-file` to a direct
Deno read. Import it with an explicit alias when a qualified spelling
is useful.

```text
(import-macros "../../target/fs/current/fs/mod.lykn" ((alias read-file fs:read-file)))
(console:log (fs:read-file :path "examples/surface/fs-read-file.txt" :mode :sync))
```

The required `:path` expression is evaluated once at the call site.
`:format` accepts the literal keywords `:text` and `:bytes`, defaulting
to `:text`. `:mode` accepts `:sync` and `:async`, defaulting to
`:async`. Async expansion places an explicit `await` around the host
call in the caller's context. Use that form at module top level or in an
explicitly async callable. An ordinary callable does not grant await authority.
Synchronous reads return text or a byte array directly. The host
receives the lexical `Deno` reference and its errors propagate.
There is no runtime import of the macro or its schema helper.

For example, `(fs:read-file :format :bytes :path path)` expands to an
awaited byte read. Unknown, duplicate or missing options and dynamic
selectors are diagnosed during expansion.

## Local staging

From the Lykn source root, supply the approved absolute compiler and
native esbuild paths, their SHA-256 values, the compiler source ID and the
host platform (for example, `darwin/aarch64`). The producer requires the
approved esbuild source ID `ea453bf687c8e5cf3c5f11aae372c5ca33be0c98`.
The opt-in manifest selects the filesystem macro and its named-option helper.

```sh
"$COMPILER" run --no-prompt --cached-only --allow-read --allow-write --allow-run \
  lib/companion-producer/produce.lykn -- \
  "$PWD" fs "$COMPILER" "$COMPILER_SHA256" "$COMPILER_SOURCE" \
  "$ESBUILD" "$ESBUILD_SHA256" ea453bf687c8e5cf3c5f11aae372c5ca33be0c98 \
  "$PLATFORM" fs-workspace.json
"$COMPILER" run --no-prompt --cached-only \
  --allow-read=examples/surface/fs-read-file.txt examples/surface/fs-read-file.lykn
```

The platform and source identities must match the supplied tools.
The example reads the local text file and prints `Hello from Lykn.`
The runtime permission grants access to that file. Missing files and
denied permissions remain host errors. The staged packages are local
artifacts and are not published.
