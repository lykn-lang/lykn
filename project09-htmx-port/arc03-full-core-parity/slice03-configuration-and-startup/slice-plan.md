---
status: complete
version: "1.6"
---

# Configuration and startup

Deliver actual page configuration and declarative event handlers through lib/htmx.
Closed locally at57b91ad06525380c4a8bb2a841a5bc4360663f16 with independent
six-row acceptance81258851 and [CDC reconciliation](cdc-verification.md).
All full-core follow-through remains owned; ordinary S04 is dispatched next.
Entry candidate is 388ce36794c6cf5127f8db61d6faa3ad1a717d96 in source worktree
/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc03-core, branch
codex/project09-arc03-core-parity-verified. S02 final root gates and native proof
pass; independent acceptance ad052137 and CDC reconciliation now authorize
implementation entry. The original prepared packet held dependent edits until
that acceptance while permitting intake. The arc's Autonomous scope/model and
local-only authority persist without a per-slice Operator pause.

## Contract and implementation decisions

Binding source is upstream fa978b24e75fb03c137bf2cdae4fef0e711cf8a1. Its 36-key
config object is mutable and plain. Implement every exact default, including
nested arrays/responseHandling values, without claiming the still-unimplemented
consuming policies. Meta lookup uses the first meta[name=htmx-config], JSON.parse
with logError/null on malformed input, and truthy parsed values cause a shallow
Object.assign({}, currentConfig, parsed) replacement. Falsy parsed values or
missing/malformed metadata preserve object identity. Unknown enumerable keys
are retained. Do not deep-copy nested defaults or mutate the retained old object.

Runtime reads must use canonical htmx.config dynamically, including requests,
inheritance, disable and swaps, so ordinary external whole-object assignment is
effective. Preserve its upstream plain data-property semantics; no accessor or
Proxy for identity synchronization. Rebind the existing Lykn-only named config
export at the internal bootstrap meta replacement so imported bindings, default
htmx and the explicit browser entry share the merged object. That extra binding
need not follow an arbitrary later external assignment to htmx.config; document
this distinction and observe it separately. Root agreed this boundary explicitly.
The compiler supports a sanctioned kernel:let/kernel:= live export; CDC proved
owner→facade→consumer actual pinned compilation and Deno execution, described in
cc-prompt.md. This is a narrow need for a replaceable exported binding.

Before initial BODY process/load, merge metadata then insert indicator CSS iff
includeIndicatorStyles !== false, using current indicator/request class names
and optional inlineStyleNonce exactly as source. Preserve S01 initial/late
ordering and one bootstrap. Current default swap/inheritance/disable policy
consumers must demonstrably use the new object; config schema presence alone is
not implementation of history, responseHandling, scripts, transitions or other
future consumers. BODY abort/history startup wiring remains S06/S08.

Add wildcard hx-on discovery, suffix normalization, live evaluation permission,
disabled guard and owned listener teardown to actual process/swap paths. Before
initNode callbacks, remove/rebuild wildcard handlers on every process, including
unchanged hashes. Discover root plus descendants and real DocumentFragment/
ShadowRoot children with source-equivalent XPath/DOM traversal semantics, without
a top-level browser constructor that breaks cold imports. Exact hx-on/data forms,
htmx- and double delimiter shorthands, lazy one-function-per-listener cache and
Function.call(element,event) behavior are binding. maybeEval tests live allowEval
before the inner disabled guard; allowEval=false emits evalDisallowedError with
no handler execution. Malformed metadata is parse logging, not this event.
Deinitialization removes all owned wildcard listeners on reprocess and cleanup;
do not lose request listeners/hash state when attaching wildcard-only nodes.

The upstream dynamic JavaScript attribute contract is intentional compatibility
scope. Source guide 09 ID-31 forbids application eval; this product translation
must preserve the authorized external contract through a narrow guarded native
Function constructor authored in Lykn. Do not turn it into a general helper or
new eval mechanism. All NEW research/observer/helper logic stays Lykn. Immutable
original upstream handler bodies may be carried verbatim as contract input data
with exact source lines, rather than authored replacement JavaScript helpers.

## Acceptance population and future ownership

Map all17 declarations in hx-on-wildcard.js (11,18,25,36,47,58,69,79,90,102,116,
136,143,150,176,194,222). The 15 ordinary handler/discovery/cleanup/eval cases are
current; load136/revealed143 keep their wildcard registration source disposition
and depend on S04 trigger delivery. Security.js173/180/188/201 adds actual own/
ancestor static and dynamic disable sequences. Shared native dispatch can verify
handler behavior without pretending htmx.on/off/trigger APIs exist; their exact
public API assertions stay S09. internals.js212 private getMetaConfig return
assertion stays S09, while actual absent metadata behavior is observed here.
All11 config.js responseHandling cases remain S07 effective-policy obligations.
The full arc denominator remains862 ordinary declarations+1 skip/50 files.

Native paired cases cover pre/post-DCL retained config identity, plain object and
nested sharing, missing/truthy/falsy/malformed metadata, metadata-controlled real
swap or inheritance, default/disabled/custom/nonce styles, external canonical
replacement, root ESM no-global and same-runtime dual ESM identity, and genuine
classic behavior. Wildcard cases use real clicks/requests and actual DOM events
for custom events, exact payloads/this identity/multi-line/multiple handlers,
reprocessing and replaced descendants, eval denial and disable. Preserve actual
native versus programmatic dispatch distinctions and intermediate state.

## Ownership and evidence

CC owns only source paths enumerated in cc-prompt.md plus artifacts/reproduction.md
and proposed closing-report.md here. Reviewer owns artifacts/reviewer-report.md;
root owns artifacts/root-ui-receipts.md until handoff; CDC owns plans/ledger/
verification/retrospective. Artifacts are needed for exact command/asset identities,
source assertion mapping and primary native observations. No other artifact tree.
Actual CLI build/dist, fresh generated-manifest consumer, cold/core/no-import
checks, genuine IIFE and final clean no-dist test-suite plus canonical make check
remain mandatory. Root overlaps the last two with native/review on immutable SHA.
No integration, remote actions, compiler fix, SSE or unrelated Arc08 changes.

## Author readiness and assignment history

CDC inspected current388 config/process/request/swap/bootstrap code and exact
upstream schema, mergeObjects/parseJSON/meta/style/ready, wildcard discovery/
normalization/evaluation/teardown/process functions, all17 wildcard bodies and4
security bodies. Applied source guides 04 ID01/02/07/08 (identity/shallow merge),
06 ID06–08 (live closures/cache), 09 ID37–41 (explicit mutation/escape/type rules),
and 00 kernel passthrough. Binding source behavior resolves guide preferences;
concrete cold/live-export and native discriminators reject stale config captures,
mutation-in-place, duplicate handlers and class-name/default guesses. The packet
fits this coherent bootstrap/process increment with review headroom. Private
names and fixture factoring remain local discretion. No unresolved design choice.

Initial cc-prompt.md was dispatched after independent S02 acceptance ad052137
and CDC reconciliation at exact388. CC first completes its canonical S02 report
placement while loading this packet, then implements under the new allowlist.
Prompt reading item3 uses guides/... as shorthand for actual source docs/guides/...
(clarified before dependent edits); all named sections and obligations remain.
No Operator pause. Final implementation assignment was cc-prompt-iteration03.md, which records
root's b2e duplicate-driver-binding correction and requires actual emitted-module
syntax validation. Iteration02's guard-completion repair passes at8fbb, while
iteration01's metadata defect is fixed and natively witnessed. History remains.

Version1.1 records dispatch, the resolved guide path and unchanged entry pin.

Version1.2 preserves the first correction: exact1c6 build/gates/default checks
were green, but independent generated-output inspection found getMetaConfig's
tail try returned undefined, skipping truthy metadata. Use explicit captured
result/return compatible with the existing compiler policy; no compiler scope.
Fresh real truthy-meta identity/policy observations remain required CS02.

Assignment history: initial cc-prompt.md dispatched after S02 acceptance from388;
returned through provisional1c6. cc-prompt-iteration01.md, issued2026-12-14 after
that initial prompt, is active for explicit parse-result repair and preserves
guide-path/baseline clarifications. No criterion or full-core obligation changes.

Version1.3 records the authorized unissued trigger split in arc-plan1.5. Issued
S03 references to future S04 load136/revealed143 delivery now resolve to Slice11
timed/viewport delivery, executed immediately after ordinary Slice04. Registration
and ordinary wildcard behaviors remain this slice; public API assertions stay09,
queue scheduling06. No S03 criterion is reduced and original prompts are preserved.

Version1.4 records the second correction after frozen74ab: full positive cases
are retained, but eight guard runs timed out because observer parentheses made
their case arms extra discarded if operands. Root released the fixture; fresh
generated-output inspection and complete native guard sequences are required.
Assignment cc-prompt-iteration02.md succeeds iteration01 and is active; no
product defect or compiler-fix authority is inferred from this fixture failure.

Version1.5 preserves the third correction: added first-handler projection
duplicated a driver binding in frozen b2e, so actual browser modules failed to
parse. Corrected57 sources pass CDC's real browser-bundler syntax validation;
plain Deno check0 on the exact bad global output did not catch this failure.
Final native fragment setup occurs after initial BODY process to exclude startup
rescue. Current iteration03 retains all earlier successful and failed packets.

Version1.6 closes all six bounded rows after actual final57 native fragment/
dynamic controls, exact clean no-dist suite/Make and distinct review81258851.
The source lease passed from old CC through CDC to fresh ordinary S04 CC under
f9217d0c. See canonical closing-report, CDC verification and retrospective;
the historical artifacts proposal and all three iterations remain preserved.
