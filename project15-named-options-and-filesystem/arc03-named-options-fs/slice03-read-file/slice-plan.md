---
project: project15-named-options-and-filesystem
arc: arc03-named-options-fs
slice: slice03-read-file
status: planned
version: "1.0"
depends-on: [slice02-option-schema, arc02-await-context-validation]
---

# Optional filesystem read

Deliver actual optional `lib/fs` with exported read-file macro using
the accepted producer and generic named-option helper. Require
:path, static :format :text/:bytes (default text) and :mode :sync/:async
(default awaited async). An explicit qualified alias enables fs:read-file.
Preserve the caller expression once and emit direct Deno readTextFile/Sync
or readFile/Sync. Async places explicit await at the caller site and
retains existing lexical Deno interop and host errors.

After the independently accepted producer/schema and native/public
Arc02 are linearly composed, prove actual staged package and relocated
native/public consumers, four selections/defaults, invalid options,
caller path effects, async authority, text/bytes and permission/error
behavior. Provide standalone examples/surface source and precise guide.
No implicit runtime helper, default build dependency or registry publish.
