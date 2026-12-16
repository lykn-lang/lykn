# S01 CDC independent verification

2026-12-16. Reviewer: explicitly selected OpenAI `gpt-6.1-sol`, high, CDC
context `/root/p12_arc01_cdc`; implementer was separate CC
`/root/p12_arc01_cdc/s01_cc`, selected `gpt-6-luna` high. Two contributors,
Autonomous Mode. CDC authored no source/Book repair. CC explicitly yielded
both clean task worktrees before this independent pass. Verdict: **accepted
local paired candidates; all eight rows done**. No integration/release claim.

Source `codex/p12-a01-source` at
`dd3f45adb0c14695615571458ae610fe627db12f`, Book `codex/p12-a01-book` at
`222035bfb4ac32485006fb6c10ef4139932e0606`. Compared complete changes against
source `c12e0da7373079be16b7f06a6cf45687a486242c` and Book
`28d1e050a36a82c6ee5f4fc3f08737a522fae30d`. Current assignment is preserved
`cc-prompt.md` in issuing planning commit `ad4defd0`; refinement passes 0/5.

## Review and independently executed checks

Read every changed source/test/Book file and relevant surrounding completion
adapters; mirrored JS content is byte-identical to the reviewed canonical
files (`cmp` both pairs, exit0). Native syntax selection follows result tails,
not nested callables/call operands. Checked completion reuses existing finalizer
and normal-return observers. Public expansion defers the same tails and never
captures their statement regions as initializer values. No new API/dependency,
snapshot acceptance, generated JS edit, helper in a forbidden language or
out-of-scope compiler/stager/reader change was found.

Read CC's complete intake/readback, evidence and eight-row closing walk. Required
project sections are correctly covered by its recorded lines13–56/170–233.
Readback correctly identifies abrupt identity, normal type-before-post checks,
finalizer ordering and route/Book boundaries. Receipts are CC attestation;
actual diff and independent checks supply acceptance.

Independent environment: candidate bin and Deno2.9.6 temporary runtime first
on PATH, Cargo tools in the installed Cargo home, no npm/Node executables;
standard DENO_DIR and fresh owned `target/p12-a01/cdc-xdg`. Source `make check`
ran with tool-approved loopback/registry access because the real scoped-net
test cannot bind a loopback socket in the sandbox. Exit0: 2,170 Rust passes
across59 result summaries, no failed/ignored tests; 1,754 Lykn passes (89 steps)
and486 docs. Dependency/citation/build/Clippy/format/syntax/lint checks pass.
The committed citation gate therefore examined the accepted source HEAD.
All workspace tests include affected publishing/dist and M6 payload/cold-cache
integration tests; this is a stronger equivalent to rerunning the publishing
target's contained Rust unit/integration selections again.

`bin/lykn test test/forms/abrupt-tail_test.lykn
test/forms/tail-try_test.lykn` independently passes9/9. Each new runtime route
checks a fixed success marker only after source assertions check identity,
exact trace, selected match7/fallback Error, normal typed mismatch, post count,
any/anonymous/multi-clause and finalizer ordering. Default/stripped native,
public, browser, expanded JSON and freshly materialized embedded bytes execute.
Existing seven tail-try tests preserve NoValue and malformed-catch boundaries.

Book candidate-local repeatable `--docs` selectors for all five mapped pages
with `--fence lisp` independently select16 blocks across5 files, zero skipped,
16/16 pass. Independently compiled native positive controls default/stripped;
both executions print `book controls passed`. The genuine consumed-if control
rejects with source diagnostic and exit1. Existing native false-unused warnings
were visible in the controls and remain S03/wider owners, not a warning-free
claim. Source and Book committed diffs pass whitespace checks; both task trees
remain clean after verification.

Normal Book `make build-mdbook PUBLISH_CONTENT=target/p12-a01/cdc-book`
independently produces HTML and EPUB, exit0, with task-local mdbook/epub0.5.4
and Book-pinned Mermaid0.17.1. Existing remote license-image fetch required
tool-approved network. Retain Mermaid's built-against-mdbook0.5.0 warning.
`make test-build` independently passes formatting/Clippy and15 tool tests.
Inspected all five changed HTML passages in their surrounding lessons, their
previous/next links and destinations, and all five corresponding generated
EPUB XHTML passages. Code blocks and prose survive both outputs and navigation
targets exist. This is rendered-file/context review, not a visual browser
screenshot or human edition acceptance. No Book navigation/source configuration
was changed.

Independent source logs: task source `target/p12-a01/cdc-make-check.log` and
`cdc-focused.log`; Book logs: task Book `target/p12-a01/cdc-render.log`,
`cdc-fences.log`, `cdc-test-build.log`. Direct native control observations are
captured in this record and the session tool outputs; CC's distinct original
failures and successful runs remain in [cc-evidence](artifacts/cc-evidence.md).

## Row walk and bubble-up

| ID | Verdict / reproduced evidence |
| --- | --- |
| S01-01 | done: identical Error, once-only operand/effects, skipped post across native checked/stripped and maintained routes |
| S01-02 | done: unchanged inspect match success7 and intended fallback Error execute; no parse-time throw wrapper |
| S01-03 | done: normal type/post controls, skipped abrupt checks, settled finalizer and retained negative suites |
| S01-04 | done: fresh bin/build, all five maintained routes and cold embedded byte/runtime checks |
| S01-05 | done: full required source gate plus focused controls, committed citation and contained package/delivery integration gates |
| S01-06 | done: all five mapped Book pages reviewed, existing useful lessons retained |
| S01-07 | done:16/16 fences, actual native default/stripped and negative controls, normal HTML/EPUB,15 tool tests and rendered/navigation context |
| S01-08 | done: preserved assignment, complete8/8 walk, paired clean commits, explicit ownership/limits and independent review |

Specified-versus-delivered scope matches the bounded JSCF abrupt-tail/fallback
increment and paired Book. Wider JSCF remains Project07; no propagation occurs.
Arc C01 may close; C04/C05 still require whole-arc independent composition.

**Factual refinement for S02:** independently replayed the original new
Book `function-original.lykn`: top-level statement try, terminal no-else if in
catch, exit1 at6:5. It is not inherently a consumed catch result, contrary to
CC's provisional interpretation. Native `emit_kernel_children` applies the
generic Value role to catch children because catch has no grammar-owned role
adapter there. S02 already owns correct try/catch/finally statement/result
roles; its detailed recipe must cover this legacy emission boundary as well as
the known classifier sequence bug. S01's explicit-else snippets are valid and
make no claim that no-else statement guards are forbidden; revisit their
unnecessary alternatives once S02 corrects admission. This receiving obligation
is recorded in the arc plan before S02 opens. No S01 source repair or new
cross-project investigation is needed.
