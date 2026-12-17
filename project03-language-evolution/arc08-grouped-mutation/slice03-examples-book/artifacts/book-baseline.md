# Book mutation fixtures and original baseline

The coordinator built the original Book at
`a83053c500fed491f9fe17c513179dd235c55ac9`. The native CLI from Lykn
`124945c1fa4e97d4cd25981ed5a0ddd17e6d7afb` and its built packages ran 457
Book doctests with no failures. The normal Book build produced HTML and EPUB
using mdBook and mdbook-epub 0.5.4 and Mermaid 0.17.1. `unzip -tq` passed.
The Mermaid version warning is present in the baseline.

The independent runtime parser fixture extracted the Lisp fences from Chapter
36's `2-the-ir.md` and `3-parser.md` in order and appended:

```lykn
(console:log (JSON:stringify
  (parse-markdown "# Title\n```text\nhello\n```\n")))
```

The original Chapter 36 listing rejected expression receivers. The corrected
probe used named heading markers, supported receiver call syntax and the
nullary `Empty` value. It yielded:

```json
[{"tag":"Heading","level":1,"text":"Title"},{"tag":"CodeBlock","language":"text","code":"hello"},{"tag":"Empty"}]
```

The browser fixture loads the actual Chapter 38 renderer as a Lykn-compiled
module and calls its exported `render` on one entry. The input is `check42`,
`https://example.test/<strong>literal</strong>`, and seven clicks with no error.
The page contains the usual `#error` and `#entries` nodes and loads no application
backend. The original in-app result contained one row, an anchor with
`href=http://localhost:8080/check42`, `target=_blank`, `class=code` and text
`check42`, the visible literal URL, a `7 clicks` counter and a `Copy` button.
There were zero parsed `strong` elements.

The in-app candidate rendered the same values for all inspected DOM fields,
including one row and zero parsed tags from the literal URL input. The
original and grouped Lykn listing digests differ
(`3037cde4489ce0199eda6ef4398f38872ae5afc2fefc13defb13ee5482dd6dc1` and
`0d40b6427d34c6fe8d60ee3d1798ab3c9608f65615285ed6f00a7c91b9d4079a`).
The compiler emitted byte-identical JavaScript for their render modules,
SHA-256 `e8eb61d325777ba9858053a67f6322708858dd108f39ffbd54a050e4131fda5e`.
