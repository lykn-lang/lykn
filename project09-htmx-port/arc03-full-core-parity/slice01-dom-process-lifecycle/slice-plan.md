---
status: complete
version: "1.3"
---

# DOM process lifecycle

Make a normally loaded core package emit initial BODY `htmx:load`, and let an
application safely process new/changed content, mutate attributes during process
callbacks, disable/re-enable controls and select an ordinary target. Deliver a
reviewable local candidate on active `codex/project09-arc03-core-parity-verified`; integration is
root/Operator-owned and is not promised by this slice.

Baseline and roles are the [arc contract](../arc-plan.md#current-execution-contract).
Source opening is exact fede5999. CC owns only `lib/htmx/runtime.lykn`,
`lib/htmx/README.md`, scoped `test/htmx/*` source tests if useful, and new
`examples/htmx/arc03-dom/` Lykn HTTP/observer fixture files. Existing package/module
exports are preserved; a necessary export/config change must be explained before
changing its allowlist. CC artifact home is this slice's `artifacts/` and
`closing-report.md`. CDC owns plans/ledgers/prompts; reviewer owns
`artifacts/reviewer-report.md`. Generated output stays under ignored target.

## Binding behavior and implementation spine

1. Preserve cold Deno import and ESM-vs-classic global boundary. Extend initialize
   so its real ready callback processes BODY then schedules one zero-timeout
   `htmx:load` on that BODY. Exercise normal loading and late complete import;
   do not use explicit fixture process as proof of automatic startup.
2. Replace action-signature-only process state with upstream-compatible attribute
   hashing/re-init state and separate listener cleanup. Match upstream attribute
   hash order/nonempty values; determine changed nodes before init. Public process
   resolves valid selector strings, ignores harmless Text/non-Element roots, and
   traverses queryable roots without calling Element methods on them. Descendant
   selection mirrors current relevant upstream process selectors, with extension,
   boost and wildcard ownership retained to later slices.
3. Emit before/afterProcessNode only on nodes being initialized, and read action
   attributes after beforeProcessNode. A callback changing `/fail` to `/success`
   must result in one real success request and zero fail requests. Repeat unchanged
   process must not duplicate handlers/events; changing verb/path must replace the
   old handler. Preserve source cleanup event ordering and clear process state.
4. Add upstream default disableSelector `[hx-disable], [data-hx-disable]` and
   evaluate closest ancestry both during processing and at activation, before
   request/native cancellation work where upstream orders it. Disabled processing
   cleans root/descendants; removing disable alone does not resurrect a cleaned
   handler, while explicit process restores exactly once. Custom selector runtime
   config participates in the same real predicate. Full meta config is current Slice03.
5. Keep attribute presence separate from truthy hx/data value precedence. Plain
   target selectors and `this` must mirror actual target owner semantics; target
   no-match emits ordinary targetError without a request. Extended selector grammar,
   wildcard/shadow breadth, complete config/meta/styles and abort/popstate startup
   wiring remain explicitly owned later in this arc, not claimed by this slice.

## Observable acceptance

Use immutable upstream2.0.11 as reference and actual staged product as candidate.
Real fresh pages expose primitive receipts/events/request records; use genuine
native actions, no synthetic pretend XHR/DOM. Cover startup BODY load ordering,
unchanged duplicate process, changed verb, beforeProcessNode mutation, own/ancestor
and dynamic disable (without process), cleanup/re-enable, custom selector,
selector-string/Text process, ordinary `this` owner and missing target. Root owns
in-app actions. A tiny fixture receipt receiver may preserve scalar observations;
it is excluded from business counters and cannot implement product behavior.

Map actual matching case declarations in core/api, events, security and hx-target
by pinned path/line to checked assertions and retained obligations. No claim that
this small set executes all 862. Actual build/dist, fresh generated-manifest
package consumer, graph/cold import and genuine classic IIFE are required.
Root supplies clean exact no-dist test-suite + make check. Independent reviewer
reproduces source/package checks and evaluates attributed root native evidence.

## Author readiness

CDC inspected fede5999 process-element/process/cleanup-element/initialize and
upstream resolveTarget/attributeHash/cleanUpElement/eltIsDisabled/processNode/ready
at fa978b24. Recipe resolves state ordering, live callback mutation and listener
ownership; local helper names are discretion. Guide applications: source
09-anti-patterns ID37–41 (surface/typed boundaries and real cell state), 01-core
ID01–03 (explicit mutation; preserve intentional upstream truthiness rather than
blind nullish substitution), 04-values ID02 (shared live public objects),
06-functions ID06–08 (no stale action capture before callback). These selected
sections are sufficient for the affected existing-module changes. Native browser,
package gates and case mapping supply the remaining dynamic proof; no new
architecture decision is delegated to CC. Five correction iterations maximum.

## Version history

- v1.3, 2026-12-14: All six bounded criteria independently accepted at1539449b;
  root final gates/native receipts and reviewer package/source proof reconciled.
  Exact upstream assertion partials retain owners in CDC verification/FC-01.
  S02 continues autonomously on the same verified lease; no integration implied.
- v1.2, 2026-12-14: Root-directed new successor from openingfede preserves
  reviewed tree4cf0e98a without rebasing or replacing old proposals. Active
  branch is the verified successor; issued prompts and old source receipts keep
  their original branch/commit identities. See iterations04–05 and arc v1.2.
- v1.1, 2026-12-14: Follow arc v1.1 split of unissued successor work; meta config
  now belongs to Slice03 and historical trigger Slice03 references resolve to
  current Slice04. No Slice01 source or acceptance change.
- v1.0, 2026-12-14: Opened first useful dynamic-DOM capability; complete bootstrap
  and full-core completion remain explicit later obligations.

## Later trigger-owner resolution

Arc-plan1.5 split the unissued broad trigger slice after this close. Historical
api.js423 load-trigger re-init references to current04 (or pre-first-split03)
now resolve to Slice11 timed/viewport delivery, executed immediately after
ordinary04 and before05. Other method/security/response owners stay unchanged.
Issued prompts and the accepted source/native history are preserved.
