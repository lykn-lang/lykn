# M1 consumer promotion · December 23, 2026

The Operator requested the [accepted pair](closing-report.md) on
release/0.6.x and Book main, full verification, ordinary pushes and
successful exact-commit CI before M2. This includes the Book's usual
Pages deployment and rolling latest EPUB. No planning or registry push.

Autonomous Mode uses Luna 6 High CC for the Book tooling, rendering
and source checks. Separate Sol 6.1 High CDC independently verifies
the promoted compiler and Book inputs, installed consumer evidence,
failure controls and real outputs. The coordinator owns Git, local
release gates, publication checks and the planning tree. Use separate
scratch areas under target/promote-m1-consumers in the release worktree.
The implementation remains on the reviewed private branches.

Use Lykn for all authored helpers, scripts, orchestration, validators,
evidence processing, JSON and command construction. No Python execution
is permitted. No Ruby, Fennel, hand-written JavaScript tooling or other
substitute. Use shell only for direct invocations and simple filesystem
lifecycle. Ordinary product code and tests keep their existing languages.
Observe AGENTS.md, the collaboration framework and relevant guides.
Keep failed attempts. No Git writes, network, licence changes, Node,
npm or new dependencies by delegated contributors.

## Published receipts

| Branch | Fast-forward | GitHub result |
| --- | --- | --- |
| Lykn release/0.6.x | 86eccc36 to [c73f176c](https://github.com/lykn-lang/lykn/commit/c73f176c0fe09787fede2147f5f4ef2cf97b6741), four commits | [Six jobs passed](https://github.com/lykn-lang/lykn/actions/runs/51373643952) |
| Book main | 4f85bf6 to [e95e09c](https://github.com/cnbbooks/lykn/commit/e95e09c00827c914e44ae323ab79a54f1338d279), two commits | [Build and deploy passed](https://github.com/cnbbooks/lykn/actions/runs/51373650917) |

Both clean heads matched upstream before integration and remote ancestry
was refreshed again before explicit pushes. No merge commit, rebase or
force push. The first CLI watch flag was unsupported. The normal watch
and full run records verified both exact heads before M2 opened.

[Local and hosted receipts](artifacts/promotion-consumers/lead.tar.gz)
SHA-256 `e9b5de008fcaefff1f5663d13791180417ae79735978017332f02dd8f1ecbb22`.
From the two checkouts verify lead/actual-compiler.sha256 and
lead/actual-book.sha256 with shasum -a 256 -c. All 41 and two changed
paths match the accepted pair. Formatting, make check, make test-publishing,
bin/lykn dist, bin/lykn build --browser and make bundle-size-check passed.
Use Deno 2.7.7 for the latter two. Recheck lead/products.sha256 after
building. All 17 product checks passed. The two gzip sizes remain
114,624 and 124,199 bytes. The ordinary limit remains 114,688.
The full gate includes 123, 297 and 1,479 Rust unit tests, integration,
1,953 JS and Lykn tests with 121 steps and 500 documentation checks.

[Book checks and independent replay](artifacts/promotion-consumers/review.tar.gz)
SHA-256 `a6afcacaed81f6d6942ed3c9e210f3c6f585d8968cf108c6f084b97f7bd34c7d`.
See cc/cc.md and cdc/review.md. Regenerating cdc/summary-final.json
with summarize-final.lykn in the extracted cdc directory reproduced
the accepted summary byte for byte. Reuse the [original fixtures](slice04-imported-consumers/replay.md)
and rebuild packages. Native 54 per mode, 15 authority checks, nine
runtime cases, Public 146 and 16 runtime cases, plus strict clients
and 12 expected errors per native mode all passed.

The Book passed 15 tooling tests, HTML and EPUB. From Book root the
unchanged Chapter 29 provider snippet cannot resolve testing (537/538).
Run bin/lykn test --docs with the absolute Book src and --fence lisp
from the compiler root to resolve its macro project. Both independent
and release-root sweeps passed all 538, with 36 contextual skips.
No example changed for this difference.

Pages deployment 8795920156 identifies the exact Book commit. The
[lesson](https://cnbbooks.github.io/lykn/part3/chapter16/6-module-design.html#one-receipt-two-names)
and [Chapter 34](https://cnbbooks.github.io/lykn/part7/chapter34/2-bundle.html)
passed checks on both Pages and the rolling EPUB. Asset 928922312
passed ZIP checks and matched GitHub SHA-256
`7580935c02d54e8841efb0d700916fae9b16443413d6d2c331ba9f81eae88c4f`.
The first local verifier counted seven lesson blocks. It stopped on
the actual eight. The corrected verifier compares all eight and five
Chapter 34 markers. The archive omits the binary asset. From extracted
live run lead/published.lykn with the absolute Chapter 16.6 source.
The hosted action deprecation warning did not prevent deployment.
