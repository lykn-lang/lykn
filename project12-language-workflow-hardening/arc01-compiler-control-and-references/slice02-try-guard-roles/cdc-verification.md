# S02 independent CDC verification

2026-12-16; selected OpenAI gpt-6.1-sol high CDC. CC gpt-6-luna high
implemented both repositories and yielded clean indexes/build outputs before
CDC execution. Accepted local pair: source codex/p12-a01-source
`97e959a45bef05baa45c78f06f752f09a44f8e8f`, Book codex/p12-a01-book
`38061f2eae7391f39743f17a2e896d40acf919b3`. All10/10 rows now close, with
actual09/10 delivery receipts in the final addendum below. This record distinguishes reproduction
from the preserved CC attestation in artifacts/cc-evidence.md.

## Review and correction

Read the initial and numbered assignments, intake/readback, original and fresh
evidence/report, full four-file initial source diff, correction diff and all
six Book diffs in lesson context. Inspected native walk_try_args,
walk_no_else_if_expression, walk_do_args, semantic sequence helpers, emitter
Statement try entrypoints and emit_direct_try_children; public statement/result
adapters, fixture and actual all-route/negative harness. Inspected canonical
collect_default_paths, binding_default_paths/values, at_path and callers.

Initial candidate7e125d48, cleanly rebased38bae33c, duplicated recursive catch
binding grammar despite the arc reuse contract. CDC issued preserved
cc-prompt-iteration01.md (e1eab7b9), rather than silently repairing/self-accepting
it. Correction97e959a4 removes the duplicate walker and projects borrowed
pattern defaults through existing lexical_regions collect_default_paths and
at_path. Classifier visits these expressions as Value. Added tests distinguish
nested spread/alias/array/rest/default projection and two genuine consumed
no-else rejections. No new public API, dependency, emitter/public/Book change
was needed in this correction. One real refinement pass1/5 is completed.

The main try adapter reuses sequence roles for protected/catch executable
forms and Statement for cleanup, leaving structural catch binding separate.
Native Statement try emission reuses its existing helper without changing the
direct-return-region flag. Result-tail completion remains intact. Public
expandTryStatement/expandTryResult already implement these roles: no production
JS or embedded mirror edits are warranted; actual route execution proves this.
Arbitrary expression try is not newly promised. S01's top-level terminal catch
guard is correctly taught as a statement, with its unnecessary else removed.

## Reproduced gates and denominators

CDC independently ran make fresh-artifacts and full make check on97e959a4:
exit0, Rust library1341 passing (all Rust result populations passed), Lykn1761
tests/94 steps and486 docs, zero failures. This includes affected package/
publishing, M6 cold embedded, anonymous-body and semantic-role controls. Separate
candidate-local abrupt/tailtry selection passes13/13. The fixture asserts both
original guard outcomes, exact once-only predicate/catch/finally/post traces,
statement-terminal catch/finally, kernel escape and result-tail values across
native checked/stripped, public, browser expansion, serialized JSON and actual
cold materialized compiler. Cold byte comparisons and real execution pass.
Five native negative specimens exit1 with source diagnostics/no JS/no panic;
four consumed sources reject across three public/browser/JSON routes. The full
gate retains genuine consumed-if and accepted #12/#13 controls. Committed
make check-cited-paths passes64 documents/601 historical citations.

Book selectors repeat all six changed --docs paths with --fence lisp, using
this checkout's candidate bin:6 generated files,22 selected blocks,0 skipped,
22/22 pass. CDC inspected the seven extracted positive snippets against their
actual lesson text and executed all14 checked/stripped native compile/runtime
combinations. Three actual consumed negatives exit1 with the expected diagnostic
and no output. The CDC Lykn runner initially lacked run permission and failed
NotCapable; its explicit scoped read/run rerun passed all17 observations. This
was a verification-runner permission failure, not a source acceptance waiver.
Native false-unused warnings remain visible and are S03/wider owners.

CDC independently reproduced normal Book HTML/EPUB via make build-mdbook and
make test-build (format/Clippy and15 tests pass). The existing license-image
fetch used narrow tool-approved renderer network. Mermaid's built-against0.5.0
versus mdbook0.5.4 warning remains. Inspected all six changed HTML and EPUB
passages with surrounding prose/code, previous/next HTML links and actual
destinations, and matching EPUB nav entries. This is rendered-file/context
review; no visual browser screenshot or human edition verdict is claimed.
Both committed diffs pass whitespace checks; both task trees remain clean.

Source independent logs: target/p12-a01/s02/cdc-{fresh,check,focused,cited}.log
and cdc-book-controls{,-scoped}.log; the authored Lykn runner is
cdc-book-controls.lykn in the same ignored directory. Book independent logs:
target/p12-a01/s02/cdc-{fences,render,test-build}.log, formats in cdc-book/.
All earlier CC failures and original populations remain separately preserved.

## Row walk and bubble-up

| Row | Independent disposition |
| --- | --- |
| S02-01 | done: original true/false results and exact once-only effects on all6 routes |
| S02-02 | done: sequence/catch/finally/kernel/statement-tail roles; canonical defaults; malformed no-panic control |
| S02-03 | done: nested bind/call/default consumed negatives, no output and source diagnostics |
| S02-04 | done: S01 abrupt plus tailtry13/13 and full anonymous/checked-exit/NoValue controls |
| S02-05 | done: fresh own bin/packages, all routes/cold payload, full gate and committed citations |
| S02-06 | done: six lesson pages reviewed; correct statement catch teaching, prior useful content retained |
| S02-07 | done:22/22 fences,14 native positive runs/3 negatives, normal formats/15 tools/rendered navigation |
| S02-08 | done: exact clean pair, preserved assignment/correction/evidence, independent review/retro and scope walk |
| S02-09 | pending: live target synchronization, normal push/readback and actual CI/Book publication |
| S02-10 | pending: final close planning synchronization/push/readback |

Specified versus delivered behavior and Book scope match the bounded TGRD
repair plus S01 receiving obligation. No broader try semantics, ADT/reader,
dependency/config/stager, app/renderer/Chapter39 or Project07 population was
silently included or closed. C02's implementation/Book capability is accepted;
formal slice close and next dispatch wait for09/10 actual delivery.

## Verified remote delivery — 2026-12-16

All required live refs were fetched after local acceptance. Main stayed
7f7da5ab, release/0.6.x d1680619, Book main222035bf, and remote planning09f46da8;
each selected target was an ancestor of its accepted candidate, so no additional
rebase or substantive composition repair was needed. Original/rebased checkpoints
and S01 recovery refs remain intact. Clean release and Book-main homes were
FF-only integrated, normally pushed and read back at exact accepted pair
`97e959a45bef05baa45c78f06f752f09a44f8e8f` /
`38061f2eae7391f39743f17a2e896d40acf919b3`.

[Source CI49914705605](https://github.com/lykn-lang/lykn/actions/runs/49914705605)
completed success at97e959a4, including Rust integration, Rust/JS/Lykn,
documentation, lint, publishing tests and bundle-size jobs.
[Book publication49914720501](https://github.com/cnbbooks/lykn/actions/runs/49914720501)
completed success at38061f2e, covering normal formats/latest EPUB and Pages
deployment under the approved workflow. No language package was released.
The actual integrated release-home bin/packages were freshly rebuilt; its
abrupt/guard suite passes6/6 (target/p12-a01/s02-integration/{fresh,installed-route}.log).

Normal planning push/readback succeeded at
`0ec51ce7e672df7d078efe8fd23e49daf7a173da`, retaining the Project09 foreign
commit8d46e0ff and complete prior histories. Concurrent P09 dirty paths/index
were neither staged nor included by CDC. This final close receipt follows in
an explicit-path planning commit/normal push. S02-09/10 now done; all10/10
close. S03 may be issued after this receipt reaches remote planning. Arc
composition remains independently open.
