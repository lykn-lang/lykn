# LS-06 teaching review and remaining module calls

[Release CI](release-d1c82ab8.md) · [Implementation](../slice02b-local-stored-signatures/artifacts/cc-ls06.md)
· [Independent review](../slice02b-local-stored-signatures/cdc-verification.md)
· [Parent](../slice02-stored-function-signatures/ledger.md)
· [Evidence](ls06-composition.tar.gz)

## Try the lesson

```sh
bin/lykn run examples/surface/stored-functions.lykn
```

The command prints `[42,42,"42 g"]`. The file still evaluates to the
array, as the existing consumer expects. The two 42s compare a direct
call with a call through a plain alias. The third value exercises a
different return type. An immutable finite 2 makes a useful first
capture. An unrestricted number can be infinite.

Guide 06 and Chapter 7 explain what fixes a signature, how it survives
an alias and why bare callability cannot recover the input and result.
The skill links to the guide and runnable source. Guide 06 also corrects
the temporal dead zone claim and the heading about declaration hoisting.
Our early-call control throws before initialization on all four routes.
The first draft of that control used an untyped parameter and failed at
parsing. Only the corrected input is evidence for initialization order.

## Source checks

* On `codex/p21-a01-callbacks`, 48c6660eb73dc6b3134e1c3124115dc7ea485945
  follows d1c82ab8. On `codex/p21-a01-book`,
  bce682b97c6cbb2419fbc21693ec37aa82d0eeb7 follows 34fc767. Both diffs
  match the reviewed patches byte for byte. These five paths change no
  compiler, test expectation, package or API. Promotion is separate.
* The frozen patch and a second clean post-commit `make check` each
  passed 2,468 Rust tests in 70 groups (zero ignored or filtered),
  1,978 suite tests with 121 steps and 502 documentation tests. The
  committed citation check passed for 66 documents. The second full
  run isolates acceptance from the implementer's earlier docs scratch
  write. CLI SHA-256 remained
  `b1c59ace63c606965ce7f4b9bfffeafad68e216783c6781eb89136964d4eb734`.
  Pinned Deno 2.7.7 DD-37 produced 115,242 gzip bytes, unchanged and
  7,638 below the temporary 120 KiB gate.
* The lead independently compared 1,560 records in 26 groups to the
  accepted LS-05 capture. All reports and emitted programs matched after
  normalizing worktree paths in reports. This is a regression comparison.
  It preserves known failures and cannot establish completeness.
* Independent CDC coverage includes 68 teaching outcomes, 63 focused
  tests, the original eval consumer and the cumulative local checks.
  The packet retains the initially overspecific teaching diagnostic
  test and the denied environment read before the focused retry.
* For the skill's optional filesystem example, stage the fs workspace
  following Guide 19 with the release CLI and the approved native
  esbuild from Project15. The smoke test printed `Hello from Lykn.`.
  File compilation passed. The docs runner from the repository root
  resolved the relative import from the wrong directory (12/13).
  With the same staged package, `cd skills/lykn` and run the absolute
  CLI with `test --docs . --fence lykn`. All 13 passed.

## Whole Book

| Context | 34fc767 | bce682b |
| --- | ---: | ---: |
| Standalone Book root, release CLI, test --docs src --fence lisp | 543/544 | 544/545 |
| Built release project, same CLI, absolute Book src | 544/544 | 545/545 |
| Standalone mdBook HTML and EPUB | pass | pass |

The new example passes in both contexts. Both new links resolve in
HTML and in the checked EPUB archive. An early baseline nested inside
the compiler inherited its import map and interfered with mdBook's
workspace discovery. The table uses standalone source exports instead.

The one standalone failure is unchanged Chapter 29, section 7, block 1.
Its `testing` import needs a project. The generated starter matches the
fence byte for byte (lines 20–33). Creating test-plugin, building it,
running all four tests and producing dist succeeded. Running docs from
the generated child alone failed to resolve the compiler's astring.
See D-2612-BK29. The first comparison omitted the last line and is
retained as ch29.txt alongside the corrected ch29-full.txt.

## What the lesson uncovered

* D-2612-EXBR. A plain alias succeeds. With explicit `:function` on
  the alias, native rejects the assignment itself and Public/browser
  print 42. With `:any`, all four print 42. The lesson makes no claim
  that every explicit widening is accepted.
* D-2612-MCAL. The [25-source comparison](../slice02e-module-stored-calls/slice-plan.md)
  changes the use of a stored callback while keeping its declaration
  fixed. Each source goes through native check, checked and stripped
  compile, Public and browser, plus execution when emitted. Of 100
  route observations, 20 valid controls ran, 56 invalid calls were
  diagnosed and 24 required rejections were missed. Native check also
  missed 10 of the 20 invalid programs. Each report carries that same
  check for its source. Count it only once.

| Invalid context | Missed rejection |
| --- | ---: |
| Eight bare module expressions, including selected and skipped calls and wrong arity | 16 native |
| Two module initializers with skipped invalid calls, plain and annotated | 8 across all routes |

The selected invalid native call throws with assertions, then runs when
stripped. The stripped code is `false ? 42 : step("tea");`. The host
operand, local binding, ordinary return, direct call and live binding
controls diagnose correctly. S02b's scoped findings stand. ST-02 stays
open and RF-03 waits. Human readability and arc acceptance remain with
Duncan.

## Recheck the archived evidence

Packet SHA-256
`1e394c18ce721535c3d96d1b20b748f3623b7c5cdc347551c798f8f765a0a535`.
Extract `five-final` from [LS-05](ls05-composition.tar.gz) and the
LS-06 packet into one empty directory. The lead repeated the following
checks there and matched both comparison reports and the count log byte
for byte. The last command must exit 1 at this baseline, with the 24
misses named in score-bare.log.

```sh
D=/Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks/target/p21-lead
deno run --no-config --allow-read=five-final,export compare.js five-final export "$D/five-final" "$D/ls06/export"
deno run --no-config --allow-read=check-committed.log counts.js check-committed.log
deno run --no-config --allow-read=export score-bare.js export/target/p21-lead/bare/observations.json
```

For new observations use a fresh source export, the matching CLI at
both bin/lykn and target/release/lykn, and a fresh `lykn build`.
Reuse the observer programs at their archived target paths. Give
replay.js the extracted five-final root, then run the native-observe.js
observer with label bare or lesson and the corresponding inputs in
target/p21-lead. Keep previous outputs separate. The first 15 cases
are also preserved in bare-initial. The 25 cases include those 15.
