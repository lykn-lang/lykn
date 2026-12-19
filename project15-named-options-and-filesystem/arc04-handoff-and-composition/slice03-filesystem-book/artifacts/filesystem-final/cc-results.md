# Book filesystem and JSON proposed completion

## Source and scope

The exact frozen Book commit is `33abd0697ae2aba797a30240b2accbb018ab1ee6`
with tree `d633af445d756a89134210fcd94f3851e5279fc0`, based on
accepted BA-01 `c2892be7`. The source inventory was checked against
the frozen Git objects and the rendered checkout.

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

## Claim and chapter census

The complete chapter readback used the earlier Book census and the
accepted source guide 19, named-option guide 18, and S04 CDC review.

| Locator | Disposition |
| --- | --- |
| Chapter 28, File System Access | Added local producer recipe, manifest and tool pins, selected macro entry, qualified aliases, literal mode/format/creation choices and byte copy. Corrected the observed Deno permission error name to NotCapable. |
| Chapter 25, JSON | Added exact accepted sync/async source listings and narrow-permission commands. Corrected serialization exceptions and omitted values. |
| Chapter 17, Error Handling in Async | Added contextual failure and cause preservation, awaited rejection and direct promise boundary. |
| Chapter 14, JS namespace and interop | Direct host access remains valid. No Node or browser filesystem macro support is asserted. |
| Chapters 16 and 33, modules and macros | Existing explicit alias/export and compile-time option lessons remain authoritative. |
| Chapters 17 and 21, async and generators | Accepted BA-01 lexical rules remain in place. |
| Chapters 30, 31 and 36, CLI and deployment | Existing workspace, staging, permission and deployment policies remain. Local companion staging is opt-in and makes no registry publication claim. |

The source example contract assumes distinct files. It does not
establish identity checks, symlink protection, atomicity or durability.
The async macros insert await in the caller and cannot provide a
first-class host promise. Use direct Deno calls for that purpose.

## Correction to the fence count

The earlier 25-skipped statement used the prior await-only count.
The final independent extractor reports 185 files, 484 executable
blocks and 29 skipped blocks. The runner reports 484 passed and zero
failed. Four new contextual listings account for the increase in skips.
The independent reviewer verified all four literal extracts. The
original statement and raw receipts remain preserved above.
