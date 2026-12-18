# Slice 12 public ADT export verification

2026-12-17. Private source `e1fc54a026d6e20a52130be2eff99ae70ae7bc83`,
tree `417ca9ef0086b8997eb7d281a88d9b331f59d598`, on
`codex/s12-public-adt-exports`. Private Book
`2b583dd49dd5530a83ad2486bf3ce4ba157149de` on
`codex/s12-public-adt-book`. Replayed Slice 11 on live release
`22c7a0707025fe97b8d7dc5dbedd6f54acf18da2`. The Book starts from
`a1c11e927de6c3411c1ceef66555f83dda399af7`.

## Source and package behavior

Native and Public strict Source resolve `(exports (type Outcome))`
to the exact local declaration. The emitted module's namespace,
versioned owner token and case bindings use the same runtime values.
Real cases retain their readonly tag, hidden owner identity and
mutable payload. Owners with the same shape remain distinct. Native
case declarations use private case aliases scoped outside constructor
parameters. Captured public owner references in fields, functions
and typed values use the corresponding emitted public type name.

Focused real checks covered a macro-produced request, requests before
a declaration, owner and case both named `Box`, legitimate ordinary
and dormant flat bindings, and provenance-preserving diagnostics.
Both compilers reject conflicting public names by physical emitted
identifier, including Unicode escape equivalents. Public rejects a
value-reference atom in the structural request head. Runtime cases
with escaped property spellings match their precise declaration keys
in strict Deno and in real execution.

The same real consumer printed `9 Rejected` across six routes.
These covered native checked and stripped, the real JavaScript
writer of native kernel JSON in checked and stripped modes,
Public and browser. A standalone
CLI with an empty owned XDG directory ran a real macro trigger and
materialized the embedded compiler. The three changed embedded JS
modules were byte-identical to canonical. That real embedded Public
compiler emitted a working v1 module for the same consumer.

Real `lykn build` and `lykn dist` produced the package and its
compiler declarations. The standalone installer used the repository's
existing literal `files` helper to install only manifest-admitted
files and the original manifest. The installed runtime printed
`S12 package runtime passed 9 Rejected 2`. Direct and installed
strict TypeScript positives passed. Each negative run rejected a
different owner, wrong payload type, zero-field payload access
and the phantom ordinary overload.
The direct Deno checks used `@deno-types` for raw JS files. Installed
package imports resolved both the root and subpath declarations
without hints.

Dist preserves freshly generated declaration companions for live
owned JS, and admits those corresponding paths into the generated
literal files list. The independent stager replay passed 18 real
integration tests and validated removed/replaced source, opt-out,
JS-only stubs and warm missing-declaration repair. On a warm stage
of the v1 package, the corrected compiler refreshed precise DTS
despite byte-identical JS. The result matched the fresh build and
stage byte-for-byte.

## Book

Module Design and CLI staging teach the explicit producer,
TypeScript name/value use, compatibility forms, declaration
pairing, direct-file type hints and an installed root/subpath
example. Executed both exact examples extracted from the Book.
The direct example printed `Accepted Rejected` and the installed
example printed `Accepted Recorded`. Twelve Lykn fences passed
with zero skips. The Book tool's 15 protocol tests, configured HTML
and EPUB, and ZIP integrity checks passed. An existing mdBook
Mermaid version warning was present. Sol independently inspected
the rendered pages and the matching EPUB chapters.

## Composition and remaining gate

The final release binary SHA-256 is
`89761a927f8efe3bb99c6baf92df252798d08ec28ebffb1eb5ca4ef8bf900f98`.
Sol independently replayed the exact implementation at
`42644765c3130322a484ecdbea8d782abd48f630` with that hash. The final
test-only commit asserts actual staged legacy declarations equal the
build output and retain their exact structural type, replacing its
obsolete inference-stub assertion.

Canonical `make check` passed at the final source tree, including
build, workspace Rust tests, Clippy, lint, cold embedded M6, the
1,802-test Deno suite (98 steps), and 491 documentation tests.
The final real workspace dist also staged `@lykn/htmx`. An ESM
consumer read its version and process function. Its browser and
runtime declaration bytes matched the build and were admitted to
the package. Its inference-only entry stub retained the previous
staging behavior.

The unchanged `make bundle-size-check` used official Deno 2.7.7 and
measured 85,902 gzip bytes. The D11 control was 84,789. The result
is 3,982 above the 81,920-byte cap (exit 2). Deno 2.9.6 was used for
consumer and cold compiler behavior. The browser criterion and
promotion remain held. S11 default activation and Arc06 imported
owner metadata retain their existing scope.

## Verification trail

Exact receipts, generated outputs and real consumer inputs are
retained in `/private/tmp/lykn-s12-coordinator/` and the independent
reviewer's `/private/tmp/lykn-s12-review/`. The verified behavior
includes the independent Public acceptance on patch
`b40f44c3d03811bb1b012b61106bc611c9d9a8f5b0c501e9ed9b73d813679132`
and stager acceptance on
`9273a8c12d20e272d64c4f25439bba43504b8ab12aea4036b0a861d56a704da6`.

A contributor's recursive cleanup crossed shared scratch ownership
and deleted earlier verification inputs and the first Public patch.
The source, Book and planning Git data survived. The Public patch
was reconstructed and verified at its new exact hash. The consumer
inputs and Book baseline checks were rebuilt in separate scratch.
No Python was used.
