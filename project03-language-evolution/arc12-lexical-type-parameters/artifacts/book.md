# A missing customer and a missing weight

The paired Book branch `codex/p03-a12-lexical-types-book` at
`b5bf4d1ef7cdbe59b865e559625fb105646042ce` starts from `c711761b`.
It uses the customer and parcel question from the earlier private
preview, scoped to the declarations checked in this slice.

§10.2 introduces one parameter shared between two fields. §10.8
starts with a real zero weight, distinguishes absence from failure,
then nests Option in Result. Read one field with two type arguments,
repair a missing argument, rename a binder in the presence of a visible
owner, then follow the unchanged argument through a recursive tail.
The final concrete program handles both a reading and an expected error.
The chapter declares its own constructors. D-2612-SOME remains separate.

Both sections state the declaration-only limit. There is no claim of
generic value construction, caller inference or generic exports.
Guides 00 and 05 give the direct-module and lexical-scope rules.

On the private candidate, the two `lykn test --docs FILE --fence lisp`
checks compiled five and seven examples, with one deliberate skip in
each section. That command checks compilation. The [paired replay](replay/README.md)
also executes the concrete examples and checks the new skipped error.
The existing §10.2 list-return negative belongs to [L0](../../arc11-annotation-and-function-head-diagnostics/artifacts/book.md).

`make test-build` and mdBook 0.5.4 with mdbook-epub 0.5.4 passed.
The installed Mermaid preprocessor reports its known mdBook 0.5.0
build-version warning. The first local invocation lacked the EPUB backend
on PATH. Adding the installed binary restored the real render. The first
EPUB retained a Markdown link. Pointing §10.2 to the packaged HTML file
and rebuilding fixed it in both editions. Archive integrity passed.
See [independent content and render inspection](independent/book-review.md).
No deployment or reader-device validation is claimed.
