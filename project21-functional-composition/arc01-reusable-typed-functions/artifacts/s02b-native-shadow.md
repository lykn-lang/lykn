# S02b native pattern shadows, first candidate

**Superseded.** This candidate passed the original controls but rejected
a valid match after a nested scope. The [slice ledger](../slice02b-local-stored-signatures/ledger.md)
owns acceptance. The prior [baseline](s02b-boundaries.md) distinguishes
actually shadowed names from unrelated bindings and property keys.

On codex/p21-a01-callbacks in lang/.worktrees/p21-a01-callbacks at
6f6a68bb, only crates/lykn-lang/src/analysis/parametric_construction.rs
changed. The uncommitted source SHA-256 was
`a08fe1c0b57b3524ec78cee9aae4dea997d88d2e39954c3ea1c69889da34b90c`.
The resulting CLI hashed to
`094c262a5a8c501a4f64193f3866438453620aa43064c35890d2403e0885ba61`.

## What the initial checks established

The compiler rejected the seven known numeric callback contradictions
on both native emit routes. Compiler checks, including the four copies
of each native check recorded beside individual routes, changed only
as expected. Public and browser outcomes stayed fixed. The other 380
records matched, the eight initializer observations retained the expected
ReferenceError, and sixteen extra default-profile observations for Option
and Parcel passed. The complete 500-record comparison succeeded. The
25 focused tests passed. Make check passed 2,453 Rust tests across 70
groups, none ignored or filtered, 1,973 suite tests with 121 steps and
501 docs. DD-37 remained 842,370 raw, 388,728 minified and 114,686 gzip.

## Why the candidate failed review

A new pattern invalidation also removes evidence that a name is a checked
formal parameter. Restoring the variable's type while forgetting that
evidence can break a later match. In the default profile, immutable owner
evidence can prove the same match by a separate path. CDC isolated this
by selecting a different owner for the frozen profile. Before the repair,
a match on the callback's Parcel argument following a local shadow printed
8 in both native modes. On this candidate the compiler rejected the same
match. A distinct local name continued to work. The lead reproduced the
problem for array and object lets and a nested do. A later explicit return
failed even in the default profile. In the other direction a grouped pattern
followed by an explicit return still printed 40tea. Keep all these cases
for the correction. The historical 500 records alone do not settle the issue.

## Replay

The [490-entry archive](s02b-native-shadow.tar.gz) has SHA-256
`833ba51edabe3bdeb461d61433bcc7dc8fc2c9e0eec381c23192a16506287df1`.
The lead verified clean extraction on 6f6a68bb, application of shadow.patch,
11 file identities, mirror equality, the 144-case oracle and all 500 records.
Extract installed/target from the [S02a packet](s02a-installation.tar.gz)
and the [pattern supplement](s02b-shadow-baseline.tar.gz), then extract
the new archive into the same directory. Run

```text
deno run --no-config --allow-read=installed,shadow compare-shadow.js installed shadow /Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks/target/p21-lead/installed /Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks/target/p21-lead/shadow
deno run --no-config --allow-read=installed,shadow check-patterns.js installed shadow
```

The first command compares 404 records and normalizes recorded roots.
The second compares 96 records, requiring precisely the intended native
changes. The later mutable and explicit-return tests belong to the
correction packet.
