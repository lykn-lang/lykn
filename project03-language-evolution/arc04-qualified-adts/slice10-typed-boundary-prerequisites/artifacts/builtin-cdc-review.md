# Independent S10 builtin boundary verification

ACCEPT the scoped builtin assertion changes at exact source
`30269f238d9f354453903ee9e19579a30cadc84a`, tree
`9acb009097dce65be3628f6acfcb52182128b753`, parent
`7a5db68775731931c081119860bc5557715a4cdc`.

Reviewer: Sol independent CDC context `/root/s09_release_cdc`, separate from
Luna's implementation context. Actual clean source/build lease was
`/Users/oubiwann/lab/lykn/lang/.worktrees/contract-predicate-lowering`, branch
`codex/adt-typed-boundaries`. It was returned to root after all source commands,
gates, final clean status, hashes and exact identity capture, before scratch
packaging. No source/planning edits, staging, commits, integration or external
Git action were performed by this reviewer.

## Scope and source judgment

All eight paths inspected: native type_checks.rs, canonical and embedded
surface-helpers.js, contract_predicate_lowering.rs, macro_dependencies.rs,
shared builtin-type-boundaries.lykn fixture, public/browser test, and the
type-discipline guide. The initial prompt's named integration-test path
extension is explicitly recorded in the slice plan's v1.1 history.

Native symbol/bigint assertions use typeof primitive tests. Public Promise
assertions mirror existing native semantics: non-null object and instanceof
the existing compiler-owned Promise reference. No then property is read, no
settlement behavior is asserted, and a tagged object alone cannot pass. The
same actual value feeds the existing site-specific TypeError labels. Existing
named tagged-type fallback and literal admission are unchanged.

No overload dispatch, API/export, host-reference holder, source-owner facts,
grammar, nested projection, void policy or nominal feature code changed.
Public/browser output retains the existing checked policy; no public strip
option is introduced. All consumers using these existing builders inherit
the branches through their existing paths.

One repository metadata issue was reported: the two Co-authored-by trailers
are separated by a blank line, contrary to AGENTS' contiguous-trailer rule.
Root acknowledged it and will repair the unpublished message only, preserving
source/tree and parent and separately recording original tested/final pins.
This does not invalidate the source result. No substantive source finding remains.

## Fresh reproduced gates

- Canonical authorized `make check`, with owned DENO_DIR, XDG_CACHE_HOME and
  native receipt directory: exit 0. Build, cited paths (64 documents / 601
  historical citations), Clippy, formatting, syntax, source lint (232 files),
  all Rust tests, JS/Lykn 1731 passed (78 steps), and docs 485 passed all green.
  Documentation generation reports 15 skipped blocks, retained in stderr.
  Started with authorized subprocess access because the ordinary sandbox
  denial was already established. Our run has complete stdout/stderr; the
  separately copied CC attestation retains its original failed normal attempt
  and successful retry as excerpts, not a claimed full raw stream.
- Actual native checked/stripped 31-row integration test passed inside the
  canonical Rust gate, with independent literal 31-row expected datasets.
  Additional direct exact release-CLI compilation/execution of the unchanged
  shared fixture in checked and stripped modes exited 0, empty runtime stderr;
  raw generated output and JSON runtime outputs are retained here.
- Separate focused built-import `deno test --config project.json -A
  --cached-only test/forms/builtin-type-boundaries.test.js`: exit 0,
  one test / two steps, public and browser, each asserting all 31 rows.
- Cold copied-CLI M6 inside canonical run: actual copied CLI macro compile,
  empty owned materialization cache, dependency preparation, 20 complete
  canonical/embedded/materialized comparisons, retained strict population
  literally `103 passed (6 steps) | 0 failed`; separate new materialized
  boundary route literally `1 passed (2 steps) | 0 failed`. All native
  command/config/stdout/stderr/status receipts retained. Both browser and
  public compilers use lang/ from the materialized map; browser's imports are
  bare lang/ specifiers, confirmed from exact Git source.
- Independent twelve-case scratch-only default/rest witness: default and rest
  parameters for each of symbol, bigint and promise, valid and tagged-object
  negative values. Native checked, actual built public and browser outputs
  compare byte-for-byte; all six negatives produce TypeError. Native stripped
  preserves default values and accepts all six wrong-type inputs, with the
  expected rest lengths. All four runtime stderrs empty. This is additional
  real compiler evidence, not new permanent product-test scope.
- Scoped overload limitation independently replayed from root's frozen
  builtin-dispatch-limit.lykn: native still reports no matching clause;
  public still prints symbol. Each runtime stdout exactly matches its frozen
  baseline counterpart. Acceptance concerns assertion builders after any
  applicable overload selection; it does not claim overload dispatch parity.
- Canonical/embedded/built surface-helpers bytes match; git diff --check
  passes. Final checkout clean and pins unchanged at lease return.

The shared fixture's positive/sentinel controls include actual Symbol/BigInt/
Promise values, local Promise parameter shadowing, throwing then getter,
wrong primitive/null/tagged values, named-type tagged fallback, normal and
grouped bind, field/return/yield, sync Promise return, async-result bind,
and exact before-body effect counts. The positive and failed body counters
are asserted independently; a no-body implementation cannot pass them.

## Provenance and limits

Actual refreshed bin/lykn and target/release/lykn SHA256:
`081e5a57c46bda90894b347a5802308b119ce25905cfcb2777c8cbb38bda0ab2`.
Actual Cargo-built debug CLI SHA256:
`1858f1501114d7a009b5c9d313e1fbb6c9c1fbf8c1a1aa936f98e131e559e2f5`.
Helper canonical/embedded/built SHA256:
`ca1f572edd470e50b2bc9b7cf24725474ff29ee06c461ed26e8524622b034d88`.
Canonical fresh-artifacts supplied real built imports; no alternate target,
skip flag, stale preflight or extra narrow clean was required.

Authored research logic is Lykn only. compile-paired.lykn was compiled by the
exact candidate CLI and invokes actual built public/browser compilers. Raw
native31 and extra runtime outputs, compiler warnings, source fixtures and
generated output remain. No source snapshots or dependency caches are needed
in the packet; immutable Git pins and commands reconstruct them.

This accepts this first builtin increment, not the five-row S10 slice close.
TB-02 nested projection, TB-03 void and wider checked/stripped accounting,
remaining TB-04 Book/API composition, TB-05 handoffs and nominal/Arc06 work
retain their existing owners and acceptance gates. Root's independently
executed Book-facing Promise field example is supplementary; it is not
represented as this reviewer's own execution.
