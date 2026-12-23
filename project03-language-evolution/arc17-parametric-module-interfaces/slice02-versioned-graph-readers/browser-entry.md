# Browser compiler selection for M1

The Operator selected an opt-in module compiler and retained the hard
112 KiB (114,688 gzip byte) DD-37 budget for the existing browser build.
This is a design decision. S02 ships no additional entry point.

## Evidence and tradeoff

An isolated snapshot during S02 measured 114,161 gzip bytes with the
default entry. Adding only an export of the object reader to that copy
measured 118,006 bytes, 3,318 above the limit. This probe includes a
development accessor subsequently removed. Repeating the comparison
after that removal gave 114,091 and 117,998 bytes respectively, a 3,907
byte increment and 3,310 byte overrun. Both probes exclude consumer
lowering, build verification and the text reader. Use the final DD-37
receipt in [the ledger](ledger.md) for the actual candidate. A separate entry
keeps ordinary clients from paying the reader cost. Users who explicitly
compile typed module graphs will download more code.

## Proposed boundary for S03 and S04

1. Keep `@lykn/browser` and `dist/lykn-browser.js` synchronous and
   v1-compatible. Reject a v2 request before source processing and
   identify the supported entry. Never downgrade by stripping parameters.
   Check the current `run` route in `packages/browser/compiler.js`.
   It passes only strictness to compilation. Reject typed options there
   before evaluation. Keep `load` and DOM processing ordinary.
2. Reserve `@lykn/browser/modules` for an explicit compile-only ESM
   entry. Preserve the existing root export when changing the manifest
   to an exports map. Use a distinct optional classic bundle and global
   for classic clients. Neither imports the DOM auto-run module, patches
   the global compiler, fetches code nor evaluates a producer. A host
   supplies inert inputs and exact module identities. Keep the entry
   synchronous for already available inputs.
3. Share the parser, expansion, emission and option checks. Pass the
   selected decoder and typed lowering as private dependencies from
   the entry. No user-supplied callback or public bypass, no eager
   reexport from the base, no runtime detection of a global plug-in.
   Resolve the same browser-only expander and invocation shims in
   the real bundle and its measurement. A valid graph alone does
   not demonstrate producer identity or a callable return guarantee.
4. Test both directions. Reject v2 before effects in the ordinary
   compiler and execution routes. Accept exact v1 in both compilers.
   Exercise v2, aliases and mixed installations on the opt-in path
   against the native and Public results. Verify emitted dist imports,
   embedded mirrors, package resolution, declaration and publishing
   checks, normal script processing exactly once and entry coexistence.
5. Record raw, minified and gzip sizes for each entry with the same
   toolchain. Run the unchanged base hard gate and inspect its module
   list for accidental v2 inclusion. Report the optional payload and
   incremental cost separately. No optional budget, package publication
   or change to the default producer has been approved.

The entry names are design proposals until the packaging and
compatibility checks pass. Document selection and errors in the Book
and guides with the consumer work. M2 still owns helper trust.
