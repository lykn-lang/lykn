# Release verification at 72d9a31c

[Accepted S02e](s02e-composition.md) · [Inputs, outputs and receipts](release-72d9a31c.tar.gz)

The lead fetched both tips and verified clean worktrees. A single
fast-forward took `release/0.6.x` from 48c6660e to
`72d9a31c11f9f20fe49f2b92927ad72bfa254110`. The diff matches the reviewed
four-file patch byte for byte. The fresh release CLI (343a699a…) and
source, embedded and staged expander (8bce5b7f…) match the accepted
hashes. Another fetch preceded the ordinary push. GitHub advertised the
requested tip. [CI on the exact commit](https://github.com/lykn-lang/lykn/actions/runs/51879535610)
passed all six jobs. This release includes S02e.

## Local gates

* `make check` passed build, lint, 2,473 Rust tests in 70 groups with
  none ignored or filtered, 1,985 suite tests with 121 steps and 502
  docs. The committed citation check covered 66 documents and the
  original 601 historical entries. Publishing tests passed 836 in 54
  groups with 91 filtered. These populations overlap.
* DD-37 with Deno 2.7.7 passed at 115,984 gzip bytes against 122,880.
  The existing package condition-order warnings remain visible.
* The surface lesson printed `[42,42,"42 g"]`. From a clean source
  export, the lead replayed the 26 historical families, the ten new
  S02e families including split match/payload and supplemental inline
  controls. The 36 families comprise 1,560 historical, 544 scored
  and eight extra records. This comparison preserves known failures,
  including quote at runtime and the two JS group-good limitations.

## Diagnostic order

The original comparator exits 1 with seven differences from the accepted
task export. All seven are successful native compiles with two unused
warnings in reverse order. Three same-binary compiles of incoming produced
step/x, x/step, step/x and identical JavaScript. The targeted comparison
permits only exchanging the two entire expected records at five named
sources. It keeps every other field, all error diagnostics and program
bytes exact, normalizing the checkout root in diagnostic paths as before.
The result is 2,105 unchanged reports, seven explained warning permutations
and zero other differences. See D-2612-UORD in the [register](../../../backlog/discoveries.md).

Sol 6.1 High CDC independently copied the release artifacts and compared
448 routes (112 native checks) plus 68 teaching controls to the accepted
review. Four route differences had the same explanation. The reviewer
observed both orders in eight repeated compiles. All 68 teaching records
matched exactly. The packet retains an initial helper compile failure,
the strict comparisons and both explanations.

## Replay

Extract this packet and `candidate` from [S02e](s02e-composition.tar.gz)
into the same directory. Run the following from `p21-release-72d9a31c`.
The two literal roots are for stack path normalization only. The lead
reproduced both comparison logs after extraction.

```sh
O=/Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks/target/p21-lead/s02e/candidate/export
R=/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/target/p21-release-72d9a31c/export
deno run --no-config --allow-read=.. compare.js ../candidate/export export "$O" "$R" >exact.log
cmp exact.log compared.log
deno run --no-config --allow-read=.. compare-warnings.js ../candidate/export export "$O" "$R" >recheck.log
cmp recheck.log reviewed.log
```

Packet SHA-256 `090ee7eb77939ce581e47806ca11657a3f1c4fb15560112f61a3485e11f4b8ba`.
