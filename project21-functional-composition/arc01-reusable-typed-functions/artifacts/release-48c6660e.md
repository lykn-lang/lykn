# LS-06 release and Book deployment

[Teaching review](ls06-composition.md) · [Replay packet](release-48c6660e.tar.gz)
· [Next assignment](../slice02e-module-stored-calls/slice-plan.md)

On December 25 local time, both clean worktrees and both upstream refs
were at the expected parents. The lead fast-forwarded each checkout
one commit. Each diff matched the reviewed patch byte for byte. Fresh
fetches before the ordinary pushes confirmed the parents again. The
remote branch tips and exact push events were then checked.

| Repository | Advance | Hosted checks |
| --- | --- | --- |
| Lykn release/0.6.x | d1c82ab8 → 48c6660eb73dc6b3134e1c3124115dc7ea485945 | [All six passed](https://github.com/lykn-lang/lykn/actions/runs/51868157154) |
| Book main | 34fc767 → bce682b97c6cbb2419fbc21693ec37aa82d0eeb7 | [Build and deploy passed](https://github.com/cnbbooks/lykn/actions/runs/51868163329) |

## Verification

* Release `make check` passed 2,468 Rust tests in 70 groups with zero
  filtered or ignored, 1,978 suite tests with 121 steps and 502 docs.
  The citation check covered 66 documents and 601 historical entries.
  Publishing checks passed 836 tests across 54 groups with 91 filtered.
  These suites overlap. DD-37 with Deno 2.7.7 measured 115,242 gzip
  bytes under 122,880. The astring condition ordering warnings remain.
* A clean release export reproduced all 1,560 observations from LS-05
  including emitted programs and known limitations. The runnable file
  printed `[42,42,"42 g"]`. The 13 skill fences passed with the staged
  fs package from the skill directory. The CLI SHA-256 matched
  `b1c59ace63c606965ce7f4b9bfffeafad68e216783c6781eb89136964d4eb734`.
* Sol 6.1 High independently verified the source and Book hashes and
  replayed 68 teaching assertions, 59 affected fences, the original
  consumer (one pass, 14 filtered), and 12 new example/initialization
  checks. Its 16 boundary records preserve the four known native misses.
  See release-48c6660e/verification.md in the packet.
* Book `make test-build` passed format, lint and 15 tests. The initial
  checkout comparison stopped on untracked Finder metadata. Excluding
  only .DS_Store confirmed identical source. Both changed HTML pages
  and EPUB chapters matched LS-06. Archive integrity passed. From
  the built compiler project all 545 Book fences passed. The prior
  standalone import gap D-2612-BK29 remains open.
* The deployed [lesson](https://cnbbooks.github.io/lykn/part2/chapter7/8-functions-as-values.html#give-a-stored-callback-one-signature)
  showed the expected heading and JSON. The [rolling release](https://github.com/cnbbooks/lykn/releases/tag/latest)
  showed the new uploaded EPUB. GitHub reported action runtime
  deprecation warnings. No versioned release or registry publish ran.

## Replay

Packet SHA-256 `b9393b257b0869e821e8e9b7e35ca355419a8afe698ab017d4aa590b4b85da81`.
Extract `five-final` from [LS-05](ls05-composition.tar.gz) and this
packet in an empty directory. The lead reproduced the CI and 26-group
comparison logs byte for byte in a fresh extraction. S02e opened
only after both hosted runs passed.

```sh
deno run --no-config --allow-read=source-ci.json,book-ci.json check-ci.js
L=/Users/oubiwann/lab/lykn/lang/.worktrees
deno run --no-config --allow-read=five-final,export compare.js five-final export "$L/p21-a01-callbacks/target/p21-lead/five-final" "$L/0.6.x/target/p21-release-48c6660e/export"
```
