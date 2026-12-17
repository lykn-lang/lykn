# Upstream reference

The current compatibility baseline for the v4 development subset is htmx
`4.0.2`, source commit
`b3ad39a947fe6ee48dd5e9958959e24964dac430`. Its contract was read from
`src/htmx.js` and `src/htmx.d.ts`; the actual package comparison uses the
unchanged `dist/` assets from that checkout. This Lykn package does not copy
those compiled assets.

The previous v2 implementation referenced source commit
`fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`. That pin remains historical
provenance only; no v2 result establishes v4 compatibility.

Pinned upstream notice, verbatim:

```
Zero-Clause BSD
=============

Permission to use, copy, modify, and/or distribute this software for
any purpose with or without fee is hereby granted.

THE SOFTWARE IS PROVIDED “AS IS” AND THE AUTHOR DISCLAIMS ALL
WARRANTIES WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES
OF MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE
FOR ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY
DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN
AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT
OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
```
