# Arc14 · Book promotion and paired delivery

December 22, 2026, Central time. The compiler on `release/0.6.x`
remained at [5b895dcd](https://github.com/lykn-lang/lykn/commit/5b895dcd23c02cd6c585ded44525483c4b51ed63).
Its [integration receipt](../../slice03-producer-boundaries/artifacts/compiler-integration/README.md)
records the successful six-job push run.

Book `main` advanced three commits by fast-forward from `92919b4` to
[9c769baf](https://github.com/cnbbooks/lykn/commit/9c769baf9405f0ae01360d013f4afa51acae874e).
The complete change added 175 lines across §10.8 and §14.4. Both
local and remote tips matched after deployment. Only Book `main`
was pushed. The [receipts](book.tar.gz) include both reviewers'
inputs and results, local logs, remote metadata and the initial retries.

## Before push

- On Book main, `make test-build` passed formatting, Clippy and 15
  tests. `make build-mdbook` rendered HTML and EPUB. The local EPUB
  passed `unzip -tq`.
- With the release CLI, `lykn test --docs … --fence lisp` passed
  45 enabled examples in §§5.5, 10.3, 10.4, 10.7, 10.8 and 14.4,
  with four explicit skips. §§5.2 and 10.6 passed another five.
  The initial 38-example subset is included in the 45. This was an
  arc-specific gate. No whole-Book assertion follows.
- Luna 6 High CC passed the 24 checked/stripped
  [teaching replays](../../slice03-producer-boundaries/artifacts/teaching-close/README.md).
  Its sandboxed doctest invocation needed unchanged chapter copies in
  scratch. The coordinator tested the chapters on main directly.
- Sol 6.1 High CDC reviewed the three commits and passed 16 separate
  checks. They included the error arm, capture followed by mutation,
  NaN and infinity, copied tags, conflicting payload and rejection of a
  second host read. The packet retains the first harness mistakes
  concerning frozen output and diagnostic wording.

## Published artifacts

[Workflow 51211719021](https://github.com/cnbbooks/lykn/actions/runs/51211719021)
succeeded for the exact main push. [Pages deployment 8776669609](https://api.github.com/repos/cnbbooks/lykn/deployments/8776669609/statuses)
reached success in status `25586706580` at 00:48:37 UTC on December 23.
The workflow warned that older actions declaring Node 20 ran on Node 24.
This concerns the hosted publishing workflow.

The in-app browser displayed the [expected-result lesson](https://cnbbooks.github.io/lykn/part2/chapter10/8-option-result.html#give-both-match-arms-an-expected-result)
including the `42 g` and `weight unavailable` alternatives and the wrong
numeric error. Both links worked from the copied-tag example. They went
to [captured validation](https://cnbbooks.github.io/lykn/part3/chapter14/4-interop-spectrum.html#validate-captured-reading)
and [rebuilding an applied case](https://cnbbooks.github.io/lykn/part3/chapter14/4-interop-spectrum.html#rebuild-applied-reading).
The updated infinity explanation was present.

The [rolling EPUB](https://github.com/cnbbooks/lykn/releases/download/latest/lykn-latest.epub)
was asset `924861831`, 143,764,597 bytes. The download matched GitHub's
SHA-256 `c0bc821f6fb347da520484d03527d41def74b4d1fac49acda7b2b02d01f2ada1`.
Archive validation passed. The XHTML contains the new lesson, deliberate
error, both links, matching destination IDs and the infinity note.
The rolling link can change on later pushes.
