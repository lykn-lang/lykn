# Preserve release raw declaration shadow barriers

The first five-commit composition at
`69550df9721f1a2794f9e9409815cb9504e46178` exits 2 in actual
`make check` at the Rust test gate. With 1,273 passing tests, the two
failures are
`raw_nested_declaration_named_like_an_owner_blocks_alias_capture`
and
`raw_top_level_declaration_named_like_an_owner_blocks_header_fallback`
in the lexical owners suite. In each case the owner incorrectly
resolves through a raw declaration. Both pass at the exact original
release pin `fede5999b6b40bc4e35637e7edf95ae759445345`.
Independent focused baseline `cargo test -p lykn-lang --lib raw_`
passed 12 tests.

Investigate the native binding and resolver boundary where raw
declarations and scoped forms share the spelling. The existing
enclosing-declaration API feeds the release's owner capture pass.
Classifier kernel escape normalization can produce a bare raw
head. Keep legacy declaration occurrence projection and its
surrounding-scope barriers. Genuine scoped bindings must remain private
to their form even through the new release observers of the API.
Exercise the two original release tests without changing their
assertions. Add a focused regression only for a distinct scoped
sibling case if existing tests miss it. Preserve sequential initializers,
legal shadowing, raw patterns, and explicit escapes on the relevant
normal and compatibility entry points. Preserve the accepted original
Slice 01 branch.

Commit the smallest source fix separately before editorial changes,
using existing identity and contiguous attribution. Run the real
focused gates then the complete `make check` on the clean composed
candidate with actual Deno and real Rust tests. Report exact pins,
cause, scope and outcomes. Independent reviewer reruns the checks.
Source and Book preflight may continue while source acceptance waits.
