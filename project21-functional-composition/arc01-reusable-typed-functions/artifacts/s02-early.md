# S02 · Initial browser cost and behavior

[Assignment](../slice02-stored-function-signatures/slice-plan.md) ·
[Finite offset](offsets-and-scope.md) · [Replay packet](s02-early.tar.gz)
SHA-256 `ca9568c4b58576e941e3813c3339f7c09723b040acd911f829be28f3fadd999a`.

## What the cap measures

On lang/.worktrees/p21-a01-callbacks, codex/p21-a01-callbacks from
f388e149, the pinned DD-37 check measures the minified browser compiler
after gzip. No statement about the size of a user's compiled application
follows from this result. Deno 2.7.7 with the repository's unchanged
esbuild configuration compared against 4b9546cd, 27,906 bytes.
The actual starting S01 compiler is 114,627 bytes. Hard limit 114,688.
The upstream astring export-condition warnings appeared throughout.

| Measurement | Bytes | Relative to limit | Observer |
| --- | ---: | ---: | --- |
| S01 | 114,627 | −61 | Lead |
| First Public path | 114,873 | +185 | Lead |
| Combined signature path | 114,758 | +70 | CC |
| Intermediate | 114,726 | +38 | CC |
| Shared first scan and type flag | 114,743 | +55 | Lead |
| Last scoped variant | 114,734 | +46 | CC and lead |

All over-budget measurements failed the hard gate. The final row
eliminated a redundant precheck. Its uncompressed compiler was 843,909
bytes and minified 389,603. Relative to S01 the change cost 107 gzip
bytes. The result excludes further work to support finite captures
and local uses. The numerically smallest variant is also over budget.

## Behavior at the last row

The exact staged expander matched the source SHA-256
`67c3959f462ef4b7b09e964cc5153edd0b019b44d4506230392dd0da6d2bcf67`.
The focused tests in the working tree passed 23/23 (near-public.log).
The supplemental driver used the unchanged native S01 binary. Score
**only** the two staged JS entry points for this experiment. The first
status column in near.log always belongs to native check.

- 30 top-level controls × 2 routes. 58 matched. Both routes reject
  the captured finite constant in context-by. Broad guards remain
  usable and the unsupported narrowing, unproved host call, bad alias
  and conflicting callback cases reject at source. A parser fallback
  does not count as evidence for a type rejection.
- 6 local/ordinary-body controls × 2. Both routes diagnose the wrong
  call in call-through-branch. The 10 other observations still differ,
  including a runtime-only guard in known-result and rejection of the
  binding form in local-valid. These require separate disposition.
- The remaining 3 × 2 are unscored. host and opaque use invalid js
  receivers. negative-zero exercises the distinct typed unary-minus
  boundary. The driver retains all 39 × 4 rows and earlier failures.

## Replay

In a disposable checkout of f388e149, verify the packet digest,
extract under target/p21-lead, apply only s02-near.patch for the
expander and compare the result against near.sha256. The patch
is a record of work in progress. No native implementation is in this
packet. Use the established release CLI, cached dependencies and built
workspace packages. Run the pinned DD-37 target with Deno 2.7.7 and
use Deno 2.9.6 for the observations.

```text
make bundle-size-check
bin/lykn build
cmp packages/lang/expander-core.js target/lykn/build/lang/expander-core.js
deno run --config project.json --cached-only --allow-read --allow-write=target/p21-lead/probes --allow-run=deno,bin/lykn target/p21-lead/observe.js
deno run --no-config --allow-read=target/p21-lead target/p21-lead/check-staged.js target/p21-lead/probes/observations.json
```

For captured replay give check-staged.js the retained near.json.
Its failure is expected. Extracted replay reproduced the same failure
log. The 23-test count includes CC's in-progress test. To reproduce it,
apply early-test.patch too and run

```text
deno test --config project.json --cached-only --allow-read test/forms/{parametric-callables,higher-order-calls,contextual-callback-throw}.test.js
```

No full-candidate, branch acceptance,
budget exception or release claim follows from this experiment.
