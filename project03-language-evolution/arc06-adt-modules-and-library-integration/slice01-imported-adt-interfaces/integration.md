# Integration record · December 22, 2026

[Candidate](review-candidate.md) and [correction](correction01.md) remain
private. The base is the C2 pair pushed and verified earlier in this
session. Each source path is linear. No release, package or deployment
action is part of this review.

| Product | Commit | Verification focus |
| --- | --- | --- |
| Compiler baseline | `5ddf0e405e4b9738146d3cb3ae55472082373c78` | No v1 reader or nominal imported patterns |
| First candidate | `c4e4051630803d1fddce650e6d2e5d6a15a444f6` | Existing gates and new v1 tests pass. Two additional observations fail |
| Correction 01 | `404ce3c03b9cd7f899a3207917a6de241698770b` | Static routes, current owner selection and reachable subgraphs |
| Visibility | `69e8977c` | Explicit declaration exports and three negative name checks |
| Correction 02 | `3f20af81d561e7ef2c2dbd95220ccd976eb640cb` | Nominal private fields, strict TS and Public parity |
| Book | `4f85bf6b2d4ea469b4044d8da1c93205214bef48` | Chapter 16.6, Match through a renamed import |

## Reproduction

Use a dedicated checkout with the recorded toolchain. Run `make
fresh-artifacts`, `bin/lykn dist` and, under pinned Deno 2.7.7, both
`bin/lykn build --browser` and `make bundle-size-check`. Use Deno
2.9.6 for `make check`, `make test-publishing` and the lesson. Allow
the Rust harness to start Deno. Never suppress freshness checks. Verify
the pinned CLI, classic bundle and the six affected lang files in each
of source, embedded, build and dist after tests.

The first complete run passed 1,450 library and 297 CLI unit tests,
1,921 JS and Lykn tests with 121 steps, 499 docs tests, publishing tests
and six Chapter 16 fences. Its initial 156 independent Public, browser,
dist and classic observations passed. Separate native processes produced
three successes and three failures on the same two installations.
An ordinary named reexport escaped native route validation. In Public
the kernel spellings bypassed it. The first candidate was withheld.

The correction measured 114,073 bytes gzipped. It added 57 bytes to
the review candidate. The temporary 112 KiB hard cap leaves 615 bytes.
This is compiler overhead and does not describe application size.

Correction 01 passed 1,452 library and 297 CLI unit tests, 1,922 JS
and Lykn tests with 121 steps, 499 docs tests, the publishing pipeline,
six fences and the 26 product checks. The first independent correction
replay recorded 164 JS reader and 42 native controls with no mismatches.
Separate TypeScript work then exposed [private field issues](correction02.md).

Correction 02 measured 114,091 bytes on the same gate. That is 4,005 bytes
above C2 and leaves 597 bytes under the approved 114,688-byte ceiling.

Final `make check` includes 122 umbrella, 297 CLI and 1,455 library unit
tests, CLI integration tests, 1,923 JS and Lykn tests with 121 steps and
499 documentation checks. Publishing tests and six chapter fences passed.
The checker reconfirmed all 26 product hashes. Each of six source files
matches its embedded, build and dist copies. The release CLI and classic
bundle retain their staged hashes. The seven-series logs and
example-5 directory in the [coordinator archive](artifacts/lead.tar.gz)
record the final run. SHA-256
`bce9d66f46a4a77f1e785865229492b42beb1c2760c4fcabc7450b36c01f5714`.
Earlier runs are retained in that packet. The existing astring condition
warning remains. No hosted build is claimed for the private candidate.

## Teaching and file controls

Run Book `make test-build` and `make build-mdbook`. Fifteen tooling
tests passed. The HTML heading and EPUB lesson are present and the
EPUB passed archive integrity. The CLI fence check with `--fence lisp`
includes an expected failure for the consumer alone. Keep that control
and also extract the exact files from the lesson. Compile extract.lykn
in the coordinator packet with Lykn. Run its JavaScript in a fresh
directory with read access to the chapter, write access to that
directory and the chapter path as its first argument. Copy check.ts
to that directory. Run the five commands from Chapter 16.6, check
invalid.lykn with display.json and run `deno check --no-config
--cached-only check.ts`. Both candidate and correction resolve the
alias, print `3 0`, reject the altered case and pass TypeScript checks.

The forwarding form under review imports a named owner with `alias`
and exports that binding. A new value introduced by `bind` can serve
as a local alias. It cannot silently advertise a complete reexport ABI.
Use a direct type request on the producer and preserve that binding
through each forwarding module.
