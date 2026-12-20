# S05 hold · mutation values must produce valid JavaScript

2026-12-20 · D-2612-MVAL · Decision requested before changing emission.
The accepted pair remains native `a38dcf43` and Book `c084a66e`. The S05
analysis and reader drafts are uncommitted. Neither delivery nor S06 is
accepted. No publication or integration.

## Smallest useful example

```lisp
(bind holder (cell null))
(reset! holder (if true 1 null))
(console:log (express holder))
```

The expected result is `1`. Strict Public prints it. Both native modes
successfully compile the [example](artifacts/independent/fixtures/limitation-reset-if-value-minimal.lykn),
then Deno fails to parse `holder.value = if (true) { … }`. This reproduces
without ADTs on S04. The named target is valid. D-2612-RSET separately
tracks unsupported expression targets.

In the [actual S05 witness](artifacts/independent/fixtures/effect-runtime-mixed-reset-direct.lykn),
the initial compiler reports a missing case on an alias after storage.
The candidate correctly drops that evidence and accepts the program. That
exposes the old emitter failure to a newly accepted user program. Strict
Public prints 17 then 41. A passing static test cannot close this gate.
See the [independent diagnosis](artifacts/independent/failed-gate-reset-if.md)
and [reproduction record](artifacts/independent/target/reset-if-failed-gate.json).

## Scope established on both revisions

[The Lykn probe](artifacts/dispatch/reset-values.lykn) generates fourteen
ordinary programs and exercises native checked, native stripped and strict
Public, then executes each successful emission with Deno 2.9.6. Compile it
with the real CLI. Run the result under the corresponding project import
map, with arguments CLI, Deno and a fresh output directory, granting only
execution of those two binaries and writes to that directory. The
[predecessor](artifacts/dispatch/predecessor.tsv) and
[candidate](artifacts/dispatch/candidate.tsv) receipts match byte for byte.

| Value position | Native checked and stripped | Strict Public |
| --- | --- | --- |
| `reset!` with `if`, `let` or `do` | Invalid JavaScript in all three | Correct values and effect |
| `set!` or `set-symbol!` with `if` | Invalid JavaScript | 7 |
| `swap!` with `if` as an extra argument | Invalid JavaScript | 7 |
| Literal, arithmetic, `?`, `cond`, previously bound value, initial cell value, `multi-set!`, `multi-swap!` | All eight pass | All eight pass |

At `a38dcf43`, inspect `crates/lykn-lang/src/emitter/forms.rs` around
lines 449–511 and 3728–3753. The single forms use ambient `emit_expr`
for the assigned value or extra argument. A surrounding statement context
can leak into that position. The grouped forms provide useful controls.
The trace and runtime evidence support a shared dispatch error. Other
operand classes and arbitrary expression forms have not been audited.

## Proposed repair before resuming S05

1. Start from clean S04 and preserve the private S05 patches. Add a focused
   prerequisite, tentatively S04a, for value positions in these four
   single mutation forms. Freeze both failures and working controls.
2. Use the existing value-context emission path for assigned values and
   updater arguments. Keep target grammar, reference evaluation, left-to-right
   order and single evaluation intact. Avoid changing type analysis,
   match lowering, macro behavior or grouped forms. Add durable native
   regressions for selected and skipped effects, thrown values, nested
   cases, single evaluation and both assertion modes. Check suspending
   contexts where already supported. Compare with real strict Public.
3. Rerun all fourteen programs, both previous and newly selected branches,
   then the real source and Book census, builds, dist and full repository
   checks. Pair a short executable Chapter 13 mutation example with the fix.
   Review the change independently. Record any wider emitter concern
   separately without expanding the repair automatically.
4. Reapply the S05 drafts, recheck their diff, and repeat the original
   failing witness, aliased references, isolated matches, payload validation
   and Book work. Require 17 then 41 on the formerly failing program in
   checked, stripped and Public runs. Complete S05 before enabling S06.

## Interim evidence

- The S04 optimized entry gate reproduced 430 source checks and 981
  documentation inputs (950 emitted modules). The prospective S05
  comparison matched all outcomes and module bytes, with 77 warning-order
  differences only. That population did not contain this failing example.
- First candidate CLI `02f2e82a` passed [27 baseline observations](artifacts/independent/isolated.tsv),
  256 retained cases, six earlier Book examples and all 91 new static
  cases. Two executions of the same program failed. The separate 108
  single-match probes split 54 paired cases to distinguish escaping
  sources from independent ones. These passed. The candidate has no
  independent acceptance or full integration result.
- The [Book draft](artifacts/reader/draft-handoff.md) covers construction,
  a mutable cell, a mutated payload and fresh construction. Final chapter
  checks, link checks, HTML and EPUB remain outstanding.
