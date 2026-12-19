# Filesystem macros

The optional `@lykn/fs` macro module expands reads and writes to direct
Deno calls. Import it with an explicit alias when a qualified spelling
is useful.

```text
(import-macros "../../target/fs/current/fs/mod.lykn" ((alias read-file fs:read-file) (alias write-file fs:write-file)))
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

## Writing

`(fs:write-file :path destination :data text :mode :sync)` writes text
synchronously. Both `:path` and `:data` are required expressions.
The same format and mode choices apply, with text and awaited async as
defaults. `:format :bytes` selects the byte-writing host operation.
`:if-exists :replace` creates or replaces using the host default.
`:if-exists :error` requests exclusive creation and fails if the file
already exists. Host errors propagate. These operations provide no
additional atomicity or durability guarantee.

Expressions are evaluated once in their written order. When data appears
first, expansion calls a local arrow with the original expressions as
arguments. Awaited operands remain in the caller's context. Async writes
require module top level or an explicitly async callable.

The distinct-file examples increment a JSON object's finite numeric
`n`, preserving the other keys. They read and validate the source before
writing the destination. Errors retain their cause and identify both paths.
After staging, run either example with explicit permissions for the two
distinct files, substituting your own paths.

```sh
"$COMPILER" run --no-prompt --cached-only --allow-read="$SOURCE" --allow-write="$DESTINATION" \
  examples/surface/increment-json-sync.lykn -- "$SOURCE" "$DESTINATION"
"$COMPILER" run --no-prompt --cached-only --allow-read="$SOURCE" --allow-write="$DESTINATION" \
  examples/surface/increment-json-async.lykn -- "$SOURCE" "$DESTINATION"
```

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
