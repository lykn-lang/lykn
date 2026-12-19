# Project15 release integration and Project07 handoff status

Integrated and independently accepted on 2026-12-19. Both published
commits completed their exact-SHA GitHub Actions workflows successfully.

| Repository | Previous remote tip | Integrated and published tip | CI |
| --- | --- | --- | --- |
| Lykn `release/0.6.x` | `44630d6c93f9e0a162894435f075a72b386a495e` | `746202caef35ea18e27a3a20d7bff6b9fd4a3076` | [6/6 jobs passed](https://github.com/lykn-lang/lykn/actions/runs/50462277525) |
| Book `main` | `56ccd982b6496b936205dbc4351da780d147253c` | `33abd0697ae2aba797a30240b2accbb018ab1ee6` | [Build and deploy passed](https://github.com/cnbbooks/lykn/actions/runs/50462275900) |

Both local integration worktrees were clean. The remote tips were
fetched before integration and again before push. The release range
added 17 commits and the Book range added five, with zero merge commits
in either range. Book main first fast-forwarded its 11-commit remote
catch-up. Both normal pushes succeeded. Neither integration needed
a rebase. A final fetch after green CI confirmed local and remote tips
exactly match the table. The Book workflow built and deployed the site;
its rolling [latest EPUB release](https://github.com/cnbbooks/lykn/releases/tag/latest)
has the `lykn-latest.epub` asset. The two optional core packages remain
local-stage version 0.0.0; registry publication was outside this integration.

## Independent validation

Both reviewers were fresh independent Sol 6.1 High contexts. The root
owned reference mutations and publication; the reviewers performed
the assigned independent tests in separate worktree/scratch leases.

- [Release CDC report](cdc-release-integration-verification.md):
  full canonical check passed (1,818 JS/Lykn tests, 121 steps, 491
  documentation tests and all Rust suites), bundle 85,879 gzip bytes
  within the current 90 KiB budget, publishing tests, selected
  manifest stage and all four Project15 harnesses passed.
- [Book CDC report](cdc-book-integration-verification.md):
  15 tooling tests, 484 executable fences, 29 contextual skips,
  HTML and EPUB render, actual filesystem producer, literal
  compilation, permission and file-byte controls all passed.
- The first source gate and two Book operations encountered
  environment restrictions. Unchanged authorized retries succeeded;
  initial receipts are retained alongside the successful replays.
- The release build's measured compiler hash is
  `5ae76aebb3c903d8bef7273d5be41614a35d36c72222e4a93aa29fa7efe38851`.
  The accepted task build used a different hash; no reproducible-build
  identity is claimed. Both new reviews executed the measured release
  compiler with exact source provenance.
- [Exact hosted CI job receipts](hosted-ci-results.json).

Retained raw evidence:

| Packet | SHA-256 |
| --- | --- |
| [Release proof](release-integration-proof.tar.gz) | `ee667d5717fa40d30e231ebee79a99d47e89b64641fd425c40bb2ab18f62d217` |
| [Release proof contents](release-integration-proof-contents.txt) | `a0c73a27664ec4a64a191a38c99826528677e60fa2942ddc62c4826ef108a2d6` |
| [Book proof](book-integration-proof.tar.gz) | `659b2128b6026425935f37be8bcb9dd1025a0199401ae4ce68c2cfa15a94e988` |

## For the JSON/YAML conversation

Return to Project07 with the [original reviewed handoff](../project07-handoff.md).
It describes the delivered macro imports, typed option contracts, local
companion producer, exact examples, and JSON file-operation workflow.
Use the updated source pin above as the release source baseline, fetch
latest before starting new work, and measure the actual local compiler
digest when invoking the producer.

The integrated release worktree on this machine is
`/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`. Its freshly validated
`target/release/lykn` and `bin/lykn` had the digest above. Example
`SOURCE_ROOT`/compiler definitions in the original handoff identify the
historical task checkout; the release checkout and its measured digest
are current alternatives. The source pin and approved esbuild pin
remain the same. Re-stage through the producer before consumers use the
local macro import. Project07 retains ownership of JSON/YAML library
design, ADT/module trials and library-specific acceptance.
