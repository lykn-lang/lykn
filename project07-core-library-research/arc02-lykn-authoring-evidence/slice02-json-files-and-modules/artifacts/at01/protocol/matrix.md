# AT-01 prospective file oracle

2026-12-18. Prepared independently of the first authoring answer and
before any authored source execution. Nine mandatory cases. The
[cases](cases.json) contain the exact input text and independent expected
tree; null input denotes absence of the file, while empty string denotes
an existing zero-byte file. J-01 and all six J-03 strings reproduce the
original Arc01 JSON input inventory. J-08 adapts the original nine exact
key/value pairs to AT-01 by adding n=1, with all nine original values
unchanged after incrementing only n. The original keys include
first-name/firstName, the empty key, a:b, a/b, ~, __proto__, constructor,
and toString. Treat those strings as ordinary JSON data. Confirm actual
own-key membership, count and types/values, and compare the full
recursively parsed tree without assuming serialization order. Preserve
the original input bytes and verify missing remains missing. Before
each case, initialize a separate real destination with the exact
sentinel in cases.json. After a success, reread and parse the actual
destination; record its exact bytes and changed bytes. After failure,
require the original sentinel byte-for-byte and explicit diagnostic or
error result that distinguishes read from parse failure by meaning.
Record the actual error class/name when observable. Do not require
unstable Deno message spelling or impose an API on the author.

Run each case in isolated directories using the native default,
native stripped and public strict Source execution routes, for
27 evaluations per source form, unless compilation is blocked.
Retain command/phase exits, raw streams and actual pre/post file
receipts. Run the original unformatted answer as first captured, then
two formatter passes on copies; compare formats byte-for-byte and
re-run the formatted source on the same nine cases and three routes.
Record actual compiler route limitations and every unrun cell.
Check and lint original and final formatted source. Record any
correction as a new attempt with exact diff and original retained.
The final intended denominator is 54 evaluations per complete
unformatted/formatted pair. The public compiler and native checked/
stripped distinction follow the accepted earlier authoring protocol.

Use the exact CLI and immutable compiler and Book pins. Compile public
Source using the real published-source compiler API via a Lykn driver
and existing cached compiler inputs. Keep the emitted JS separate
from source; no manual JS or output rewrites. All substantive harness
and audit logic is Lykn; shell can directly invoke commands and manage
files. Preserve actual commands, options, exits, raw stdout/stderr
and file bytes. Deno 2.9.6, cached-only/frozen where the compiler
dependency configuration applies, no prompt and no network. Each
runtime process receives only read access to its own input (including
the missing path) and write access to its own destination path, or
the case's isolated output directory if its initial interface uses
a temporary sibling. Scope any needed output read to that case.
The verifier independently reads retained results and re-executes
all nine cases on final supported routes and formatter witnesses.

This matrix tests explicit successful replacement and failures that
occur before writing. The wider J-17 unreadable/missing-parent/
unwritable/interrupt/rename-injected and real OS fault observations
stay with the original independently verified Arc01 S02 and S08
evidence. No atomicity, durability, resource or broader production
file API is established here. L-05 imported modules are queued
in Arc02 S03. The original five-task AE01 denominator survives;
one initial AT-01 capture is one task, not 54 independent authoring
attempts.
