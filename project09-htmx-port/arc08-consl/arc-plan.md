---
project: project09-htmx-port
arc: arc08-consl
status: active
version: "1.13"
planned-release: null
depends-on: [arc01-compatibility-baseline]
related: [project07-core-library-research, project03-language-evolution]
---

# Console standard library

Deliver `@lykn/consl` as a separately opt-in Lykn standard-library package
under `lang/lib/consl/`. One root import gives callers all 19 standard
console methods, the current host's additional console members, and the
Lykn conveniences `log-lines` and `log-lines-with`. The htmx port is the
first intended product consumer. The package also works on its own.

Planning is in `.worktrees/planning` on `planning`, under the existing
Project 09 arc layout. On 2026-12-13 the Operator selected this package name,
one import, the full standard method surface, native host pass-throughs,
and the two line helpers, as a supporting arc of the htmx port. The target
tagged release and package publication remain separate decisions. The later
explicit language release-branch promotion is recorded below. Slices01–03 are closed and the
[acceptance ledger](ledger.md) is open.

## Active execution authority

**Current final status:** Slice05 closes all four CD rows on independent
language aba88478 and Book f6fc842 acceptance; see its
[close](slice05-docs-and-examples/closing-report.md),
[verification](slice05-docs-and-examples/cdc-verification.md) and
[retrospective](slice05-docs-and-examples/cdc-retrospective.md). CL-06 is done.
Root's language promotion7fb021a3 and terminal GitHub CI are successful. Book
is a verified local candidate, not promoted. Slices01–03 remain closed; S04,
CL-04/05 and formal arc close remain blocked on the required accepted public
htmx event/logAll/logNone/custom logger contract. Accepted57b91ad now has a real
meta parse-error console call, but root directs no unilateral partial split/
composition. No other arc is dispatched. The permission/cutoff records below retain
their chronology; this final status governs current disposition.

**Language promotion completed by root:** after independent task acceptance and
the separately approved combined-history compatibility review, root promoted
and normally pushed exact `7fb021a320762b9cfc7059081071ae29d6b7d015`, tree
`d0bbd81ca2581805ab7e59bcb8faedde2d5334b5`, to GitHub release/0.6.x. Local,
tracking and fresh remote-ref reads agree; the release worktree is clean and the
range has zero merge commits. Exact final make check passed1711 tests/76steps,
485 docs/0 failures, separate SKILL12/0, and staged module bytes match the actual
Deno/in-app cabc519a anchor. See the original root
[promotion receipt](slice05-docs-and-examples/artifacts/root-promotion/root-release-promotion.md)
and complete final logs beside it. The combined compiler's narrow ScopedLet
observer support received separate independent Luna Rust review; its disclosed
future coverage watch item is not represented as proven production loss.
GitHub CI was still in progress at that receipt's cutoff; the later immutable
[terminal receipt](slice05-docs-and-examples/artifacts/root-promotion/root-release-github-ci.md)
records exact-head success of all six jobs and completed monitoring.
This is language-only promotion: Book and the actual htmx adoption/formal-arc
gates below remain independent and open. No Book main integration was done.

**Slice05 language component accepted:** the SAME distinct Luna6/high reviewer
accepted exact `aba8847831bc2bb230711e8a1414549263c335cf` after one corrective
review cycle, with1711 tests/76steps and485 docs/0 failures on both exact full
gates. See [independent component review](slice05-docs-and-examples/artifacts/source-review.md)
and [CDC reconciliation](slice05-docs-and-examples/artifacts/source-reconciliation.md).
All17 human-reviewed layout digests remain unchanged. The later independent
Book/whole-Slice05 close above completes CL-06, while actual htmx composition
still prevents formal arc close. Root alone performed the separately authorized
release composition and validation.

**Source promotion update (2026-12-14):** Duncan separately authorized ROOT,
after successful independent acceptance and validation, to integrate accepted
LANGUAGE consl package/docs/examples work into release/0.6.x with linear history
and push it to GitHub. Root owns isolated composition, upstream drift/authority
reconciliation, exact final make check/runtime replay, workflow-effect review
and push. This CDC and all source/Book contributors remain prohibited from
mutating release/origin/remotes; task branches stay stable. Root observed
904b13a5 locally versus GHfc7b5277 at commonfede5999 (14 local-only/15 GH-only,
no equivalent patches). Duncan subsequently explicitly approved root combining
both histories and publishing the fourteen existing local commits alongside
the eventual independently accepted corrected language work. Root will build
and validate that isolated combined baseline first. This does not delegate any
fetch/rebase/merge/push to contributors or accept candidate75665098, whose two
guide completeness corrections are pending. Exact Slice05 task verification is
not replaced by that integration
work. Book remains a separate local candidate: no Book main/push approval.
No package publication or other-arc dispatch is authorized. Actual promotion
must be recorded from root's final receipt, never inferred from this permission.

**Current remaining-slice authority (2026-12-14):** Duncan authorized remaining
Arc08 work and formal arc close with the same Sol6.1/high CDC and distinct
Luna6/high implementer/reviewer. [Slice05](slice05-docs-and-examples/slice-plan.md)
closed independently: its [issued prompt](slice05-docs-and-examples/cc-prompt.md)
pins current clean source/Book worktrees, approved accepted-package composition,
real doc/example/book gates and preserved Operator golden review. Slice04's
[actual caller gate](slice04-htmx-logging-adoption/slice-plan.md) is blocked:
accepted Arc03 57b91ad exposes version/config/process without logAll/logNone or
custom logger. Its new real meta parse-error console:error is explicitly
recorded partial substrate, not the full required public logging contract.
Planned Arc03 Slice09 owns that prerequisite.
No dirty Arc03 code is borrowed and no fake logger may supply adoption proof.
CL-04/05 and formal arc closure remain open until actual caller/composition
criteria pass or the Operator explicitly amends the plan. No other arc or
publication is authorized. Earlier execution endpoints below are historical.

**Current Slice03:** Duncan authorized only the two iterable helpers in the same
Sol6.1/high CDC and distinct Luna6/high CC/reviewer Autonomous Mode. Source is
`.worktrees/project09-arc08-slice03`, branch
`codex/project09-arc08-slice03-consl`, based on accepted 877c8cb8. See its
[plan](slice03-iterable-log-helpers/slice-plan.md) and
[assignment](slice03-iterable-log-helpers/cc-prompt.md). Root owns actual staged
Deno/browser/native-error transport; CC owns package/tests and full gate; reviewer
replays exact candidate separately. Endpoint is Slice03; no htmx/docs rollout,
compiler expansion, integration or later slice is authorized. Prior authorities
below are retained as historical context.

**Slice03 endpoint reached:** accepted source
`6a8230512c3c814cae60eb52c14e2dd9373215bc` adds both helpers on the accepted
native façade. See [close](slice03-iterable-log-helpers/closing-report.md),
[independent acceptance](slice03-iterable-log-helpers/cdc-verification.md) and
[retrospective](slice03-iterable-log-helpers/cdc-retrospective.md). Real staged
Deno/in-app output, unary streaming order, exact errors/cleanup, immutable helper
descriptors and independent full-gate replay passed (1,678 tests/76 steps,
482 docs, zero failures). CL-03 closes; CL-01/02 gain regression evidence.
CL-04 stays open for actual htmx composition; Slices04–05 remain pending.
No structural plan change or later dispatch is needed or authorized. This closes
the current Slice03 authority above; earlier endpoint statements below are
historical. Source remains unintegrated and the declaration shim limitation
remains explicit.

On 2026-12-14 Duncan authorized Slice02 only in the same Autonomous
Mode with Sol6.1/high CDC and the reused distinct Luna6/high CC/reviewer contexts.
Its dedicated source is `.worktrees/project09-arc08-slice02`, branch
`codex/project09-arc08-slice02-consl`, based directly on accepted fa6441ea;
the newer release remains separate. See the [Slice02 plan](slice02-live-host-members/slice-plan.md)
and [assignment](slice02-live-host-members/cc-prompt.md) for the explicit live
reflection/read-only mutation contract. Root owns browser transport/observation
and the isolated real existing-data witness; CC owns source/tests/staged Deno.
Endpoint is Slice02; no helpers/docs/htmx, integration or subsequent slice is
authorized. Slice02 is now closed at `877c8cb8bd62be072214baebe655d99368bc5d04`:
see its [close](slice02-live-host-members/closing-report.md),
[independent acceptance](slice02-live-host-members/cdc-verification.md) and
[retrospective](slice02-live-host-members/cdc-retrospective.md). Real staged
Deno/browser/live-data/readonly/reflection checks and both full gates passed.
CL-02 closes; CL-01 regression is retained; CL-04 and Slices03–05 stay open.
No further slice is dispatched. The following Slice01 authority is historical.

On 2026-12-14 Duncan selected Autonomous Mode for Arc08 Slice01, with
GPT-6.1 Sol/high CDC and GPT-6 Luna/high for one CC and one distinct
read-only independent reviewer. The current execution endpoint is Slice01;
Slices02–05 remain pending. Source is the dedicated non-default branch
`codex/project09-arc08-slice01-consl` in
`.worktrees/project09-arc08-slice01`, created from clean `release/0.6.x`
at `78ffea1d2d93d8f4ed18ed4ee2ef11be89a4df7a`. CDC owns planning and
closure; CC owns source/index/generated output until its candidate commit;
the separate reviewer checks stable committed input read-only. Root owns
actual in-app browser observation. See the
[Slice01 plan](slice01-standard-console-package/slice-plan.md) and
[preserved assignment](slice01-standard-console-package/cc-prompt.md).
Local scoped commits are authorized; integration, rebase, pushing, remote CI,
publication and release are outside this assignment.

Slice01 is accepted at `fa6441ea9fb2ed74549586e1f4fd9b0825837b33`, with
19 native pass-throughs, actual staged fresh Deno and in-app browser execution,
exact-byte reconciliation and independent full-gate replay (1667 suite tests,
76 steps and 482 docs; zero failures). See the
[close](slice01-standard-console-package/closing-report.md),
[independent verification](slice01-standard-console-package/cdc-verification.md)
and [retrospective](slice01-standard-console-package/cdc-retrospective.md).
This is a dedicated-branch candidate, not an integrated release; the live 0.6.x
tip moved during work and requires future authorized drift review/replay.
CL-01 is closed, while composed delivery CL-04 and Slices02–05 remain open.
The Slice01 execution endpoint was reached before the new Slice02 authorization.

## Public contract

Proposed root default import and call-site shape, once the package
specifier resolves through the consumer's import map:

```lykn
(import "@lykn/consl" consl)

(consl:log "request" request)
(consl:time-log "render")
(consl:log-lines #a("first" "second"))
(consl:log-lines-with format-value #a("hello" 42 true))
```

| Portable group | Count | Lykn member names |
| --- | ---: | --- |
| Logging and inspection | 11 | `assert`, `clear`, `debug`, `error`, `info`, `log`, `table`, `trace`, `warn`, `dir`, `dirxml` |
| Counting | 2 | `count`, `count-reset` |
| Grouping | 3 | `group`, `group-collapsed`, `group-end` |
| Timing | 3 | `time`, `time-log`, `time-end` |

The [WHATWG Console Standard](https://console.spec.whatwg.org/#console-namespace)
defines these 19 methods. Each forwards to the current host method with the
native console as receiver, preserving all argument values, identity and
order, omitted arguments, the exact return value and any thrown error.
The native console owns rendering, counters, groups, timers and severity.
Import and member lookup remain free of logging, host writes and changes to
console state. Calling a method has the normal native effects, shared with
direct calls. Check browser caller attribution for log and trace when choosing
the forwarding mechanism.

The same object exposes additional members the host actually supplies.
A callable member uses the same receiver and argument contract. Data and
accessor members remain live reads from the native object with native
receiver semantics. Resolve the member at access time. Preserve ordinary
availability checks and exact host keys, including symbols where exposed.
Missing extras look absent and read as undefined. The façade owns
`logLines` and `logLinesWith` and delegates the other names. The planned
writing policy keeps the host global and its members outside the façade's
mutation surface.

Deno 2.9.6 exposed 24 methods in the earlier real scratch CLI check. The
five beyond the standard are `profile`, `profileEnd`, `timeStamp`,
`createTask`, and `context`. That observation also found the live-capable
`indentLevel` state and two symbol-keyed values. The engine sources show
other extensions, including Firefox's `exception`, WebKit's `record`,
`recordEnd`, `screenshot`, and `takeHeapSnapshot`, and V8's inspector
`memory` accessor. These observations illustrate the runtime-dependent
surface. Tests record availability at the actual runtime pin.
[Firefox Console IDL](https://github.com/mozilla/gecko-dev/blob/master/dom/webidl/Console.webidl) ·
[WebKit console bindings](https://github.com/WebKit/WebKit/blob/main/Source/JavaScriptCore/runtime/ConsoleObject.cpp) ·
[V8 inspector console](https://github.com/v8/v8/blob/main/src/inspector/v8-console.cc)

`log-lines` accepts a synchronous iterable and issues one call to native
`log` per yielded value in iteration order. `log-lines-with` takes a
formatter first and the iterable second. It calls the formatter once with
exactly the current value, logs the result as a single argument, then advances
to the next value. Both return void. Empty input emits nothing. The helpers
preserve host object inspection and embedded newlines. Iterator, callback and
native logging failures propagate, retaining completed calls and normal
iteration cleanup.

## Design and starting evidence

Use the native console as the sole state owner. A small surface-Lykn
forwarding mechanism and a default façade are the preferred shape. Native
binding at lookup is worth checking first because it preserves the receiver
without an extra authored call frame. For host extras, prefer runtime
delegation over a fixed per-browser name list. An ordinary JavaScript Proxy
over a separate façade target is one candidate. Prove live lookup, receiver
binding, property existence and reflection invariants on the selected
compiler and hosts before choosing the final implementation. Keep any
browser-dependent behavior in the host. Use `for-of` and a unary call for
the line helpers.

Source reconnaissance used Lykn's `.worktrees/0.6.x` worktree on
`release/0.6.x` at `78ffea1d2d93d8f4ed18ed4ee2ef11be89a4df7a`.
This is a planning reference. Select and rebuild the actual compiler at
dispatch. The surface reference documents default imports, native receiver
binding and iteration. The repository stages workspace members from their
package roots. Earlier scratch execution with Lykn 0.6 and Deno 2.9.6
confirmed that the multi-clause `format-value` in `examples/surface/contracts.lykn`
prints the expected three lines through a unary loop and rejects direct use
as a JavaScript array map callback, which passes three arguments. Use that
same Lykn definition as the discriminating line-helper test.
[Surface forms](https://github.com/lykn-lang/lykn/blob/78ffea1d2d93d8f4ed18ed4ee2ef11be89a4df7a/docs/guides/00-lykn-surface-forms.md) ·
[Build and dist guide](https://github.com/lykn-lang/lykn/blob/78ffea1d2d93d8f4ed18ed4ee2ef11be89a4df7a/docs/guides/15-lykn-cli.md#id-04d-lykn-dist--stage-packages-for-publishing) ·
[Contracts example](https://github.com/lykn-lang/lykn/blob/78ffea1d2d93d8f4ed18ed4ee2ef11be89a4df7a/examples/surface/contracts.lykn)

Follow the [approved opt-in stdlib model](../../project07-core-library-research/project-plan.md#core-library-research)
and [Arc01's verified packaging route](../arc01-compatibility-baseline/closing-report.md).
Build the real `lib/consl` member with `lykn build` and `lykn dist`.
Check generated manifests, entrypoint, actual JavaScript and claimed
declarations. Exercise resolution by package name from a fresh consumer
outside the source and build trees and execute the browser artifact through
the project's in-app browser route. Inspect real retained import graphs.
An app with zero stdlib imports retains zero stdlib payload. A standalone
`consl` consumer imports neither htmx nor SSE. Keep published exports intact
and quantify the retained façade in actual application bundles. A
[forwarding declaration shim](../arc07-exported-adt-compatibility/slice01-compiler-and-package-witness/cdc-verification.md)
by itself provides no evidence of usable staged public types.

## Slice breakdown

| Slice | Usable increment | Input |
| --- | --- | --- |
| 01 Standard console package | A real `lib/consl` package with one root default import and all 19 native methods. Stage it, resolve it by package name in a fresh consumer, and prove the base surface in Deno and the in-app browser. | Arc01 packaging/browser route and an approved compiler/source pin |
| 02 Live host members | Extend the same import to the host's extra methods, data and accessors. Check lookup, absence, reflection, receiver, results and native state on actual hosts. | Slice01 forwarding contract and package |
| 03 Iterable log helpers | Ship both helpers through the same import with examples and a real multi-clause formatter witness. Stage the composed standalone package. | Slice01's native logging route. Work on the helper internals can run alongside Slice02 when ownership is separate. Compose both before accepting this slice. |
| [04 htmx logging adoption](slice04-htmx-logging-adoption/slice-plan.md) | Use the accepted package on a real approved Lykn htmx logging path, reproduce native event and error logging, and stage the actual package and browser artifacts. | Blocked on actual accepted caller; Arc03 Slice09 owns the public logging prerequisite. Slices01–03 accepted. |
| [05 Documentation and examples rollout](slice05-docs-and-examples/slice-plan.md) | Teach one consl import throughout the Lykn guides, book, surface examples and READMEs. Group consecutive logs and apply one formatter per line where the output contract allows. | Closed: all4 rows accepted ataba88478/f6fc842; source promoted7fb021a3/CI success, Book local. All17 human layout hashes reconciled; no #10 registry repin. Independent of still-blocked Slice04. |

### Slice 01 verification

Compare the 19 named members with the standard. Use real native calls in
Deno and an isolated browser page. Compare severity and variadic string
formatting, argument order and object identity where exposed. Exercise native
counts, groups and timers across direct and façade calls with distinct
labels, matching the native behavior for defaults and errors. Include a real
inspection case and a trace. Verify passive import, correct member spellings
and the installed entrypoint. Keep actual host output and tool exits.

### Slice 02 verification

Record the host's member descriptors and runtime version before exercising
the staged package. Check a real supported nonstandard method and preserve
its result, a live property or accessor, symbols, a missing name, normal
property lookup and no host property mutation. Use actual native state such
as current Deno group indentation, and browser features only when available.
Review façade property invariants independently. Treat a source listing of
a browser method as a candidate check until a real host supplies it.

### Slice 03 verification

Assert exact calls and output for empty and populated iterables, including a
non-array iterable and mixed values. Run the existing `format-value` witness
with exactly one argument per call, check interleaved formatting and logging
order, and assert synchronous error propagation and iteration cleanup. Verify
the installed root includes the 19 standard methods, live extras, and both
helpers. Retain the previous host and package checks on the exact composed
candidate. Document one import and the host availability rules.

### Slice 04 verification

At pinned htmx 2.0.11, `logAll` sets `htmx.logger` to a callback that
calls console log with event name, element and event detail. `logNone` sets
the logger to null. The public custom logger takes element, event name and
detail. Error reporting also calls native console error. Compare the port
against the pinned upstream scripts using real HTTP/events and the in-app
browser. Check the native log and error paths, actual values and ordering,
`logAll`/`logNone` transitions, existing event suppression, and custom logger
ordering and identity.
Keep the public htmx contract and the distinction between event objects and
formatted diagnostics. Check actual htmx and consl staged package resolution,
generated ESM and classic browser delivery, and the root/SSE import boundary.
[Pinned upstream logging functions](https://github.com/bigskysoftware/htmx/blob/fa978b24e75fb03c137bf2cdae4fef0e711cf8a1/src/htmx.js#L850-L865) ·
[Pinned upstream error and event path](https://github.com/bigskysoftware/htmx/blob/fa978b24e75fb03c137bf2cdae4fef0e711cf8a1/src/htmx.js#L2951-L3014)

## Scheduling and acceptance

Slices01–03 can proceed independently of the port's request, swap, ADT, and
SSE work. Slice04 consumes an actual approved htmx logging caller. The
dependency applies to the logging adoption path and its delivery evidence.
Arc05 composes the verified dependency with the chosen htmx package and
browser formats. The [existing lib/htmx gate](../arc01-compatibility-baseline/arc-plan.md#real-libhtmx-build-and-dist-gate)
and the project-level htmx, SSE and downstream application parity checks also apply.

Use the [arc ledger](ledger.md) to close the package and adoption claims.
Preserve source, compiler, host, generated artifact and consumer identities.
Run real source and runtime checks on the chosen final candidate, including
the canonical source gate `make check` for implementation changes. Use
real native console and browser behavior as evidence. Author source and
new verification logic in Lykn, use normal project commands, and retain
generated output under ignored target paths. Reconcile open package or
compiler issues with their owners before relying on affected behavior.
Pin each slice and issue its assignment when execution is authorized.

## Version history

- 2026-12-14 v1.13. Close Slice05/CL-06 after actual four-row source/Book/native/
  rendered reconciliation and retrospective. Record completed language push/CI
  separately from unpromoted Book. Preserve actual caller/composition criteria,
  open Slice04/CL-04/05 and blocked formal arc close; no other arc is dispatched.
- 2026-12-14 v1.12. Record actual root-owned language promotion/push to7fb021a3,
  exact combined-history compatibility acceptance and final native/source gates.
  CI remains pending at receipt cutoff; Book and actual caller/formal-arc gates
  remain open. Branch promotion is not a tagged release/package publication.
- 2026-12-14 v1.11. Record independent exact language component acceptance at
  aba88478 and unchanged human layout hashes, while Book/whole-S05 remain open.
  Refresh actual missing-caller check at accepted Arc03 388ce367. Separate root
  release compatibility/composition checks cannot replace these slice gates.
- 2026-12-14 v1.10. Record explicit root-only authority to combine both release
  histories and publish the fourteen prior local commits with eventual accepted
  corrected language work. Retain independent Slice05 acceptance, exact combined
  baseline/final validation, separate Book and missing Slice04 caller gates.
- 2026-12-14 v1.9. Record the new root-only post-acceptance LANGUAGE linear
  integration/push authority separately from the still unpromoted Book and
  pending broader upstream-drift composition. Slice05 uses unchanged selected
  models with disjoint same-Luna Book batches and retained independent review;
  missing actual Slice04 caller/formal arc gates remain open.
- 2026-12-14 v1.8. Activate authorized remaining Arc08 work and independent
  Slice05 rollout on explicit source/Book pins. Slice04 preflight finds no
  accepted real logging caller at Arc03 1539449b; preserve Slice09 prerequisite,
  actual adoption/composition and formal closure gates rather than substituting
  a demonstration. Golden review and integration authority remain explicit.
- 2026-12-14 v1.7. Close Slice03 on independently accepted composed helpers,
  actual staged Deno/in-app/native-error proof, exact final bytes and both full
  gates. CL-03 closes; remaining htmx/docs and integration/type gates stay open.
- 2026-12-14 v1.6. Open Operator-approved Slice03 at accepted 877c8cb8 with
  unary streaming/void/exception/normal iterator-cleanup and immutable owned
  helper descriptors resolved before dispatch; reuse real staged Deno/browser
  and native inspection-error fixtures. Slices04–05 remain pending.
- 2026-12-14 v1.5. Close Slice02 after independent exact-candidate native host
  pass-through/invariant/staged browser proof and full-gate acceptance; preserve
  actual host differences and pre-integration/type limits. Later slices pending.
- 2026-12-14 v1.4. Activate Operator-approved Slice02 at accepted fa6441ea,
  resolving Proxy projection/invariant and read-only mutation policy before
  implementation. Root supplies actual browser transport and bounded existing
  writable-data proof, with exact native restoration; later slices stay pending.
- 2026-12-14 v1.3. Close Slice01 on independently accepted native package,
  installed-consumer/browser bytes and full gates. Preserve runtime declaration
  limitations and future integration drift; later slices remain pending.
- 2026-12-14 v1.2. Activate Slice01 under the Operator-selected Autonomous
  roles and dedicated source pin; retain all later slices pending.
- 2026-12-13 v1.0. Record the Operator's decision to add `@lykn/consl` as
  an optional library arc of the htmx port and plan four staged increments.
- 2026-12-14 v1.1. Add Slice05 for the Lykn-facing documentation, book,
  README and example rollout, with evaluation-order and formatter-golden
  checks. It uses the accepted standalone package and can proceed alongside
  htmx adoption.
