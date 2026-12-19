# Book filesystem and JSON proposed completion

## Source and scope

The compiler source is `77db2b42e51b0acbcc1eafeb650a7155a8baf489`,
tree `91cb356fdf7b6c42f23e768e37a0a96ae6a626cc`. The copied
native CLI has SHA-256
`336897eadf4849f7526fbb071da47eb53ae7056c98f5c7188f9a188a76b3b911`.
The public compiler and source packages came from the same Git archive.
The approved native esbuild is version 0.25.5, SHA-256
`b26c07a69bc734c1661ee3180bc2a8b71ee860826a866393e94c519cda46fe1f`.
The producer staged the actual packages in an isolated source root.
No registry release is claimed.

Chapter 28 adds local staging, qualified macro aliases, literal options,
evaluation order, creation policy, permissions and a byte-copy example.
Chapter 25 reproduces the complete accepted synchronous and async
increment examples, including validation before writing and error cause
preservation. Chapter 17 links the failure example and explains async
rejection and direct host promise access. The existing module, CLI,
interop, deployment and promise lessons retain their distinct roles.

## Checks

The two JSON listings compare byte-for-byte with the accepted sources.
Actual native and public compilation and execution cover both modes,
replacement of an existing destination, complete own-key comparison,
unchanged input, malformed and missing input and permission denial.
Failures preserve the destination sentinel. The byte example copies
binary bytes and refuses an existing destination. Actual documented
native CLI commands also pass with absent destinations and narrow grants.
The literal log records contextual errors and their causes.

The full lisp fence gate passed 484 tests with 25 skipped fences.
Contextual macro listings are explicitly skipped by that gate and
executed separately as described above. Book tool tests and the
configured HTML and EPUB renders passed. The three affected rendered
pages and EPUB navigation were inspected.

The first producer attempt lacked the workspace project configuration.
The initial literal extraction had an awk delimiter error. Both failed
attempts are retained beside the successful retries. The initial fence
run preceded the final prose corrections. No failed setup is counted as
a successful check.

`source-sha256.txt` inventories the frozen Book source paths.
`raw-proof.tar.gz` contains logs, the Lykn-authored public driver, exact
source inputs and emitted outputs. `rendered-excerpts.tar.gz` contains
actual HTML and EPUB pages and navigation. `packet-sha256.txt` checks
both archives. BF-01 through BF-03 remain proposed done pending
independent review. BA-01 retains its earlier acceptance.
