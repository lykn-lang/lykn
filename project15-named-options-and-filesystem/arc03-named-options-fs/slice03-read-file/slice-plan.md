---
project: project15-named-options-and-filesystem
arc: arc03-named-options-fs
slice: slice03-read-file
status: closed
version: "1.2"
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

The pre-composition read candidate is frozen at
`f7aaf37a161a698f4f6ce32731add4bd181c88dc` /
`f7a5faf0c9d2ddecf495b3eebf08c3fc5374620d`.
All 14 source hashes match, committed full gate passed, and
actual Arc01 staged runtime proof is retained in
[CC evidence](artifacts/cc-results.md). Independent pre-composition
review is active; RF rows remain open for final actual policy
and composed package verification.

Two raw successful logs retain original trailing blank lines;
the authored whitespace gate excludes only those captures.

Independent pre-composition proof found no substantive blocker:
[review](precomposition-cdc-verification.md). RF rows remain open
for actual Arc02 composition. The source-only handoff update
`5b91fce203670215b62160616c941a14ac82ca24` /
`516c4dd0779529b5910af4283acd67858a53a952` parameterizes compiler
source/platform, uses stable target/fs current source mapping and
adds both lexical-negative actual harness checks for final accepted
compiler. See [handoff proof](artifacts/handoff-portability.md).
No final negative test was run with the older compiler.
Three independent raw logs retain their exact trailing empty line;
authored whitespace gate excludes only those original captures.

Accepted Arc02 source `ff3617b8` now composes with the prepared
producer/read branch at exact `52172fdf` with unchanged tracked
path bytes. See [composition plan and result](artifacts/composition-plan.md).
Actual composed validation is active in the assigned checkout.

CC proposed RF01–03 done at exact composed 52172fdf/e99c644b.
Full committed canonical, producer/schema/read and cold package
passed; both lexical negative source cases now diagnose on
accepted native/public. See [composed report](artifacts/composed-read-results.md).
Independent final source/build review active.

Exact composed source independently accepted and fast-forwarded
to main task branch, pushed normally. See [closing report](closing-report.md).
Three raw composed CDC logs retain their exact final blank lines;
authored whitespace gate excludes those captures only.
