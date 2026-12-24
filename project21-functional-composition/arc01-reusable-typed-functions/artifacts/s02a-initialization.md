# Private expansion setup and the remaining size gap

[Previous context split](s02a-boundary.md) · [S02a ledger](../slice02a-browser-compiler-size/ledger.md)
· [Held handoff](../slice02a-browser-compiler-size/held-handoff.md)
· [Replay packet](s02a-initialization.tar.gz)

SHA-256 `81a1b79bddc22fce87eb9acf416af7d782cef6eedb398eadc7b4688fb1c462d1`.

The lead replayed the last private initialization change on top of
`27b34b68e484bf77f234d63f5a9dd6c7d335e2ef` in codex/p21-a01-callbacks.
The two cumulative patches are separate snapshots. The worktree retains the
corrected snapshot as work in progress. Neither patch is on release/0.6.x.

## Measurements

| Input | Gzip bytes | Bytes over 112 KiB |
| --- | ---: | ---: |
| [Functional](s02-functional.md) | 115,097 | 409 |
| [Rebased refactor](s02a-rebase.md) | 115,023 | 335 |
| Inspector methods separated | 114,917 | 229 |
| Producer record separated | 114,824 | 136 |
| Private initialization separated | 114,751 | 63 |
| After M6 and JSDoc correction | 114,751 | 63 |

Both final official DD-37 runs exited 2 on pinned Deno 2.7.7. Each
measured 842,975 raw and 389,075 minified bytes. Independent diagnostic
runs at the same pin reproduced all lengths. Direct comparison of the
two minified buffers and the two gzip buffers showed byte equality.
The experiment saved 73 gzip bytes in this step, 346 overall. The default
browser compiler is over budget. Keep RF-02a open.

## Validation

The first integrated check stopped at the embedded compiler test M6.
The selected suite actually passed 109 tests with six steps. The guard
still expected 108. The new private-entry case takes the context file
from 30 to 31 and the exact total to 109. The corrected assertion retains
the zero-failure requirement. The other change relocates and updates the
preparation comment in both copies. See check-private.log for the failure.

Corrected make check passed build, lint, 2,450 Rust tests across 70 groups
(none ignored or filtered), 1,973 suite tests with 121 steps and 501 docs.
The committed cited-path check passed on 27b34b68 (66 documents).
The lead unpacked the 362-entry packet onto a fresh export, reapplied the
patch and verified all 11 identities, full mirror equality, the 144-case
oracle and all 380 comparisons against the prior archive from that new path.

The lead verified mirror equality and built a fresh staged package tree
from a clean export with all 11 corrected file hashes. The matching CLI
SHA-256 was `0e01614f1977b5b32e239e8c823c16a5088cb15ebb24c5535268d6516b68b035`.
All 25 focused tests passed. Comparison against the functional input found
zero changes across 144 inventory, 156 supplemental and 80 scope records.
The inventory includes 40 compile rejections, 31 runtime failures and
73 completions. Supplemental checks retain 120 matching stored slots,
20 differences among 24 ordinary-function observations and 12 exploratory
results. Equivalence preserves the known gaps. Keep ST-04 open.

## Replay

From a clean archive of the named source base, extract the packet and
copy stored-functions.lykn into examples/surface/. Apply corrected.patch
with patch -p1, verify corrected-all.sha256 with shasum -a 256 -c and compare
packages/lang recursively with crates/lykn-lang/embedded/packages/lang.
Use a separate export for private.patch and private-all.sha256. Use Deno
2.9.6 and a fresh absolute XDG_CACHE_HOME for make check. Reserve pinned
Deno 2.7.7 for make bundle-size-check. The historical baseline and budget
are unchanged. The committed citation check covers the branch HEAD only.
Captured data under corrected/target can be checked independently of a
build. From corrected/ run

```text
deno run --no-config --cached-only --allow-read=target/fp-inventory --allow-write=target/fp-inventory/s02-matrix.txt target/p21-lead/check-s02.js
```

To replay the captured comparison elsewhere, extract the functional/
tree from [the previous packet](s02-functional.tar.gz) beside corrected/.
From their parent, run the following command. The final two arguments
name recorded prefixes for normalizing stack traces only. Reads stay
local. Use compare-refactor.js with absolute paths for fresh captures.

```text
deno run --no-config --allow-read=functional,corrected compare-captures.js functional corrected /Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks/target/p21-lead/functional /Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks/target/p21-lead/corrected
```

## Next design review

There are two separate costs. A smaller private interface may buy back
a few more bytes. The [adapter review](../slice02a-browser-compiler-size/artifacts/private-adapter-assessment.md)
recommends giving only the same-module, non-exported factory direct access
to existing maps. Keep the live seal check, trusted identity and exact
inspection results. No maps should escape through a context or collector.
Leave imported-name and producer preparation alone in that experiment.

For the next meaningful reduction, study local binding installation
before extending ST-04. In the corrected expander-core.js, inferExpression
(lines 4316–4372) and checkValueTree (5310–5352) each handle do/bind and
let. All four iterate over bindingNamesInPattern, assign a fact only to
a single atom and track numeric literals known to be finite. The existing
isSymbol predicate checks exactly that atom condition. A shared operation
could install an already computed fact and its finite evidence for each
site, leaving the following decisions in their current callers.

- Compute and check the initializer at the same point, exactly once per
  existing visit. Keep the callable alias lookup and shadowing in validation.
- Preserve the inferred let's explicit any exclusion. Do-bind inference
  also tracks unproved names and arm payloads through invalidation. Those
  transitions do not apply to every caller.
- Keep branch copies, abrupt exits, annotation removal and diagnostics
  unchanged. Measure each change against the corrected input separately.
  Recheck the 380 outcomes and the exact pinned gate. A mismatch requires
  review even if the new result looks like an improvement.

This is a proposal. Neither idea has a measured gzip saving. Do not infer a
reserve for S02b from the 63-byte deficit. ST-04 needs a separate behavior
change with positive and negative controls after S02a.
