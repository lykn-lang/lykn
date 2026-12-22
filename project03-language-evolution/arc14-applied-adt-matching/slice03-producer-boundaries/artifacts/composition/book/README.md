# Book verification

Book `codex/p03-a14-s03-producer-boundaries-book` at
`c4db3d105cb7c9ab68a7cc4027031af7a4cceb13` in
`.worktrees/p03-a14-s03-book`, compiler `11a59fa8` in
`lang/.worktrees/p03-a14-s03`. No Book files changed.

## Rendered navigation

Served only the fresh HTML directory on loopback using
`jwebserver -b 127.0.0.1 -p 58148 -d "$PWD"` from `book/html`.
The in-app browser loaded §10.8, “What Does a Missing Customer Weigh?”.
From “A copied tag still needs a fallback” the following clicks reached
§14.4, “The Interop Spectrum”. The reviewer returned to §10.8 between
clicks. Each URL fragment matched the active target. Both headings and
examples were visible, with the target about 58 pixels below the top.

| Link text | Fragment | Rendered destination |
| --- | --- | --- |
| Chapter 14’s boundary example | `validate-captured-reading` | Validate before reconstructing. One capture, a number test and a NaN exclusion before constructing Reading. |
| applied version | `rebuild-applied-reading` | Rebuild an applied case. The direct captured value enters Option:Some, with zero accepted and a string or NaN mapped to None. |

The narrow in-app view gives long code lines a horizontal scrollbar.
The links and destinations were readable. The earlier file URL issue
did not recur over HTTP. The local server was stopped after inspection.
The EPUB contains the same two relative links and matching IDs in
`OEBPS/part3/chapter14/4-interop-spectrum.html`. The archive passed
`unzip -tq`. This was a structural EPUB check.

## Checks and scope

From the paired Book root, use `cli` for the absolute path to the
candidate's release-mode CLI. See the [run logs](checks.tar.gz).

```sh
"$cli" test --docs src/part2/chapter10/8-option-result.md \
  --docs src/part3/chapter14/4-interop-spectrum.md --fence lisp \
  --out-dir target/s03-iteration08
make test-build
make build-mdbook
unzip -tq book/epub/Lykn.epub
```

- 24 enabled fences passed with four explicit skips. Formatting,
  Clippy and all 15 Book tooling tests passed. Renderers were mdBook
  0.5.3 and mdbook-epub 0.5.2. Rendering required the remote licence
  badge. No whole-Book fence sweep or publication was attempted.
- Recompiled [the paired driver](../../typeof/cdc/book/verify-book.lykn)
  in the compiler's `target/iteration08/book` directory with its three
  sources and two configuration files. The candidate's staged modules,
  native checked and stripped modes and both producer profiles reproduced
  the [48 successful observations](../../typeof/cdc/book/book-candidate-final-observations.json)
  byte for byte. The earlier eight rejections in
  [the restart note](../../book-restart.md) describe an older compiler.
- §5.2 describes generated keyword assertions, including NaN.
  §10.6 explains expression position and the separate coverage proof.
  Guides 00 and 05 distinguish erased arguments from a checked, local
  instance. The applied reconstruction example uses `if` to construct
  the value, then `match` to consume it. It makes no claim that an
  applied type can flow out of a match arm. Revisit the teaching
  and guides when that separate capability works.

| Produced file | SHA-256 |
| --- | --- |
| HTML §10.8 | `2465022da0309a37003a36c0762746e40b852789c2256753f393a2ca05edac18` |
| HTML §14.4 | `3b377763d6b6e207f8c4a41ef0592277f190e026f2531ae01ce0da67dd12ba4d` |
| EPUB | `26a34d47962b3c9c7a4e9f003af0206737e500eb96a66daafa4b5f7746dd97a7` |
