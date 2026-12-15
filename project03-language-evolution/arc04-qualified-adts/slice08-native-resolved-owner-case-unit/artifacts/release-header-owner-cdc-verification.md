# Independent native header release composition review

**Scoped ACCEPT** at `ba2c6d8d6760b7caae99bdbf82f8a04bbb8ec7f7`.
The source/build lease has been returned clean; no process remains running.
Only scratch packaging occurred after handback. Root owns release integration.

## Exact composition and retained scope

Candidate tree `3eb6a89b1b3c16c494c0c28235ad47d770cc4a44`, sole parent
`533309ca87cc5196694e6b70b30b3e0465027524`, whose sole parent is root's
designated release base `7c61da5c94f96a2a4323e43602ffdaa422357e1f`.
This is a linear two-commit chain. Both commits have the required contiguous
coauthor trailers. Initial/final source status is clean and pins match.

`git range-diff 72c7e3e5..63c98b46 7c61da5c..ba2c6d8d` marks both commits
equal. Scoped analysis, classifier, DTS and resolver sources are byte-identical
to accepted 63c98b46. The six changed paths retain the same bounded header,
nested occurrence facts, raw declaration barrier correction and DTS consumer.
Whitespace checks pass. Earlier detailed implementation/proof review is
retained in prior-63-review.md at its original pin; it is not relabeled as a
new exhaustive audit. NO-03/04/05 remain open past that checkpoint.

Native emitter/forms.rs combines the accepted shared-classifier extraction
with exactly the incoming 78ffea1d change in emit_fn_expr: a sole statement or
control form is placed directly in an arrow block, and an existing explicit
block is preserved. No additional native emitter delta exists relative to
accepted63. Source diffs and incoming history are retained. The related source
and embedded JavaScript compiler changes are inherited from the release base,
not silently attributed to the owner-lookup patch.

## Fresh exact canonical gate

Standard workspace `cargo clean -p lykn-cli --release` removed 20 files / 12.4 MiB;
the exact make check compiled the release workspace in 11.12 s. No alternate
CARGO_TARGET_DIR, source timestamp hack, gate modification or tracked edit was
used. The final task bin/lykn SHA256 is
`b6218d9a96ef689553e58cf158f00d8f6f0849e3e84a84b578b6babd7ae4375e`.

Owned copied Deno cache and fresh owned TMP/XDG/npm directories were used.
The canonical invocation received authorized narrow network escalation for
real cold-JSR/plugin fixtures. **make check exits 0**:

- Rust: **1,982 passed**, 52 target result summaries, 0 failed/ignored.
- JS/Lykn: **1,661 passed, 76 steps**, 0 failed.
- Documentation: **482 passed**, 0 failed; 15 skipped blocks retained.
- Build, Clippy, formatting/source lint and committed citation gate pass.
  Citations: **64 documents / 601 historical citations**.

The actual canonical population includes the raw nested/top-level owner
barrier tests, all 14 lexical-owner tests, the new upstream anonymous-fn
statement role test and all four dist_live_outputs tests. No standalone gate
was substituted for the canonical bar. Lykn-derived Rust totals and full raw
Make log/status are included.

## Actual unchanged header and raw-barrier consumers

The unchanged independent fixtures are invoked through Lykn-authored drivers
against the freshly built native candidate: **45 header routes plus 15 raw and
bound-head routes**, all exit 0. Each fixture has native check, checked file,
stripped file, checked kernel JSON and stripped kernel JSON receipts.

Fresh comparisons against accepted63 outputs pass:

- **50 exact header artifacts**: 36 JS/kernel JSON and 14 checked/stripped DTS.
- **45 warning-line multisets**, preserving text and multiplicity while
  allowing established map iteration ordering. Original stderr is retained.
- **18 exact raw/barrier artifacts**, plus the discriminating strict fallback
  assertion. Current strict DTS remains `later(value: Alias): Alias`; the
  labeled older held519 receipt remains the Packet false-capture contrast.
- Actual offline TypeScript checking passes all three independent positive
  declaration files with no-config/no-remote/no-npm/cached-only.
- Own and linked ordinary nested ESM controls still print 42 checked and
  stripped: four actual executions, all exit 0.

No conceptual owner-alias specimen is executed. The header snapshots continue
to distinguish forward type owners from later aliases, recursive own names,
parameters and ordinary/import shadow, exact raw spelling, builtin priority,
defaults/rest/destructure leaf rendering, overload order and missing returns.

## Intentional upstream emission witness

The independent fn-statement-control source has a sole conditional statement,
explicit return, throw/catch, an already explicit block and a value-expression
control. It is checked and compiled through checked/stripped file and kernel
routes under both the old before72 binary and the candidate: all 10 calls exit 0.
The before72 emit_fn_expr is the same implementation as accepted63's; the
only 72→63 forms.rs change was the shared classifier extraction, preserved in
prior-emitter-extraction.diff. This is not a claim of executing a63 binary.

Both old emitted JS files are actually run and exit 1 with SyntaxError at
`active => if (active)`. Both candidate files run successfully and compare
exactly to fn-control.expected:

```text
active
[null,null]
37
sole
blocked
[5,17]
```

The changed emission is the intended incoming 78ffea1d fix. Existing explicit
block and ordinary value behavior remain correct; return/throw retain their
direct function control target. The old runtime failures are preserved as
before evidence, not misclassified as candidate failures or hidden retries.

## Evidence and handback

Commands, exact diffs, pins, per-call raw logs/statuses, actual declarations,
kernel JSON, JS and runtime output are bundled. Earlier accepted63 receipts
retain their source identity under prior-63; their previous oracle-failure
history remains intact. This composition run has no failed candidate gate or
helper attempt. No source, planning, Git, remote or release mutation was made
by this reviewer. Only ignored build outputs and owned scratch were written.
The archive excludes caches and native binaries. The lease was returned
immediately after final successful gates, replay and immutable pin checks.
