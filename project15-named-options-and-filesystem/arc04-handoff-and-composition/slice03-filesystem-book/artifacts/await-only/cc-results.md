# BA-01 await-only Book evidence

## Candidate and scope

Book commit `c2892be7d140c459be7f56eb08d5771e5716708e` has tree
`0714115aca36507397261b882b271e4feae8da02`. The three source hashes
come from that commit's Git objects. The compiler source is
`ff3617b80df3223f7aea0bc190aa5ba9ba80cc2f`, tree
`db40542f82c0d6d89aa9e15a507a68fe92fd8eb3`. The copied native
executable at `/private/tmp/p15-arc02-book-bin/lykn` has SHA-256
`336897eadf4849f7526fbb071da47eb53ae7056c98f5c7188f9a188a76b3b911`.
The public package was extracted from that source with Git archive.
Its expander-core SHA-256 is
`e438e4d298a7c0b9691fe814afd419907cb05011100e8e30054c69d1ffa8f655`.

## Chapter claims

- Chapter 17, `src/part3/chapter17/3-async-await.md`, explains module
  and explicit async body authority, synchronous nested functions,
  formal and field initializers, and independently async callbacks.
  The new reader fence executes to 41. Direct sync, formal and field
  witnesses reject with their respective diagnostics.
- Chapter 21, `src/part4/chapter21/5-async-generators.md`, retains
  async iteration and clarifies nested function authority.
- Chapter 33, `src/part7/chapter33/3-macros.md`, explains that
  macro-produced await uses the execution context of the expansion.
  The local macro example executes to 41 and its synchronous counterpart
  rejects. Existing explicit export, alias and named-option lessons remain.
- Promise composition, runtime destructuring, direct host interop and
  error propagation chapters retain their existing teaching. The
  separately recorded native typed-formal diagnostic-role limitation,
  raw writer and quote behavior, and generator and class-base lowering
  observations remain in Arc02 evidence. No filesystem API is introduced
  by this leg. BF-01 through BF-03 remain open.

## Actual checks

The full `lykn test --docs src --fence lisp` run with a temporary
project configuration and a symlink to the immutable source archive
reported 484 passed, 0 failed and 25 skipped fences. Both temporary
Book-root entries were removed. The first attempt lacked project.json.
The second lacked the package path. The third resolved the compiler
but lacked the testing alias and failed one unrelated existing testing
fence. The fourth used the testing alias and passed. All four logs
are retained. The earlier literal attempts also failed during setup
because the public import map was incomplete.

The final literal run compiled the two exact new fences and executed
their outputs to 41 on native, public, browser package, browser
expander and lax routes. Four source controls rejected on all five
routes with the intended synchronous, formal, field and macro-call
diagnostics. The proof directory contains the original Lykn inputs,
generated observer and actual compiler outputs. The raw log includes
the full result matrix.

`CARGO_NET_OFFLINE=true make test-build` passed 15 tool tests.
`CARGO_NET_OFFLINE=true make build-mdbook` built HTML and EPUB.
The three affected rendered pages and EPUB navigation were inspected.
Rendered excerpts are preserved separately with the inspection log.
Tool versions are in that log. No publishing was performed.

## Evidence

`source-sha256.txt` identifies the frozen Book files.
`raw-proof.tar.gz` contains the gate and literal logs and selected
inputs and outputs. `rendered-excerpts.tar.gz` contains actual HTML
and EPUB chapter pages and EPUB navigation. `packet-sha256.txt`
checks the packet files. BA-01 is proposed done pending independent
review. The filesystem and JSON rows remain open.
