# Final source API documentation and validation

Exact source `746202caef35ea18e27a3a20d7bff6b9fd4a3076`,
tree `1ea5e5d37acf1850eea0f635d53ab8d52c078952`. The only changes
after accepted `77db2b42` are README and draft release notes, 59 insertions.
[Source verification](source-api-final-verification.log) confirms both
[document hashes](source-api-docs-sha256.txt). The draft publication
disclaimer remains intact.

The additions describe explicit macro exports, alias/as and original module
ownership, native/public lexical await authority, and locally staged
named-options and filesystem packages. The Rust migration identifies
`CompiledMacro::implementation`, `MacroImplementation` and the
evaluator-owned `SurfaceModuleId` allocation, binding, load and evaluation
methods. The additive validator requires expanded resolved Source. The
actual exports were inspected in `expander/mod.rs`, `expander/deno.rs` and
`classifier/mod.rs`. No registry publication or release tag is claimed.

[Canonical](p15-api-canonical.log) passed 1818 tests across 121 steps and
491 documentation tests, including cited paths for 66 documents and 601
historical citations. [Harnesses](p15-api-harnesses.log) passed producer,
schema, read and write with the exact source ID above. The copied compiler
SHA-256 is `336897eadf4849f7526fbb071da47eb53ae7056c98f5c7188f9a188a76b3b911`.
The approved native esbuild 0.25.5 SHA-256 is
`b26c07a69bc734c1661ee3180bc2a8b71ee860826a866393e94c519cda46fe1f`,
source `ea453bf687c8e5cf3c5f11aae372c5ca33be0c98`, darwin/aarch64.

[Producer and JSON commands](p15-api-examples.log) passed with bounded
permissions for both literal examples and matching destination hashes.
Cold relocated programs emitted 1766/1812 bytes versus 17 for the
no-library control. [Literal checks](p15-api-literals.log) ran both cold
programs, the guide's read example with its import path relocated, and
the corrected SKILL async function with a local fetch stub through native
and public compilation. Source guide 00 lines 289–294 and 1410,
SKILL lines 151, 566 and 579, and guide 19 lines 17 and 40 contain the
reconciled guidance.

[Proof archive](source-api-final-proof.tar.gz) retains the actual harness
workspaces, cold package, source and outputs. [Receipt hashes](source-api-final-receipts-sha256.txt)
cover the raw logs and archive. Existing unused-binding warnings remain in
the raw logs. Source was clean throughout; independent review remains
required.
