# S02e module calls at 72d9a31c

[Baseline](s02e-baseline.md) · [Failed candidates](s02e-review.md) ·
[Independent review](../slice02e-module-stored-calls/cdc-verification.md) ·
[Final evidence](s02e-composition.tar.gz)

## Source and method

`codex/p21-a01-callbacks` advanced from 48c6660e to 72d9a31c11f9f20fe49f2b92927ad72bfa254110.
The lead checked the four-file diff against the frozen patch, including
the embedded compiler. A fresh export of the parent with that patch
used a copy of the rebuilt CLI and a new stage. The three compiler
copies (source, embedded and staged) agree. No release or Book branch
was changed by this local checkpoint.

* Patch SHA-256 `a6b0486fe28f5bce54d700ff50f448e6e667820333d3923e8e2ffadec78b4e23`
* CLI SHA-256 `343a699ae724a54fdd29ead7cc5c732761fbdb785487068f55b2663bc6e4a67a`
* Expander SHA-256 `8bce5b7fc700b8c02d6fb8b66b82040508a8cfc5aabb67b3f4874bd3eb6e4fb3`

An exact callable has the same argument obligations in bare expressions,
module initializers and guard expressions. A statically unselected path
still needs its own incoming bindings. Its result and mutations cannot
alter the live path. Match patterns hide outer bindings and can supply
new evidence from a known subject. The guard and body must see the
same payload, and a sibling arm must start with its own environment.

## Lead verification

The 124 initial sources, 8 wrapped guard controls and 4 inline controls each have one
native check plus four compilation routes (native, stripped, Public and
browser). Counts exclude CDC's separate reproduction. Scores retain
known limitations and require the intended diagnostics.

| Population | Sources | Route observations | Disposition |
| --- | ---: | ---: | --- |
| Bare, initializer, host and local call | 25 | 100 | 20 runs, 80 compile errors. All 24 original misses close. |
| With and without a generic neighbour | 40 | 160 | 80 runs, 80 compile errors |
| Order, dynamic selection and effects | 15 | 60 | 34 runs, 24 errors, two retained JS limits in group-good (D-2612-GRPF) |
| Admission and diagnostics | 12 | 48 | Exact comparison with one added native diagnostic at 2:35 after the existing 2:28 error in in-order |
| Argument expressions and shadowing | 14 | 56 | 40 runs, 16 errors |
| Match, payload and guard | 18 | 72 | 40 runs, 32 errors. Release missed 18. First freeze missed 14. |
| Wrapped guard | 8 | 32 | 8 runs, 24 errors |
| Inline constructor | 4 | 16 | 8 runs, 8 errors. No named parcel needed. |

The first in-progress JS guard change recognized specific outer
operators. Applying `not`, `do` or a conditional around the comparison
admitted the same bad argument, giving six JS runtime throws. The
`guard-review` snapshot combines the changed JS component and a previous
native control. Only its JS results diagnose this attempt. The final
paired tests use the same complete compiler for every source.

The lead historical comparison includes 1,560 observations in 26
families. The original comparator exits 1. Exactly 1,556 observations
are unchanged and the [four recorded differences](s02e-review.md) all
belong to the single quoted initializer. The separate reconciliation
exits 0. No runtime success is claimed for that source.

## Delivery gates

* `make check` passed build, lint, 2,473 Rust tests across 70 groups
  with zero ignored or filtered, 1,985 suite tests (121 steps) and
  502 documentation tests. The committed diff matches the tested patch
  byte for byte. `make check-cited-paths` passed at 72d9a31c for 66
  documents with 601 historical entries.
* DD-37 with Deno 2.7.7 measured 115,984 gzip bytes. This adds 742 to
  the 48c6660e release and leaves 6,896 under the 122,880 hard limit.
* The example printed `[42,42,"42 g"]`. Using the built compiler
  project, `bin/lykn test --docs <Book-src> --fence lisp` passed
  545 examples from the [deployed Book](release-48c6660e.md).
  Standalone D-2612-BK29 remains separate. The local fs producer ran
  with the committed source identity, the fs example printed
  `Hello from Lykn.` and all 13 skill fences passed. The existing
  Guide 06, skill, source lesson and Book describe the same contract.
  The fix changes diagnostics for missed calls. It adds no API or
  syntax and requires no teaching changes.
* The 544 scored observations cover 136 unique native checks. The
  extra inline program with the earlier named packet still present
  produced eight additional runs of 42. CDC independently reviewed the
  same patch and CLI. The independent records under `target/p21-cdc`
  and CC logs under `target/p21-cc` overlap the counts above.

## Reproduction

Extract the [LS-05 packet](ls05-composition.tar.gz) member `five-final`,
the [baseline](s02e-baseline.tar.gz), [preview](s02e-preview.tar.gz),
[narrowing](s02e-narrowing.tar.gz), [first freeze](s02e-match-hold.tar.gz)
and final packet together into an empty directory. Extract the final
packet last. Exclude earlier `target` trees or extract them separately
to keep each reviewer snapshot intact. The following commands run from
`candidate`. They read captured data only. The three original roots
are strings to normalize absolute paths in diagnostics.

```sh
R=/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/target/p21-release-48c6660e/export
O=/Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks/target/p21-lead/five-final
C=/Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks/target/p21-lead/s02e/candidate/export
deno run --no-config --allow-read=export ../score.js export/target/p21-lead/bare export/target/p21-lead/contrast
deno run --no-config --allow-read=export ../score-order.js export/target/p21-lead/ordered/observations.json
deno run --no-config --allow-read=.. ../admission-expected.js ../admission-before export/target/p21-lead/admission "$R" "$C"
deno run --no-config --allow-read=export ../score-shapes.js export/target/p21-lead/shapes/observations.json
deno run --no-config --allow-read=export ../score-match.js export/target/p21-lead/match/observations.json export/target/p21-lead/payload/observations.json
deno run --no-config --allow-read=export ../score-guards.js export/target/p21-lead/guards/observations.json
deno run --no-config --allow-read=. counts.js check.log
deno run --no-config --allow-read=.. compare.js ../five-final export "$O" "$C" >exact.log
cmp exact.log compared.log
deno run --no-config --allow-read=.. reconcile.js ../five-final export exact.log "$O" "$C"
```

The lead repeated the captured checks after extraction and compared
the outputs byte for byte. For fresh execution use the committed source
and `make build`. Copy the captured inputs and observer programs only into
a clean target tree, create empty outputs, and run the example below
from the compiler root for each new family (`bare`, `contrast`, `ordered`,
`admission`, `shapes`, `match`, `payload`, `guards`). Use the new compiler
root in place of C for fresh reports. The historical families are listed
in `candidate/replay.lykn`.

```sh
deno run --config project.json --cached-only --allow-read --allow-write=target/p21-lead/match --allow-run=deno,target/release/lykn target/p21-lead/native-observe.js match
```

The final CDC run is under `target/p21-cdc/s02e/review3`. The initial
empty patch capture and the corrected committed diff are both present.
The latter matches `candidate/product.patch`. CLI binaries, caches and
staged packages are excluded.

Final evidence SHA-256 `44d12cf37c02ad84fc50fda7606c5e3b8175198b66ecb8ccd6ae7bcb3950dbde`.
