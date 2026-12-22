# S03 paired Book replay

The Book branch `codex/p03-a14-s03-producer-boundaries-book` at
`c4db3d105cb7c9ab68a7cc4027031af7a4cceb13` contains `c4985f3` and
is two commits ahead of Book main `92919b4`. Only §10.8 and §14.4
changed. Both local refs matched their respective remote refs.

The compiler branch `codex/p03-a14-s03-producer-boundaries` at
`db0b325e6cdd821fddaead29c1c994a43cb817e8` supplied the release-mode
CLI. Its SHA-256 matches the two recorded builds at
`bdd97bb41f9ec4a3d57e710f1ca705c21195539213d00758e5ff991b9bef7b70`.
From the paired Book worktree, set `cli` to that binary and preserve
Deno's dependency cache while isolating the native compiler cache.

```sh
"$cli" test --docs src/part2/chapter10/8-option-result.md \
  --docs src/part3/chapter14/4-interop-spectrum.md --fence lisp
make test-build
make build-mdbook
unzip -tq book/epub/Lykn.epub
```

All [24 enabled fences](book-restart-fences.log) passed. The four
explicit skips in §10.8 are blocks 4, 6, 8 and 10. Book tooling passed
format, Clippy and 15 tests. The first render could not resolve the
Creative Commons badge host in the sandbox. The network-enabled retry
completed with mdBook 0.5.3 and mdbook-epub 0.5.2. The EPUB passed
the compressed-data integrity test.

Both HTML and EPUB contain the links from the copied-tag lesson to
`../../part3/chapter14/4-interop-spectrum.html`. The destination
contains both fragment IDs, `validate-captured-reading` and
`rebuild-applied-reading`. Live navigation remains unverified for
this revision. The in-app browser rejected the local file URL before
opening a tab.

## Independent execution

Sol 6.1 High checked the three new examples and three additional
inputs using native checked and stripped compilation, strict Public
and the browser compiler API. Each used the ordinary producer and
the selected frozen outer. The first runtime attempt lacked a
`project.json`, so all 40 runnable cases failed to load the project.
The retry used the empty project object described earlier in §14.4.

The [48 observations](book-restart-runtime.log) include 40 successful
executions and eight expected rejections. The authentic case printed
`some 7`, its shallow copy `outside value`. The concrete reading
accepted zero and rejected a string, NaN and null. The applied reading
printed `0 g` or `7 g` for numeric inputs and `invalid measurement` for
a string or NaN. Stripped native output retained the explicit type and
NaN guards. The applied example read `host.grams` once.

The eight rejections are the four applied inputs on Public and browser
under the [selected frozen profile](restart-reconstruction/README.md#frozen-profile).
This reproduces the existing limitation. These rows do not establish
support for the applied example on those two routes.
