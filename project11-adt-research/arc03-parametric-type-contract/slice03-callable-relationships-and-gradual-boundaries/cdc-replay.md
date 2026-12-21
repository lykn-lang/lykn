# S03 independent design and Book verification

2026-12-20. Reviewer `/root/pt02_cdc`, requested Sol 6.1/high, under the
recorded Autonomous Mode assignment. Luna authored the design return;
the arbiter integrated the contract, controls and private Book. This reviewer
independently ran the release controls and assessed the integrated candidate.

**Ready for Operator discussion. No unresolved material design-review
finding.** CA-01–05 meet their research-stage obligations with the limits
below. This verdict grants no adoption of generic function/callback syntax,
constraints, implementation, publication or advancement beyond authorized S03.
Accepted S02 Option A/typed bind is preserved; `:where` remains future design
space. PT-03/05/06/07 still await the recorded language-review gate.

## Reviewed candidate and complete row walk

Planning `6705b2913609868c15cd1c87a918de4696e2f359` and paired Book
`936c313c6a28d2b2c7d4826388ec37f334872504`, plus the explicitly dispatched
Book source delta to `21528e63e786b6623a0cfc9b342924dfd4b0c1a9` and its
completed HTML/EPUB outputs. Compiler is unchanged release `c2fdff16`,
using the actual integrated executable and substrate in the retained
[independent replay](artifacts/independent/replay.md).

Read the full S03 plan, prompt, five-row ledger, original CC return,
[callable contract](artifacts/callable-contract.md),
[matrix](artifacts/callable-matrix.md),
[release controls](artifacts/release-controls.md),
[Book receipt](artifacts/book-receipt.md), accepted S02 syntax decision and
the canonical future `:where` note. Read all six Chapter 10 pages and the
dispatched source delta, including the configuration and remote-data examples.
No opening CA row disappeared; no no-op or slice-obligation deferral is needed.

| Row | Research disposition | Independent assessment |
| --- | --- | --- |
| CA-01 | done, reproduced by review and real baseline runs | Definition bodies are checked once with rigid parameters; each direct call receives fresh variables. Uncalled constant identity is rejected by the proposal, not specialized from callers. Monomorphic callback instantiation, unannotated generic value escape, recursion, mutual-recursion deferral and captured monomorphic closures are distinguished. Existing release accepts the bad definition; unsupported generic heads panic natively, so no implementation claim is made. |
| CA-02 | done, reproduced by relationship derivation | Followed identity, map-result, map-error, and-then-result and fold-result through input, callback and output slots. A/B/E/F/R identities, invariant existing containers, explicit error mapping, one shared fold result, missing E, expected-result constraints, normal-exit joins and throws agree across contract/matrix/chapter. First delivery uses equality; proposed variance directions introduce no hidden subtype hierarchy or any-based conversion. Callback bodies must establish results rather than merely borrow desired annotations. |
| CA-03 | done, reproduced by counterexamples and source review | Unknown and deliberate any do not solve rigid parameters. Broad function gives no relationship. Reachable writable paths, captured aliases, nested argument effects, normal continuations and shared nested objects invalidate facts conservatively. Stable primitive snapshots survive. Authored surviving checks/reconstruction are distinguished from stripped assertions; an owner token never proves A/E or current payload validity. Runtime and declaration limits match the real replay. |
| CA-04 | done for the private research draft, reproduced with stated render limits | Accepted type syntax and proposed callable syntax are labelled separately. All six pages preserve the generic setting, configuration policy, explicit causes/path, four-step loader and equivalent sequencing, REST absence/error distinction, cache states and UI lifecycle. The additional source delta restores the inference/checking diagram, type-slot card, smaller error alternative, desired diagnostic and HTTP status field. Five runnable fences were freshly extracted and executed in all three routes. HTML/EPUB content, package entries and chapter links were independently inspected. Device pagination/visual layout is not claimed. |
| CA-05 | done, independently reproduced | This separate context challenged the proposal using its prior 13-input replay and a fresh 17-input integrated replay, including the minimal unsupported-head pair. All five CA rows, accepted decisions, remaining language choices, Book limitations and receiving work are accounted for here. |

## Executed and retained evidence

Retained earlier [13-input observations](artifacts/independent/observations.json)
and [captured-alias result](artifacts/independent/capture.json): `cmp` confirmed
the integrated copies are byte-identical to the reviewer's original results.
The compiler, fixtures, runtime and relevant claims are unchanged. These are
retained independently reproduced observations, not claimed as fresh executions.

Fresh replay used the real integrated `bin/lykn` SHA-256
`7464d75baa588913dc1ee91949fbf0566750aa2f45ee7e61b974b782e72585ab`, Deno
2.9.6 and the prepared offline cache. Copied the actual 17-input driver and
fixtures to new reviewer-owned paths, then compiled/executed each route with
fresh distinct outputs. Raw statuses/stdout/stderr:
[final observations](artifacts/independent/final-observations.json).
Native check, checked compile and stripped compile each give exit 101 for
`list-name` and the full generic `head`; stderr identifies
`BindingOccurrence::project`, `binding.rs:207`, expecting an atom. The
otherwise identical `plain-name` succeeds. Public rejects the list name with
`func: first argument must be a function name`. No abstract result annotation,
call or callback is needed for the minimal crash. D-2612-FHED is a real
unsupported-input diagnostic/migration obligation, not proof that generic
syntax is otherwise implemented.

The fresh run also confirms the callable-slot/bind rejections, list-return
divergence, bad uncalled/called return distinction, selected callback error,
mutable alias read and ordinary `:where` data. Public has no stripped route.
Runner compilation produced unused-binding warnings for loop-used names;
actual process results, including failures, remain in the JSON. No fake
compiler/service, Python, network research, new dependency or production edit.

## Paired Book checks

Ran the retained Lykn fence reader against the actual Book `21528e6` sources:
[final reader log](artifacts/independent/final-read.log) contains 38 Lisp
blocks: five runnable and 33 explicitly skipped previews/errors/fragments.
All five freshly extracted runnable blocks pass native check and all three
compilation/execution routes, producing respectively `Hello, Alice`,
`port 8080`, `0 g`, `42 42` and `42 changed`. The future examples are reader
accepted only; they do not pass current generic checking.

`unzip -tq book/epub/Lykn.epub` succeeds. Independently extracted the six
actual chapter entries, Chapter 5 bridge, OPF and navigation. The rendered
HTML and EPUB contain the restored diagram/explanation, type-slot card,
smaller ConfigError alternative, desired diagnostic and status/message case.
The six repaired chapter links target existing HTML entries; the new pages
occur in the EPUB manifest, spine and table of contents. Source reading and
the generated content preserve preview notices, code and tables.

I did not rerun the arbiter's mdBook/build-tool suites or alter the Book
worktree. Their reported build exits remain attested; archive integrity,
rendered contents/links and runnable examples were independently checked.
The local UI viewer attempt failed with an expired continuation. No device
reading, screenshot/visual-layout or pagination assessment is claimed. This
limit does not block discussion of a private research preview; receiving
production Book delivery still owes its usual visual/readability gates.

The Book receipt at planning `6705b291` still describes `936c313` and 36
blocks. The arbiter has explicitly undertaken the receipt/current-status
update for `21528e6`, 38 blocks and the two added skipped blocks. Preserve
that update and these fresh observations in the final close; do not leave
the historical count as the final candidate's current status.

## Bubble-up, decisions and remaining work

The reviewed recommendation composes with accepted S02. It proposes the named
rank-1 head and monomorphic `(:function (...) result)` type, equality-based
first delivery, local solving, abstract-body checking and conservative effects.
The Operator still chooses whether to adopt those callable rules. No new
constraint grammar, keyword reservation, dictionaries, dispatch, trait system
or constrained release scope follows from retaining a `:where` design position.

S04 must assign concrete Project03 receiving scopes, migration/diagnostics,
trusted interface/version policy, declarations and implementation composition.
Carry D-2612-FHED and D-2612-RLST into real two-compiler acceptance, including
malformed input and stripping. PA/PG implementation must activate all generic
examples as actual positive/negative tests, prove imported owner/result trust,
and verify effect invalidation and snapshots. Optional packages remain RP-07.
The complete loader needs real good/bad files; the REST/UI sketch needs a real
HTTP consumer before any working-application claim. Guides 05/06 and paired
feature/Book revisions remain receiving delivery duties.

The existing S04 integration slice can carry these findings; this review
requires no structural arc rescope. Final ledger/close integration is the
arbiter's next action. This research acceptance is not arc closure, a language
decision, or permission to start the next slice.
