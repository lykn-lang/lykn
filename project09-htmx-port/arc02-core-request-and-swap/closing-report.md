# Core request and swap close

Arc02 is complete for its approved scope at local source
`b1c16c1c27cc9656d3dd2fb7a31ed8cba28501ff`, compiler exact 7c61da5c.
Actual lib/htmx now performs native GET/form/basic-verb requests, source-ordered
controls and mutable request events, selected status handling, ordinary DOM
swaps and settlement, and automatic inserted-control requests. All three
slices and CR-01–05 are accepted after independent review.

The final real sequence connects a native POST form, self-target outerHTML,
settlement/load processing, nearest-surviving-ancestor completion, a second
native inserted-form action and its real GET/sibling swap. It matched pinned
upstream in ESM and actual classic delivery. The 30-action style/timing matrix
and 16-action final composition/control population are separately recorded;
BODY delegation remains source-only. Exact final no-dist and canonical gates
passed, with 1662/76 and 482 docs in the full gate, source/verification checkouts
clean and owned fixture stopped.

[CDC composition acceptance](cdc-verification.md) and
[independent whole-product review](artifacts/independent-composition-review.md)
contain the row walk, actual package/graph/IIFE checks, hashes, gate receipts
and evidence attribution. Accepted children:
[native GET](slice01-native-get-response/closing-report.md),
[request construction](slice02-request-construction/closing-report.md),
[swaps/settlement](slice03-swap-and-settle/closing-report.md).
The [retrospective](cdc-retrospective.md) and
[retained follow-ups](artifacts/full-core-follow-ups.md) preserve the remaining
work, including initial BODY load, matching-ID transition attributes, full
core API, actual SSE, useful typing/adapters, licensing, release and downstream adoption.

This is local task-branch completion, not full htmx/project acceptance or an
integration/publication/release. No separate Arc03 product work was started.

## `release/0.6.x` integration on 2026-12-14

GitHub's release branch advanced to `ba2c6d8d6760b7caae99bdbf82f8a04bbb8ec7f7`
before integration. All twelve Arc02 patches were unchanged in `git range-diff`
after rebasing the unpublished task branch. The local release worktree then
fast-forwarded to `fede5999b6b40bc4e35637e7edf95ae759445345`. The original
reviewed revision and its receipts remain the historical verification pins.

`make check` exited zero on the integrated head. The full gate covered Rust,
build and lint, 1,662 JavaScript and Lykn tests with 76 steps, and 482
documentation checks. The generated `mod.js`, `runtime.js`, and `browser.js`
matched the hashes from the browser-reviewed candidate. GitHub accepted the
release branch fast-forward from `ba2c6d8d` to `fede5999`.

All six jobs passed at that exact head. The workflow ran lint, the Rust/JS/Lykn
suite, documentation tests, Rust integration tests, the publishing pipeline
tests, and the bundle-size check.
[GitHub release CI](https://github.com/lykn-lang/lykn/actions/runs/49306720638)
