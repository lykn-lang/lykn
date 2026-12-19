# Project15 → Project07 handoff

**For the conversation “Investigate Deno JSON YAML support.”**

Project15 delivers the optional `@lykn/fs` read and write macros, the
reusable Lykn named-option parser, the local companion producer, and
the native/public compiler corrections required to import the macros
and validate their explicit awaited expansions. JSON parsing and
validation continue to use ordinary Lykn and Deno/JavaScript interop.
The next JSON/YAML authoring work belongs to Project07.

## Exact source and delivery

| Item | Pin |
| --- | --- |
| Language source, task branch `codex/named-options-fs` | `746202caef35ea18e27a3a20d7bff6b9fd4a3076` |
| Source tree | `1ea5e5d37acf1850eea0f635d53ab8d52c078952` |
| Actual read/write capability acceptance | `77db2b42e51b0acbcc1eafeb650a7155a8baf489` (final source adds README/draft release-note documentation) |
| Accepted native/public compiler core | `ff3617b80df3223f7aea0bc190aa5ba9ba80cc2f` |
| Verified Lykn executable SHA-256 | `336897eadf4849f7526fbb071da47eb53ae7056c98f5c7188f9a188a76b3b911` |
| Runtime observed | Deno 2.9.6 |
| Book task branch `codex/book-named-options-fs` | `33abd0697ae2aba797a30240b2accbb018ab1ee6` (independently accepted and pushed) |
| Book tree | `d633af445d756a89134210fcd94f3851e5279fc0` |
| GitHub release/0.6.x at project check | `44630d6c93f9e0a162894435f075a72b386a495e` |

Source task checkpoints are published on GitHub. Release and Book main
integration and JSR publication remain separate. The two optional local
source packages have version 0.0.0 and the existing Lykn Apache-2.0
package contract. Use actual staged local package resolution until a
registry release is explicitly made.

## Build the optional package once

In a checkout of the final source, use an approved local Lykn compiler
and standalone native esbuild 0.25.5. The producer verifies executable
digests, supplied source provenance and actual platform, compiles the
selected Lykn sources, bundles the generated companion and stages it
through the existing Lykn dist command. The input manifest
`fs-workspace.json` selects only `lib/named-options` and `lib/fs`.

The local pilot used the following executable provenance. On another
machine use the matching approved platform binary and measured digest.

- Lykn 0.6.0, source `746202caef35ea18e27a3a20d7bff6b9fd4a3076`;
  the reproduced compiler digest is in the table.
- Native esbuild 0.25.5, source
  `ea453bf687c8e5cf3c5f11aae372c5ca33be0c98`, local darwin/aarch64
  SHA-256 `b26c07a69bc734c1661ee3180bc2a8b71ee860826a866393e94c519cda46fe1f`.
  Its source-built pilot is recorded in Project03 native-esbuild controls.

Set `SOURCE_ROOT` to the canonical absolute checkout path and the tool
variables to the corresponding independently approved absolute executable
paths, identities and digests. The verified task checkout on this
machine can use these values:

```sh
SOURCE_ROOT="/Users/oubiwann/lab/lykn/lang/.worktrees/named-options-fs"
COMPILER="$SOURCE_ROOT/target/release/lykn"
COMPILER_SHA256=336897eadf4849f7526fbb071da47eb53ae7056c98f5c7188f9a188a76b3b911
COMPILER_SOURCE=746202caef35ea18e27a3a20d7bff6b9fd4a3076
ESBUILD="/Users/oubiwann/lab/lykn/lang/.worktrees/native-esbuild-controls/target/lykn/tools/esbuild-0.25.5/bin/esbuild"
ESBUILD_SHA256=b26c07a69bc734c1661ee3180bc2a8b71ee860826a866393e94c519cda46fe1f
ESBUILD_SOURCE=ea453bf687c8e5cf3c5f11aae372c5ca33be0c98
PLATFORM=darwin/aarch64
```

The actual tested producer invocation is:

```sh
cd "$SOURCE_ROOT"
"$COMPILER" run --no-prompt --cached-only --allow-read --allow-write --allow-run \
  lib/companion-producer/produce.lykn -- \
  "$SOURCE_ROOT" fs "$COMPILER" "$COMPILER_SHA256" "$COMPILER_SOURCE" \
  "$ESBUILD" "$ESBUILD_SHA256" "$ESBUILD_SOURCE" "$PLATFORM" fs-workspace.json
```

The `COMPILER_SOURCE` variable identifies the executable's source
provenance. For the final validated build above it is 746202ca. The
signed-off source-built esbuild identity is the commit above.

After success the generated macro package is under
`target/fs/current/fs/` with its `mod.lykn` source entry and bundled
`macros.js`. Keep the actual producer receipt under
`target/fs/runs/<id>/receipt.json` if recording a Project07 trial.
The producer invalidates the old current delivery at the beginning of
a new attempt, and assumes one cooperating producer per output location.
Existing local cached compiler inputs must be available for cached-only
execution. The producer is optional and uses no new Node/npm installation.

## Write ordinary Lykn using the staged macro

The two runnable repository examples live under `examples/surface`, so
their import is:

```lykn
(import-macros
  "../../target/fs/current/fs/mod.lykn"
  ((alias read-file fs:read-file)
   (alias write-file fs:write-file)))
```

In a separate Project07 application, resolve the relative path from its
source file or carry the staged fs package with the application. For
example, the actual independent relocated consumer placed the package
under `./fs/`. The qualified names in these examples are explicit
macro aliases.

| Option | `read-file` | `write-file` |
| --- | --- | --- |
| `:path` | Required runtime expression | Required runtime expression |
| `:data` | — | Required runtime expression |
| `:format` | `:text` (default), `:bytes` | Same choices |
| `:mode` | `:async` (default), `:sync` | Same choices |
| `:if-exists` | — | `:replace` (default), `:error` |

For synchronous code:

```lykn
(bind raw (fs:read-file :path source-path :mode :sync))
(fs:write-file :path destination-path :data output :mode :sync)
```

In module-level code or an explicitly async callable:

```lykn
(bind raw (fs:read-file :path source-path))
(fs:write-file :path destination-path :data output)
```

Async mode expands to an actual await in the source caller. A sync
callable that invokes the default or explicit async macro receives a
lexical suspension diagnostic on the accepted native/public compiler.
For first-class Promise composition, use the direct Deno interop APIs.

The text/byte and sync/async variants select the actual Deno
readTextFile/readFile and writeTextFile/writeFile operations, or their
synchronous counterparts. The path and data expressions execute once
in their supplied order regardless of selector placement. Natural
path-before-data writes emit a direct host call. If data appears before
path, the emitted immediate raw arrow passes those runtime expressions
as ordinary caller arguments, outside its generated binder scope, and
calls the host in the necessary order. A macro author may use the
separate named-option helper exported as `required`, `choice` and
`parse-options`; the generic schema itself does not infer argument types.

Unknown, duplicate, malformed or missing options and dynamic selectors
are diagnosed during expansion. The callback source-location precision
is limited (native commonly 0:0; public macro message without a span).
The selected result follows the actual Deno host type: text or bytes
for reads, host completion for writes. Macro expansion uses the lexical
Deno receiver, and native errors/async rejection retain identity.

`:if-exists :replace` means host-default create-or-truncate. `:error`
selects exclusive creation, and an existing file raises the host error.
The macros themselves add no atomic replacement, crash durability or
concurrent-writer guarantee. The JSON examples preserve an existing
destination when reading or parsing the source fails before any write.

## Reuse the actual JSON examples

- [Typed synchronous increment-json](/Users/oubiwann/lab/lykn/lang/.worktrees/named-options-fs/examples/surface/increment-json-sync.lykn)
- [Typed asynchronous increment-json](/Users/oubiwann/lab/lykn/lang/.worktrees/named-options-fs/examples/surface/increment-json-async.lykn)

Both examples export `increment-json(source-path, destination-path)`
with a string result (awaited for the async function). They parse and
validate the source object and finite numeric `n`, increment it, preserve
all other own string keys with `assoc`, stringify with two-space
indentation, then write the distinct destination. They throw a
contextual Error containing both paths and the original cause. This is
the final AT-01 replacement workflow expressed using the new package;
read and write are now explicit named-option macro operations.

Use separate physical source and destination paths and narrow grants:

```sh
"$COMPILER" run --no-prompt --cached-only \
  --allow-read="$SOURCE" --allow-write="$DESTINATION" \
  examples/surface/increment-json-sync.lykn -- "$SOURCE" "$DESTINATION"

"$COMPILER" run --no-prompt --cached-only \
  --allow-read="$SOURCE" --allow-write="$DESTINATION" \
  examples/surface/increment-json-async.lykn -- "$SOURCE" "$DESTINATION"
```

The independent write review replayed the original 11 AT-01 file cases
on both sync and async examples across native checked, native stripped
and public Source routes, 66/66 actual evaluations. It compares the
entire expected parsed value tree and exact own keys (including unusual
string keys), original source bytes, and existing destination sentinel
on read/parse failure. Actual permission and host errors, four
format/mode branches, exclusive/create/replace, operand order and
error identity also pass. Ordinary JSON number precision and
serialization whitespace follow JSON.parse/stringify as before.

Cold relocated fs-only consumers execute on native and public. The
observed cold emitted JSON program sizes were 1766/1812 native and
1862/1908 public bytes (sync/async) for these examples; the ordinary
no-library consumer was 17 bytes. These are measured example sizes,
not a generic JavaScript bundler or compression prediction. Application
output imports neither the macro companion nor its schema helper.

## How to resume Project07

Start with Project07's independently accepted
[AT-01 file trial](/Users/oubiwann/lab/lykn/lang/.worktrees/planning/project07-core-library-research/arc02-lykn-authoring-evidence/slice02-json-files-and-modules/closing-report.md)
and the [original final Deno specimen](/Users/oubiwann/lab/lykn/lang/.worktrees/planning/project07-core-library-research/arc02-lykn-authoring-evidence/slice02-json-files-and-modules/artifacts/at01/final/increment-json.lykn).
Keep the historical evidence unchanged. The new source examples are an
additional authoring/devex comparison. Re-pin the actual compiler,
guides and Book; execute the original 66 evaluation matrix again if
Project07 scope uses this module and record its own independent source
shape judgement.

Project07's queued S03/AT-04 JSON module trial still has its existing
imported-ADT dependency and separate acceptance. Confirm the current
Project03 qualified ADT/module delivery before activating it. The
JSON value/decoder and YAML value/document research, resource and
document-preservation gates, API synthesis, authoring/Book review and
remaining licensing/ownership decisions stay with their original
Project07/Project03 scopes. The filesystem producer uses the current
Lykn package convention; this does not decide new YAML code licensing.

The accepted compiler contract validates lexical suspension, including
macro output. Existing separately recorded prior writer/quote/
scalar-string macro-result and native typed-formal diagnostic limits
are retained in the Project15 Arc02/Project03 records. The public
browser expander does not support file-backed macro imports; actual
filesystem runtime proof here uses Deno. The source guide and Book
teach the applicable paths.

## Authoring and migration references

- [Named options guide](/Users/oubiwann/lab/lykn/lang/.worktrees/named-options-fs/docs/guides/18-named-options.md)
- [Filesystem macros guide](/Users/oubiwann/lab/lykn/lang/.worktrees/named-options-fs/docs/guides/19-filesystem-macros.md)
- [Lykn authoring skill](/Users/oubiwann/lab/lykn/lang/.worktrees/named-options-fs/skills/lykn/SKILL.md)
- [Draft 0.6.0 migration notes](/Users/oubiwann/lab/lykn/lang/.worktrees/named-options-fs/release-notes-0.6.0.md)
- [Arc02 compiler closure](../../arc02-await-context-validation/closing-report.md)
- [Arc03 library closure](../../arc03-named-options-fs/closing-report.md)
- [Actual write/AT-01 independent evidence](../../arc03-named-options-fs/slice04-write-file-and-composition/cdc-verification.md)
- [Final source API verification](cdc-source-api-verification.md)
- [Final filesystem/JSON Book verification](../slice03-filesystem-book/cdc-filesystem-verification.md)

The Book lesson files on the dedicated branch include async-await,
async generators, macro imports and named options, exceptions, file
system and JSON. Use the accepted Book source pin above for the
current trial. Independent review ran 484 executable Book fences,
29 contextual skips, actual literal filesystem/JSON examples, 15 Book
tool tests and configured HTML/EPUB builds with rendered excerpts.
