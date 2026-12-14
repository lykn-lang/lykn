# CC assignment: configuration and startup

Project09 Arc03 Slice03. Requested implementation role is the existing Luna6/high
context /root/slice01_cdc/arc02_cc, distinct Luna6/high reviewer arc03_review;
CDC is Sol6.1/high, root owns actual in-app browser and isolated exact Make gates.
Read this initial assignment, slice-plan.md and ledger.md fully before dependent
work. Prepared from exact388ce36794c6cf5127f8db61d6faa3ad1a717d96; execute only
when CDC explicitly dispatches after S02 independent acceptance. No per-slice
Operator permission pause is required. Deliver a local reviewable source candidate,
not integration or release, and continue under the already approved whole Arc03.

## Ownership, preservation and restrictions

Source home /Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc03-core on named
branch codex/project09-arc03-core-parity-verified. Inspect actual worktrees,
branch, HEAD and status; preserve others' work. You are not alone. CC is sole
mutable owner of this source lease. Allowed source paths are lib/htmx/runtime.lykn,
lib/htmx/mod.lykn (only live re-export if necessary), lib/htmx/README.md,
test/htmx/cold-import_test.lykn, optional new test/htmx/config_test.lykn, and new
examples/htmx/arc03-config/{server,observer,driver-esm,driver-global,driver-dual}.lykn.
Preserve old arc03-dom fixtures and their assertions; reuse their real recipe as
reference, not a new copy of every old branch. No package/compiler/root manifest/
lock/Arc08/source-governance change without a necessary explicit amendment.
Planning ownership: this slice's artifacts/reproduction.md for intake/commands/
case map and proposed closing-report.md only. Reviewer owns its report; root owns
primary root-ui-receipts.md until handoff; CDC owns plans and ledger/close.

All authored helper/script/orchestration/validator/evidence-processing/JSON/
command-construction logic MUST use Lykn. Native shell/CLI is direct invocation
and simple filesystem lifecycle only. No Python execution is permitted; no
specifically authorized temporary parity exception exists. No handwritten JS/
Node/Ruby/etc research helpers, mocks, fake XHR/DOM/time/services/CLIs/harnesses,
second external behavior engine, or exploit proof. Generated files remain in
ignored target paths, never hand-edited. The original upstream handler-body
strings are immutable behavioral input data with path/line provenance; all new
observer/control/evidence logic must be Lykn. Preserve each failure and corrected
run separately. Never change Git identity or bypass a gate/permission constraint.
No merge/rebase/cherry-pick/push/publish/release/remote CI or unrelated work.

## Required reading and intake

Before edits, load the complete required scope, recover truncated output and
record exact extents/source state plus a brief source-cited contract readback
in artifacts/reproduction.md. Query coverage is separate from text reading.
A previous context's reading claim alone is not intake. Revalidate only changed
ownership/contracts in a resumed context and reload unreliable required text.

1. Required-full: this prompt, sibling slice-plan.md and ledger.md, actual source
   AGENTS.md, repository skills/lykn/SKILL.md. AGENTS overrides skill defaults for
   contributor Deno/Make and actual source gates.
2. Required-section: arc-plan.md Current execution contract, Full denominator and
   evidence contract, Dependencies and retained boundaries, Closure and blockers.
   Apply installed collaboration-framework3.2.0 Autonomous Mode/intake/prompt and
   work-verification/testing gate rules already active; reload any unreliable
   contract. Source docs/philosophy.md source-only workflow/CLI/generated-output
   principles govern. No fresh full unrelated historical guide corpus required.
3. Required-section in assigned source388: guides/09-anti-patterns.md ID31 and
   ID37–41; guides/04-values-references.md ID01/02/07/08; guides/06-functions-closures.md
   ID06–08 and ID19; guides/00-lykn-surface-forms.md JS Interop/kernel passthrough.
   Read exact sections completely. These cover identity/shallow merge, explicit
   state, live closure, the narrow export escape and external Function binding.
4. Required-section actual source388 runtime.lykn: complete config declaration;
   attr-value-with-policy, is-disabled, process-element/process, deinitialize-node,
   maybe-deinitialize-and-hash, cleanup-element, insert-nodes-before, trigger-event,
   request, parse-swap-spec and swap/initialize bootstrap definitions. Inspect
   all config reads with rg and actual mod/browser entrypoints plus cold-import
   test, README and current package manifests. Do not change intended package
   exports or use a direct consumer path that bypasses generated metadata.
5. Required-section immutable upstream fa978b24 src/htmx.js: config77–289;
   mergeObjects/parseJSON803–821; deInitOnHandlers/deInitNode/cleanUpElement1647–1685;
   shouldProcessHxOn/HX_ON_QUERY/processHXOnRoot/findHxOnWildcardElements2798–2842;
   addHxOnEventHandler/processHxOnWildcard2943–2999; processNode3041–3079;
   maybeEval4019–4029; ready/insertIndicatorStyles/getMetaConfig/mergeMetaConfig/
   bootstrap5125–5212. Inspect complete function boundaries if line ranges differ.
6. Required-full immutable upstream test/attributes/hx-on-wildcard.js all17 bodies.
   Required-section test/core/security.js173–213 four own/ancestor static/dynamic
   cases; internals.js212 getMetaConfig absence body. Required-data Arc01
   case-index.tsv select exactly all hx-on-wildcard rows plus those4 security IDs
   and internals212; inspect all22 returned declaration records, exclusion owners
   below. API catalog Config section68–89 is Required-section. It freezes36 exact
   defaults. Do not call these22 records22 passed tests.
7. Reference-only: S01/S02 reproduction/native/reviewer records for retained proof
   and actual fixture recipes, rather than repeat full histories. Required when
   proposing retention: read the precise evidence and pin relevant unchanged inputs.

## Implementation spine

Binding behavior is the source and slice-plan; private factoring is discretion.
First deliver a running config/meta/style page, then ordinary wildcard groups,
then cleanup/disable/eval and package/regression seal. Send early immutable usable
batches to root; keep independent review overlapping instead of waiting for a
large final browser matrix. Do not leave product behavior in a fixture wrapper.

1. Add every literal default from the36-key source catalog. htmx.config stays a
   plain mutable data property. Replace current captured config reads in actual
   runtime policies with live htmx.config reads; a private active-config getter is
   acceptable, a stale captured old object is not. Preserve existing named config
   export as a live binding through internal metadata replacement; use sanctioned
   kernel:let and kernel:= because ordinary bind is const and cell would expose
   a wrapper. Source runtime functions execute after htmx object exists. No Proxy
   or config accessor, no deep cloning, no stale default alias for request/swap.
2. At startup before styles/process, get first metadata element; parse JSON with
   source catch/log/null. Only truthy parsed value replaces config via exactly a
   shallow Object.assign into a NEW plain object; update named binding and public
   field together there. Falsy/missing/invalid retains old object. Unknown keys and
   shallow nested identity are source semantics. External later replacement of
   htmx.config drives runtime but need not update the Lykn-only named alias; state
   this in README and observe it separately from bootstrap live-export identity.
3. Insert exact indicator CSS with current class names/optional style nonce, iff
   includeIndicatorStyles !== false (not generic truthiness). Respect S01 initial
   DCL and late bootstrap order/idempotence. Request indicator concurrency stays
   S06, responseHandling consumers S07, history boot wiring S08, actual SSE Arc04.
4. Integrate wildcard discovery in process AFTER changed-node discovery/hash and
   BEFORE init callbacks, matching upstream. Avoid top-level XPath/browser API
   construction; lazily own the actual expression or use source-equivalent native
   traversal with demonstrable root/fragment/shadow ordering. Detect only the
   four hx-on/data prefixes. Rebuild wildcard handlers on every process, even when
   hash did not change. Preserve request listener/hash state and wildcard-only
   nodes; current process-element replaces its processed record, so do not silently
   overwrite attached handler ownership. Remove all wildcard listeners in deinit.
5. Normalize suffix exactly, including htmx-, :: and --. Own listener captures
   code and lazily caches native Function('event', code); invoke via .call(element,
   event) or equivalent Reflect.apply. This preserves upstream this/event identity.
   maybeEval checks current allowEval before inner is-disabled; denial emits
   htmx:evalDisallowedError with source error detail and does not execute code.
   Preserve guard ordering; do not fabricate an error for malformed metadata.
   Guide09 ID31 MUST-AVOID application eval conflicts with this explicitly
   authorized upstream dynamic handler contract: the narrow guarded translator
   is the compatibility exception, not authority for authored JS helpers or eval
   elsewhere. Public API/logging/extension completeness stays S09/S06; record
   any remaining shared error-event assertion instead of claiming it complete.

CDC actually checked the export escape at
/private/tmp/lykn-p09-a03-config-bindings.ViVZJLqp: owner kernel:let config,
replacement kernel:=, facade imported/re-exported binding, consumer retained old,
replaced with new object, checked old/new identity and markers. Actual pinned CLI
compiled all3 and Deno printed live-config-re-export:pass exit0. One unused-before
warning retained despite use. This proves syntax/module route only, not metadata
or browser. Inspect generated live export after your actual product edit.

## Discriminating checks

CS01/02: Cold generated-manifest workspace consumer compares all36 exact keys/
values/nested arrays and default sharing, no browser APIs required. Native absent
metadata retains object; truthy object (including unknown benign key) yields new
plain object and old object unchanged, preserving untouched nested identity.
Falsy null/false/0 retains; empty object/array truthy replaces (one representative
truthy non-policy object control suffices if source primitive semantics inspected).
Malformed JSON logs then continues unchanged. Pre-DCL driver retains old config,
post-BODY-load observer captures new and a real click proves metadata-controlled
swap style or inheritance. Separate live external replacement changes a second
real request's behavior; named alias limitation is intentional, not hidden.

Root-only staged ESM must not assign global htmx. On a separate dual-ESM page,
mod.js and browser.js resolve the SAME runtime.js URL, so named/default/browser/
global bootstrap identities can be compared. Genuine IIFE/upstream classic have
separate instances/pages and compare their OWN pre/post public refs; do not mix
bundles then demand shared identity. All captures must actually precede metadata
merge; receipt must include readyState and phase, not presume module scheduling.
A small Lykn passive observer IIFE loaded before product and a post-product driver
capture is viable. Keep fixture assets outside dist and final staged package clean.

CS03: Default styles actual DOM/CSS text; explicit false has no injected indicator
style; non-false control does; custom indicator/request names and harmless nonce
match. Observe metadata merge precedes style insertion and BODY processing/load.
This does not prove runtime indicator class lifetime/counting.

CS04/05: Map17 exact wildcard declarations; load136/revealed143 stay S04 trigger
composition. Use the15 current ordinary bodies and4 security bodies as specs.
Real click-only hx-on must work without request attrs; dash/colon/data/shorthands
mutate actual POST parameters once; cancellation yields0 request/unchanged DOM;
this identity and multi-line object/multiple handlers are scalar projected; stable
reprocess has one handler per event; fresh innerHTML response activates new handlers
and old handlers clean up. Exercise real fragment/open ShadowRoot discovery with
native controls; actual custom DOM dispatch is allowed and disclosed where the
source uses htmx.trigger (exact public method assertion S09). Static own/ancestor
and dynamic success→add disable→second native click must stop author body; retain
intermediate old value/counters. allowEval=false denies body and emits specific
error; no exploit code. Frozen upstream body strings retain source provenance.
No live detail graph JSON.stringify; project scalars/member identity to avoid
circular DOM objects. Complete status only after receipt write succeeds.

CS06: Real CLI build and dist in actual lib/htmx workspace, list intended stage
only, copy true staged package into fresh generated-manifest workspace consumer,
no-import/core graphs/cold import, genuine IIFE actual served200 and hashes.
Pin419ea3e2 CLI /private/tmp/lykn-p09-a03-tools.eZbgXx/lykn; Deno2.9.6
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno SHA b3ac3bd2. Upstream2.0.11 repo
/private/tmp/lykn-htmx-baseline.nAtBUK1S/upstream-core commitfa978b24; min asset
/private/tmp/lykn-htmx-baseline.nAtBUK1S/core-source/dist/htmx.min.js SHAd6fdc75f…
(the same verified file in upstream dist may be used after actual hash check).
Real bundle recipe Deno bundle --no-config --no-remote --platform browser
--format iife to a dedicated ignored fixture output, never dist extras. Preserve
experimental/unused warnings. No manual compiled JS repairs. Root owns final
standalone make test-suite from dist absent +make check in isolated exact checkout;
send SHA promptly, do not duplicate docs or conceal test ordering dependencies.
Reconcile affected S01 startup/late and S02 query/inheritance/native request proof,
plus ordinary zero/default settle lifecycle. Retain unchanged evidence only with
explicit inputs/diff rationale and independent review agreement.

## Return and local commits

Record commands/exits/coverage/failed attempts and source/served hashes in
artifacts/reproduction.md, along with22-record map and future owners. Send root
real loopback URLs, expected Ready/action/Complete sequence, distinct zeroed
counters and actual artifact identities. Root owns CUA; wait explicit release
before modifying served bytes, restarting or teardown. No false receipt from
source presence or HTTP without browser. At five corrective iterations without
convergence, surface the smallest unresolved design/implementation issue; no
silent budget reset.

Commit scoped source with explicit paths and git commit --only using a plain-text
--file message, then inspect actual commit trailers. Both adjacent lines required:
Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>

Prepare closing-report.md per six rows, artifact inventory and bubble-up; retain
full-core gaps and limitations. Independent reviewer reproduces package/new claims
and assesses root primary native/gates; CC cannot independently accept its work.
CDC closes and immediately advances the authorized Arc03 after acceptance.
