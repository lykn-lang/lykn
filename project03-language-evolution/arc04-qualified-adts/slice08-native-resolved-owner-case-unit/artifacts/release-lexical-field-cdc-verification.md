# Independent native field-owner release composition review

**ACCEPT** the release composition at the exact candidate below. The source/build
lease has been returned; no command remains running. This review is by the
independent CDC subagent, not the implementing/rebasing parent context.

## Exact composition

- Candidate `72c7e3e5140e9f0043c27ae02f8fcca3bb2a1830`.
- Tree `fdfaacf9accb00d66b6dd8e6dd9bc70c40f37018`.
- Sole parent `9e67f9800a15e6747977ea5ba83a0ae389d8a4cf`.
- Worktree `.worktrees/contract-predicate-lowering`, branch
  `codex/adt-native-header-scopes`, initially clean.
- `git range-diff 345cdfcd..792bd5c5 9e67f980..72c7e3e5` marks the field-owner
  patch equal. All six scoped source paths also compare byte-for-byte equal
  to the accepted `792bd5c5` tree. Diff whitespace check passes. Both mandatory
  coauthor trailers are contiguous and correct.
- The intervening release changes are exactly `dist.rs`,
  `tests/dist_live_outputs.rs` and the CLI guide. They select current package
  outputs for staging, replace authored JS by byte content, and document the
  warm build-cache boundary; they do not change analysis, resolution or DTS
  capture. The composition was reviewed directly against those changes.

The six accepted paths remain analysis/{lexical_owners,local_types,mod,type_names}.rs,
emitter/dts.rs and resolver.rs. The earlier detailed review remains in
`prior-792-review.md`; it is retained at its original source identity rather
than represented as a new exhaustive audit. Production facts still consist of
private per-unit OwnerRef captures for declared top-level fields, consumed by
both DTS union fields and constructor parameters. Ordinary exact names stop
forward fallback; only absent names reach the forward type catalog. Builtin
DTS names win; raw unresolved spelling survives. No new macro replay or runtime
namespace is introduced.

## Fresh build and canonical gate

An actual `cargo clean -p lykn-cli --release` removed 20 files / 12.3 MiB. Canonical
make then compiled the release workspace in 10.93 s. No source timestamp hacks
or gate modifications were used. Built task CLI SHA256:
`2d2b00bc1de445f68e138b9be0e78bde0b2d3f655aedb1007ce0ed9581473c4e`.

Owned copied Deno cache and fresh owned TMP/XDG/npm paths were used. The full
gate was granted narrowly escalated real network for required JSR plugin
tests. Raw combined log, status, clean log and exact source receipts are kept.
The committed citation stage passed 64 documents / 601 historical citations.

Canonical `make check` completed with exit 0: **1,970 Rust tests passed** across
52 target result summaries, zero failed or ignored; **1,660 JS/Lykn tests passed
with 73 steps**, zero failed; **482 documentation tests passed**, zero failed.
The documentation generator retained 15 skipped blocks. The gate also passed
its build, Clippy, formatting/lint and committed citation stages. All five
lexical-owner tests passed in the canonical population, including the actual
expanded-macro witness. Full raw log and Lykn-derived totals are retained.
All four
`dist_live_outputs` tests have passed within the actual canonical run:
runtime removal, tooling removal, macro removal with parent macro body, and
authored JavaScript replacing newer cached Lykn output. These are additional
tests relative to the prior field checkpoint, not a standalone substitute gate.

## Independent actual native consumers

The unchanged prior Lykn-authored capture driver invoked the freshly built
native task binary on the same independent source fixtures. All 50 compiles are
accounted for: 48 positive exit 0 across checked file, stripped file, checked
kernel JSON and stripped kernel JSON; two distinct known boundaries exit 1.
Fourteen native `check` calls similarly produce 12 positive exit 0 and the two
expected boundary exit 1 results. Each call has raw stdout/stderr/status.

Fresh comparisons pass:

- 70 exact artifact comparisons to accepted 792 outputs: 48 JS/kernel JSON and
  22 DTS artifacts (11 declared modules in checked and stripped modes).
- 48 exact JS/kernel JSON comparisons to pre-field 345 outputs, plus 11 exact
  expected before/after DTS shapes and 11 checked/stripped DTS equalities.
- 48 warning-line multiset comparisons preserve text and multiplicity while
  allowing existing map-order variation; original stderr remains available.
- All 3 own positive declarations pass actual Deno TypeScript checking with
  `--no-config --no-remote --no-npm --cached-only`.
- Checked and stripped ordinary ESM both execute successfully and print
  `[41,42]`.

The declaration witness is discriminating: forward-group-lowercase originally
emits `payload: chained; backup: lower-owner`, and now emits both as WirePacket
in the union and constructor signature, byte-identical to accepted792. The
shadow witness resolves the earlier field to WirePacket while retaining raw
local-alias after an ordinary binding. Exact-source spelling, early unresolved
alias, named/default import and kernel barriers, member/index/dynamic fallback,
builtin priority, inline-export bind and actual single-expansion macro bind
are all replayed. Conceptual type aliases are compiled only; the ordinary
fixture is the executed runtime control.

Fielded macro transport remains error1 `expected type keyword at position0`;
lowercase qualified pattern remains error1 `unrecognized pattern`. Their raw
compile diagnostics compare exactly to accepted792, and native check reports
the same categories. These are preserved open boundaries, not new acceptance.

## Scope, preservation and handback

No source, planning, Git, release or remote mutation was performed. Only
ignored build outputs and owned scratch receipts were written. A scratch-cwd
Git usage failure was retained in commands.md and rerun correctly; it was not
a product/gate failure. Expected diff exit1 witness files are intentionally
preserved. No failure was used to weaken the gate.

Only the previously accepted bounded declared-field checkpoint is eligible;
NO-03/04/05 stay open, including headers/nested traversal and qualified
expression/pattern checking. Release integration remains with the parent and
operator. Final source status is clean and final HEAD/tree/parent are identical
to the initial pins (`status-final.txt`, `pins-final.txt`, parity status 0).
The source/build lease was returned immediately after the successful gate and
pin checks, before scratch-only packaging. The replay archive excludes caches
and native binaries.
