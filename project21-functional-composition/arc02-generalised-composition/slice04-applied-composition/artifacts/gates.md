# Verification and replay

[Authoring](authoring.tar.gz) · [Lead delivery](delivery.tar.gz) · [Application](trace.md) · [Original regressions](typed-boundaries.md)

| Local candidate | Commit | Tree |
| --- | --- | --- |
| Language | 274e9c35d734988a167e1e8d520b60c640336cf0 | 0d3e0aa358628fba3f8fc2781e82d5753a6a5f80 |
| Book | 39b85e5af6c746000ce2564e717ec6519ab36784 | 3230bdf9a4bebd80b4ef6333fba808ad5076330e |

The language changes comprise nine example and manifest paths at
9298e3a2 plus Guide 06 and the Lykn skill. The first make check stopped
at four references to uncommitted paths. Commit the targets before
running that check. No allowlist change. The full second run on
the candidate passed 2,503 Rust tests in 71 groups, 2,030 JS and Lykn
tests with 121 steps and 504 documentation tests. The committed citation
gate passed on 66 documents. All seven changed Lykn sources passed
format checks. Pinned Deno 2.7.7 measured 121,410 gzip bytes. Retain
the astring export warning and the compiler's unused-binding warnings.

The dedicated Guide 06 run passed 42/42. Stage fs using Guide 19
with the exact release binary and approved native esbuild 0.25.5.
The skill import is relative to the skill directory. Running the skill
from the project root failed block 1 despite an existing fs delivery.
From skills/lykn, `../../bin/lykn test --docs SKILL.md` passed 13/13.
The detached clean checkout reproduced all 24 example outcomes. The
documented producer, check, consumer and run commands succeeded from a
fresh directory. No generated files were added to the task branches.

## Book

The first CC build could not resolve a remote licence image. The lead
retried the full build with network access. The first rendered chapter
had a stale .md destination in EPUB and mistakenly called an array
length. Runtime checks caught the latter on every route. After the
shared correction, the lead separated the trace from a later independent
identity test and added the four-form comparison. Final `make test-build`
passed format, Clippy and all 15 tool tests. `make build-mdbook` produced
HTML and EPUB. ZIP integrity, the new link, the table and the trace
were checked in both formats where applicable. Inspect the final
rendered chapter captures in gates. Build 03 matches the committed Book.

From the compiler worktree, `bin/lykn test --docs "$BOOK/src" --fence lisp`
passed 558/558. From the Book alone 557/558 passed. Chapter 29 block 1
still cannot resolve testing (D-2612-BK29). This is the previously
recorded [standalone limit](../../../../project21-functional-composition/arc01-reusable-typed-functions/artifacts/s05-teaching.md).
All five new fences were separately compiled and executed on four routes.

## Regrade

From the extracted lead delivery run
`deno run --no-config --allow-read=expected-counts.txt,data grade-delivery.js`.
It verified 84 observations including 24 clean reruns, 24 development
runs, 16 comparison outcomes and 20 final Book outcomes. The equality
and output checks do not replace inspection of the independent scorer.
Use read4 for final Book evidence. Earlier readbacks, logs, generated
code and the two task patches remain available. The CC packet omits
binaries and the intermediate HTML-only build. The final authored
and lead-refined texts differ. Use the committed versions for review.

SHA-256 of authoring is
`9f4fc17a118825eb7aed99363acaec7e0c2986a0696e4d9317c3fffd157d2e4e`.
SHA-256 of delivery is
`90e33bccc6b651e072df565ee136783725e27f68b07d5e4b50f4fa2a289df794`.
