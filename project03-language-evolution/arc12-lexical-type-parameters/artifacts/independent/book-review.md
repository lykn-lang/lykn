# L1 paired Book preliminary review

2026-12-21 · independent CDC · Book
`b5bf4d1ef7cdbe59b865e559625fb105646042ce`, clean, compared to release
`c711761bd412c8b56eae98d3bad6c11a428c5488`. Compiler is still mutable;
this is content/render assessment, not final compiler acceptance.

**No Book change requested.** Read all three changed source files and the
passages in context: SUMMARY, §10.2 and §10.8. The paired lesson satisfies the
accepted L1 design's lexical binder, nested application/arity, regular
recursion, failure/repair and current staging requirements.

The concrete parcel and shipping-desk programs provide values and observable
output. Parameterized examples are separate complete declaration modules.
The explicit callout limits those modules to top-level declarations and says
that generic constructors are not emitted. The examples do not claim L2
inference, generic construction, frozen producers, imported identity or generic
callable support. The old false automatic-prelude claim is removed. The
Option:Some mapping explanation names the concrete declaration in §10.2.

The Box/Parcel puzzle correctly distinguishes a nearest parameter T from a
visible monomorphic owner T; the binder-only rename to U intentionally changes
the field to the fixed owner, while renaming the occurrence too preserves its
parameter relationship. The Result example distinguishes one value field from
two type arguments and supplies a complete missing-argument repair. List
recursion preserves the same owner and slot and explicitly excludes changed,
swapped and cross-owner recursion. The retained L0 malformed return example
still teaches compile-time shape rejection versus checked runtime return
validation.

Inspected actual generated HTML `part2/chapter10/{2-type,8-option-result}.html`
and matching OEBPS chapter payloads from the actual EPUB. The complete examples,
new headings, staging callout, rename explanation and recursion/arity prose
survive intact in pre/code blocks. The §10.2 link to `8-option-result.html`
resolves to the same chapter in both outputs. HTML properly escapes `<` in the
weigh example. The EPUB payload copies inspected are retained under
`target/book-review/`. `unzip -t` reports no compressed-data errors.
`../target/render.log` records the actual mdBook HTML/EPUB build; the known
Mermaid 0.5.0/mdBook 0.5.4 warning remains. No device-reader or pixel-layout
certification is claimed.

Final acceptance still requires the frozen compiler to check each schema,
reject the exact incomplete Result application for the right reason, honor the
rename experiment, execute the concrete outputs (`0 g`, `unknown`, then the
shipping result `0 g`/`check the scale`), and emit neither generic factories nor
stray declaration-file bodies. See `final-verification-plan.md`.
