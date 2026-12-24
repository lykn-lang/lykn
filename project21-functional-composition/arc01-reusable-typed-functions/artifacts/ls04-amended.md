# Exact local signatures and the temporary 120 KiB limit

[Functional input](ls04-functional.md) · [Previous trial](ls04-final.md) ·
[Decision](../slice02d-local-signature-size/cc-prompt-budget-policy.md) ·
[Review](../slice02d-local-signature-size/cdc-verification.md) · [Packet](ls04-amended.tar.gz)

Release 4d6dcb27 retains its original check. On the callback branch,
33587bde updates the cap and 0c440763 adds local signature checking.

```lisp
(func answer :args () :body
  (bind offset 2)
  (bind (:function (:number) :number) step
    (fn (:number n) (+ n offset)))
  (step 40))
(console:log (answer))
```

This prints 42. Exact evidence follows a plain local alias. An invalid
argument fails before execution even when assertions are stripped.
Grouped bindings and let preserve the role of a generic initializer
in either slot order. An erased offset cannot prove finite arithmetic.
LS-05 and LS-06 remain open. This does not settle ordinary return
inference or complete the teaching review or parent slices.
The six outstanding observations describe two programs. A contradictory
ordinary return annotation escapes static rejection on four routes. A
skipped call inside a module-level host argument escapes native checking
in both modes. LS-05 also retains the broader :any and scoped let result
questions. LS-06 covers the example, Guide 06, authoring skill and Book.

| Stage | Raw | Minified | Gzip | Cap | Outcome |
| --- | ---: | ---: | ---: | ---: | --- |
| Functional | 843,202 | 389,119 | 114,941 | 114,688 | failed by 253 |
| Last trial | 840,202 | 387,755 | 114,734 | 114,688 | failed by 46 |
| Policy only | 840,202 | 387,755 | 114,734 | 122,880 | passed |
| Original classifier restored | 840,229 | 387,757 | 114,735 | 122,880 | passed by 8,145 |

Duncan declined the extra split and approved 120 KiB temporarily.
Only budgetKiB changed in the script. The historical 27,906-byte reference,
Deno 2.7.7, toolchain and strict greater-than comparison remain. Restoring
the original classifier cost one byte on this input. The final compiler
is 49 gzip bytes larger than the pushed release.

The table uses the callback worktree. DD-37 finds its source by Git root.
The first lead runs in nested exports measured the parent worktree.
This matched the frozen input except during the policy-only reconstruction,
which picked up the restored classifier. The wrong-root log is retained and
excluded. The lead repeated the measurements with the callback GIT_DIR
and each export as GIT_WORK_TREE, verifying the root first. Raw counts
varied with export paths. All minified and gzip results matched, including
114,734 on the policy-only reconstruction. A missing command separator
also interrupted capture after creating that export. The lead reran the
patch and source checks before freezing the final input.

## Verification

The full make check passed 2,465 Rust tests across 70 groups
with none ignored or filtered, 1,976 suite tests with 121 steps and 501
documentation tests. All 13 file digests matched,
as did the package and embedded trees. The committed patch matched the tested input exactly and the
post-commit citation check passed for 66 documents.
A fresh cache and matching CLI met all 464 local conditions. The 548 earlier
results differed from release only as [expected](ls04-iterations.md). Adding
48 callable cases yields 1,060 records. These match the functional input and
last trial, including emitted JS and diagnostics, normalizing only the replay
directory in stacks. The 16 private controls retained their expected behavior.
The 48 catch and 30 label snapshots and 375 label-order comparisons matched.

Packet SHA-256 `5313ec7c14da2062f4dae200a349813bb1533bea0453929d84a673a5e43c739b`. The patch against 4d6dcb27 is
`15b5238e8bfb3c1dd773eae3de2e5b4fcfd0dfebd0eb45a84606f805d2a7de06`.
The final CLI digest is
`4a1a3638e566cf377fed5176b67c9ffd0a33d4d149a1e8547ec71b3383e875d9`.
Extract [iterations](ls04-iterations.tar.gz), [functional](ls04-functional.tar.gz),
[last trial](ls04-final.tar.gz) and [amended](ls04-amended.tar.gz) together.
Use D from the functional receipt. The lead repeated these comparisons
after extraction and matched the captured logs.

```sh
deno run --no-config --allow-read=ls-amended local-full.js ls-amended
deno run --no-config --allow-read=lexical,ls-amended compare-full.js lexical ls-amended "$D/lexical" "$D/ls-amended" baseline
deno run --no-config --allow-read=ls-functional,ls-amended compare-size.js ls-functional ls-amended "$D/ls-functional" "$D/ls-amended" exact
deno run --no-config --allow-read=ls-final,ls-amended compare-size.js ls-final ls-amended "$D/ls-final" "$D/ls-amended" exact
cmp ls-functional-labels.log ls-amended-labels.log
cmp ls-functional-projection.log ls-amended-projection.log
cmp ls-functional-order.log ls-amended-order.log
```
