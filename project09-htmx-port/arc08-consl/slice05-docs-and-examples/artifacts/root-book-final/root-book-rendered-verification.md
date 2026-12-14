# Root Book rendered and executable evidence

Observed 2026-12-14 CST. Exact committed Book candidate
`f6fc842f3c37d8147070f03c507c29d01e908c54`, tree
`e40e3cd4183737ed09417c8e36bd6903cf9692ec`, parent
`cacd66086fc08e7d9f76d19372110649120d1dc7`. Source worktree
`/Users/oubiwann/lab/cnbb/lykn-project09-arc08-slice05` clean, both
physical coauthor trailers parse, and `git diff --check c76ab71 HEAD` passed.

The independent reviewer's actual original-config mdBook output is
`/private/tmp/lykn-p09-s05-source-review.1mjylJ/book/target/review-f6fc842`. Root inspected its HTML and EPUB files directly:

- The rendered Installing page has `#using-the-local-lyknconsl-package` and the
  real local bare-package mapping `./target/consumer/package/mod.js`.
- The rendered Browser page has `#production-compiled-esm` and
  `#which-to-use`. Its shell block creates `dist/` before compiling
  `app.lykn`. Its printed HTML shows the mapped copied package and places the
  import map before the module script. It distinguishes the HTML map from
  `project.json` and the no-import development shim.
- The six new setup references use clear chapter/section names across
  Installing, First Program, Browser, DOM Selection, and Events. The EPUB
  TOC exposes the real archive HTML pages for Installing and Browser, and the
  expected heading texts and import-map recipe are present in those pages.
  The affected EPUB pages contain no new `.md` hrefs targeting those two
  chapters. `unzip -tq epub/Lykn.epub` exited 0.

The earlier candidate's EPUB referred to `.md` entries that did not exist,
and the renderer omits generated heading IDs there. The same broken internal
Markdown link convention is observable on the untouched `c76ab71` EPUB.
The Book now uses navigable named references at the new sites, and existing
systemic EPUB rendering behavior stays tracked separately.

## Executable excerpt reconciliation

The actual final Book's Hello World and typed greet fences were extracted with
Git and byte-compared to the inputs previously executed with the exact
promoted release `7fb021a3` CLI in a fresh staged consumer. Both exited 0 and
printed exactly `Hello, World!` plus newline. Actual emitted Hello JavaScript
matches the displayed JavaScript exactly. The typed greet display matches
the actual emitted JavaScript apart from two blank lines. The examples select
the same copied `@lykn/consl` module `cabc519a…468f`.

The exact final Browser Lykn source matches the previously executed
`app.lykn` excerpt byte for byte. Compiling that excerpt in a fresh consumer
without `dist/` initially failed as documented in the pre-correction review.
`mkdir -p dist` followed by the actual CLI compile exits 0; Deno executing
the resulting ESM through the copied staged map prints exactly
`Hello from compiled ESM`. The actual in-app execution evidence for this
package/compiled module route is the separately retained contracts result.

The Book branch has not been promoted to the Book's main branch or pushed.
