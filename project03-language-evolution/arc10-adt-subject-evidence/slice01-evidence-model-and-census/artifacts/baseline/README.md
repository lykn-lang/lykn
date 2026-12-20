# Independent CLI baseline

2026-12-19 on lang release/0.6.x `746202caef35ea18e27a3a20d7bff6b9fd4a3076`
and Book main `33abd0697ae2aba797a30240b2accbb018ab1ee6`.
Clean pinned clones, Rust 1.97.0, locked debug build of lykn-cli, Deno
2.9.6. CLI SHA-256 `99f504b2887d1ad5e71caed425a2b1013b7804c72fdf2ce0b670b95910b73f0a`.
The release project build and dist passed, including lib/htmx.

| Population | Success | Rejection | Total |
| --- | ---: | ---: | ---: |
| Tracked .lykn and .lyk, real check | 387 | 43 | 430 |
| Source documentation, compile | 473 | 8 | 481 |
| Source documentation, compile-fail | 1 | 9 | 10 |
| Book, compile | 467 | 6 | 473 |
| Book, compile-fail | 1 | 8 | 9 |
| Book, continue | 2 | 0 | 2 |

The extractor read 409 documents and classified 1,021 blocks. 43 skips
and three fragments have no separate compiler input. The remaining 975
produced 944 successes and 31 rejections. This is a cold CLI baseline,
including negative fixtures. It does not certify the documentation test
suite or execution. [Exceptions](rejections.json) retains every rejected
ID plus every compile-fail ID. Two compile-fail inputs compile on this
route, guide 01-core-idioms block 51 (anonymous function in a prototype
assignment) and Book 15.6 block 2 (array rest before the last field).
Neither contains a match. Preserve these
observations when comparing changes. A pre-existing failure is neither an
Arc10 regression nor automatic evidence of an intentional negative.

## Reproduction

Use [S26 tooling](../../../../arc01-compiler-semantic-integrity/slice26-explicit-any-match-fallback-census/artifacts/tooling/)
on a Mac with Git at /opt/homebrew/bin/git and shasum at /usr/bin/shasum.
Use absolute paths for the language clone S, Book clone B, release CLI L,
tooling P and scratch directory A. Set H to this baseline directory.
Keep scratch outside the two clean clones. The source selection is all
tracked Lykn files, including tests and lib/htmx. The docs selection is
README, guides, surface/kernel examples and Book src Markdown/HTML,
using lykn tags for language docs and lisp plus lykn for Book.

```sh
mkdir -p "$A/target"
cd "$S"
"$L" compile "$P/make-population-doc-request.lykn" -o "$A/target/doc-request.js"
deno run --no-config --allow-read="$S,$B" --allow-write="$A" --allow-run=/opt/homebrew/bin/git "$A/target/doc-request.js" "$S" "$B" "$A/target/doc-request.json" "$A/target/population-doc-report.json"
LYKN_S25_DOCTEST_REQUEST="$A/target/doc-request.json" cargo test --locked -p lykn-cli --bin lykn s25_extraction_request_report
"$L" compile "$P/source-cli-baseline.lykn" -o "$A/target/source-cli.js"
deno run --no-config --allow-read="$S" --allow-write="$A" --allow-run=/opt/homebrew/bin/git,/usr/bin/shasum,"$L" "$A/target/source-cli.js" "$S" "$L" "$A/target/source-cli.json"
cd "$A"
"$L" compile "$H/sweep.lykn" -o target/sweep.js
deno run --no-config --allow-read=target --allow-write=target --allow-run="$L" target/sweep.js "$S" "$L" "$A/target/base-docs" "$A/target/population-doc-report.json"
"$L" compile "$H/summarize.lykn" -o target/summarize.js
deno run --no-config --allow-read=target --allow-write=target target/summarize.js target
cmp target/rejections.json "$H/rejections.json"
```

The sweep supplies each original document parent via --source-context-path.
The exception list is a portable exit summary. New diagnostics within an
already failing input require comparing the full scratch stderr as well.
