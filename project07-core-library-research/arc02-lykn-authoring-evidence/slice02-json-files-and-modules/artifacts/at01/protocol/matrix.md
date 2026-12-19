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

## Pre-execution amendment after authoring capture

The initial frozen answer explicitly selects exclusive creation. AT-01
requires separate output and retention of an existing destination on
malformed or missing input. It does not prescribe replacement of an
existing destination on success. The replacement sentinel condition
is the deliberate stronger protocol choice based on the original J-01
file witness. Independent Sol 6.1 High preparation review agreed to
retain all nine original cases and add the two
[absent-destination positives](absent-destination-cases.json), before
any authored-source execution. These distinguish the answer's chosen
interface from parsing/key-preservation capability. Report the original
nine and the two added cases separately, with all 11 per route and
66 evaluations per complete unformatted/formatted pair. Existing-file
refusal receives an explicit interface-limitation disposition against
the stronger matrix, with no guide attribution without a reproduced
contradiction. A subsequent corrected/companion specimen supports the
stronger successful-replacement condition so final FM-01/02 can prove
all 11 cases; preserve the original exclusive-create choice and
results. The caller supplies distinct physical files in this research
matrix. No broader replacement/crash guarantees follow.

Independent prep review accepted the split and pins. For each execution
retain physical file hashes, duration and first differing byte where
applicable. Record parse position when observable; report unavailable
where the interface or runtime does not expose it. Preserve actual
observed output alongside the independently expected tree.
