# Ring, fish and handler replacement verification

Final candidate `d80b3d07fe3ffb8e9a79b4e948b4d3d770e7d576` on the
`codex/project10-surface-examples` branch in the managed
`lykn-project10-surface-examples/lang` worktree. Independent review
comes from a separate Luna 6/high context. The final three source
layouts are ready for the Operator's #10 golden decision.

## Independent review of the initial source

The independent Luna 6/high reviewer, `p10_starter_review`, used an
archive of `05dc30a31ffefd9d79c2e6d7f981fbba61a9893a` with
the rebuilt native CLI and Deno 2.9.6. The implementer was
`p10_starter_cc` in a separate context. Provenance and the scoped delta
matched the assignment. The fourteen approved hashes were exact.
The three focused checks, lints and runs all exited zero with the
specified outputs. The reviewer observed that each native receiver
is started before the initial message is sent, that the ring's final hop and
port closes are explicit, that the fish's reply fields derive from its
captured state, and that the dispatcher uses one current-handler cell.

The reviewer ran all seventeen at the initial pin and compared the
first fourteen outputs against prior oracles. The short-circuit macro
first exited 1 under default sandbox I/O constraints, then exited 1
in a scoped invocation missing Deno on PATH. The scoped invocation
with Deno 2.9.6 on PATH and a private DENO_DIR exited zero with the
expected stdout and no added Deno permission flags. All seventeen
independent stdout files then byte-matched the CDC runs.

The only review finding was that both native examples put their purpose
comments next to implementation code, while the initial assignment
requires them in each file header. The correction adds one purpose
comment per header. [Iteration 01](cc-prompt-iteration01.md) retains the
original assignment, exact behavior, and all acceptance gates.

## CDC runtime and repository gates

CDC used a space-free, detached clone at the exact candidate, with
Deno 2.9.6 and the built native release CLI. `make check` exited zero.
The citation, build, lint and Rust workspace test checks passed. The
Deno suite passed 1,660 tests with 73 steps, and the documentation
suite passed 482 tests.

The seventeen paths listed in the project inventory passed
`bin/lykn check` and `bin/lykn lint`, with zero lint findings. All
seventeen exited zero through `bin/lykn run` using normal permissions.
The factorial CLI ran with argument 12. Byte comparison against the
rebased, previously verified stdout passed for the first fourteen.
Exact one-line outputs for the new sources passed byte comparison
including the newline:

| File | Stdout |
| --- | --- |
| `message-ring.lykn` | `{"hops":["A","B","C","A","B","C"],"remaining":0}` |
| `fish-messages.lykn` | `{"before":0,"child":"carp-2","after":1,"id":"carp-1","species":"Carp"}` |
| `handler-replacement.lykn` | `{"before":"hello","after":"HELLO"}` |

The known compiler unused-binding advisories appear on stderr for
seven ring bindings, eight fish bindings and the dispatcher binding.
The reported names are used via member and callback expressions.
The source and runtime evidence support carrying these as an existing
compiler limitation. There was no additional test harness or infrastructure.

CDC checked the candidate's exact three-file delta, full pinned LFE
notices, local trailers, clean status, diff check, and previous
fourteen source paths against the base. The release base is an ancestor
and the task branch has twelve commits and zero merges in that range.
The complete LFE inventory matches its pinned 22 tracked source paths.
Twenty source lessons are represented by seventeen Lykn files across
consolidations and a split. The two excluded source files are
`mnesia-demo.lfe` and `lfe-eval.lfe`.

Read-only formatter checks reproduced changes in all three new files
and the before and after source hashes matched. The current authored
layouts and exact hashes are recorded in the
[layout review](artifacts/layout-review.md). RH-03 is open until the
Operator approves the three exact layouts. The other fourteen have
already been approved. Adoption of these three and formal project
closure follow that decision.

The same canonical gate and exact seventeen stdout comparisons passed
on the initial candidate. After the comment-only correction, CDC
reran the full gate and composition and compared both generated files
to those from the initial pin. Both comparisons were byte-identical.

| Generated JavaScript | SHA-256 before and after |
| --- | --- |
| Message ring | `d8bebe3618ed166368a2a65e6373b677eaf1c282526ce87a19b45b1dc415f983` |
| Fish messages | `b36ffb1f4b04f16bdc54a37217cd5a992ef52d42eabd5d500b9ba17b5dab0e59` |

## Independent correction disposition

The reviewer inspected the final revision and reproduced the exact
two-comment diff, diff check, protected hashes and clean task status.
The fifteen other example sources were byte-identical. Both affected
files passed independent compile, check, lint and run with exit zero.
The before/after JavaScript and expected stdout comparisons passed.
The read-only formatter preview exited zero and kept both source
hashes intact. The reviewer retained the earlier independent checks
and runtime receipts for the fifteen unchanged sources and replaced
the two affected paths' evidence with exact-final runs.

RH-01, RH-02 and RH-04 pass. The header finding is resolved and
there are no remaining correctness findings. RH-03 awaits the
Operator's layout decision. The initial and corrective revisions
have their own observed evidence. The final source pin governs
the layout review and any subsequent #10 golden adoption.
