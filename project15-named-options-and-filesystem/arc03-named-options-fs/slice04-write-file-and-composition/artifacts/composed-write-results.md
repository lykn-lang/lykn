# Write and JSON composition evidence

Clean committed source `77db2b42e51b0acbcc1eafeb650a7155a8baf489`, tree
`91cb356fdf7b6c42f23e768e37a0a96ae6a626cc`. The ten-path
[final inventory](write-source-final-sha256.txt) matched after validation.
The release compiler copied to `/private/tmp/p15-write-77db-bin/lykn` has
SHA-256 `336897eadf4849f7526fbb071da47eb53ae7056c98f5c7188f9a188a76b3b911`.
All four harnesses received the actual source ID above and the approved
esbuild 0.25.5 SHA-256
`b26c07a69bc734c1661ee3180bc2a8b71ee860826a866393e94c519cda46fe1f`.
The esbuild source ID was `ea453bf687c8e5cf3c5f11aae372c5ca33be0c98`.

## Gates

[Canonical](p15-write-canonical.log) passed 1818 tests across 121 steps and
491 documentation tests. Cited paths passed for 66 documents and 601
historical census citations. [Harnesses](p15-write-harnesses.log) passed
producer, schema, read and write. The write matrix ran native checked,
native stripped and public outputs, checking all four host write operations,
physical text/bytes, exclusive creation and refusal, replacement, denied
permission, lexical host receiver and error identity. Selector-first and
selector-between cases exercise both operand orders and the deliberate
caller-name collision. Awaited operands and both operand-throw positions
were exercised. Ten invalid option/lexical cases rejected in checked and
stripped native and public compilation, with no failed output.

[Example receipt](p15-write-example.log) ran both literal source examples
with bounded permissions and checked unchanged input and identical output
hashes. The harness checks the entire parsed JSON result, including nested
values and keys, and verifies source and destination sentinels on missing
and malformed input across both modes and three compiler paths. The corrected
skill function compiled and ran on both compilers with a local fetch stub.
The async example retains its string return contract.

[Cold proof](p15-write-cold.log) ran both relocated examples outside the
checkout with only the fs package. Emitted sync/async programs were 1766 and
1812 bytes. The no-library control was 17 bytes and printed 42. The package
occupied 60 KiB on disk according to du. [Archived proof](composed-write-proof.tar.gz)
includes actual harness workspaces and cold sources/outputs.
[Receipt hashes](composed-write-receipts-sha256.txt) cover logs and archives.

## Corrections and limits

The initial reversed expansion used a block that returned undefined. A let
expression corrected it. A fixture initially reused the exclusive destination
across runtime runs and was corrected to isolate runtime directories. The
mock's untyped function parameters were corrected to typed surface syntax.
The selector-order correction compares the positions of the required names,
so preceding selectors cannot change evaluation order. The first selector
fixture overwrote a checked output with a different payload and was corrected.
The initial format check and its failure are retained in
[cc-write-format-attempt.log](cc-write-format-attempt.log). The async example
had a trailing blank-line space removed before commit. The earlier source
inventory is retained alongside the final one.

The literal skill example initially exposed an invalid precondition shape
at runtime. It now uses the supported boolean expression and an explicit
async callable. The initial whole-fence runtime probe also encountered an
unbound path in the separate error-handling example. The corrected function
was tested independently. An initial archive command named the previous
producer workspace and failed. Its incomplete archive is retained.
No source or Git changes occurred during the committed gates. Independent
review remains pending.
