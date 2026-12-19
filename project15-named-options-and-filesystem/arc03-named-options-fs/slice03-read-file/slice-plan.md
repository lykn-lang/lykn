---
project: project15-named-options-and-filesystem
arc: arc03-named-options-fs
slice: slice03-read-file
status: active
version: "1.1"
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

Implementation scheduling amendment: all positive read emission and
static-option behavior was already proved in scratch on accepted
Arc01. Develop the actual library/read positive and schema gate on
the dedicated producer branch from accepted schema `5af89fb9`
while public Arc02 S03 advances independently. The old compiler
is an explicit pre-composition pin, not an await validation oracle.
Do not accept RF rows until the accepted Arc02 and read/producer
branches are linearly composed and independently replayed including
the lexical await negatives and final package/use gates. This
permits independent source mutation without overlapping compiler
work or weakening the original contract.
