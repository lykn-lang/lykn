# S03 configuration and startup intake

## Entry, authority and exact source state

- Source home: `/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc03-core`, branch `codex/project09-arc03-core-parity-verified`, exact clean entry `388ce36794c6cf5127f8db61d6faa3ad1a717d96`. S02 was independently accepted at ad052137; CDC dispatched this slice from planning opening `0cc2b55a`.
- Role boundary: CC owns only S03 prompt paths and this slice's reproduction/closing artifacts. Root owns native CUA and exact Make gates. `/root/slice01_cdc/arc03_review` is independent reviewer. CDC owns plan/ledger/close. Whole-Arc03 Autonomous authority continues; no separate Operator pause.
- Tool/source pins: Lykn `/private/tmp/lykn-p09-a03-tools.eZbgXx/lykn`, SHA `419ea3e2801ba68da853f63bc0b4b2095250d4a44be999afa6e6c30b4d656034`; Deno 2.9.6 `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, SHA `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`; immutable upstream htmx commit `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`.
- S02 final accepted native/browser/package/gate history is retained in `../slice02-dom-queries-and-inheritance/artifacts/reproduction.md`, `artifacts/reviewer-report.md`, and `artifacts/root-ui-receipts.md`; the canonical accepted S02 close is `../slice02-dom-queries-and-inheritance/closing-report.md`. Only unchanged input/behavior may be retained and only with reviewer applicability.
- No S03 product source edit was made during this intake. All new authored observer/control/receipt logic remains Lykn. No Python execution is permitted; no temporary parity exception exists. No mocks/fake substrate, handwritten JavaScript/Node, generated edits, identity changes, or out-of-scope source work.

## Required reading completed

Read the complete S03 `cc-prompt.md`, `slice-plan.md`, and `ledger.md`; actual source `AGENTS.md`; the complete source `skills/lykn/SKILL.md`; Arc03 current execution/denominator/dependencies/closure sections; and source `docs/philosophy.md` principles 1–3 plus contributor implications. CDC clarified that prompt shorthand `guides/...` resolves to actual source `docs/guides/...`; this exact path was used.

Read guide sections: `docs/guides/09-anti-patterns.md` ID-31 and IDs-37–41; `docs/guides/04-values-references.md` IDs-01/02/07/08; `docs/guides/06-functions-closures.md` IDs-06/07/08/19; and `docs/guides/00-lykn-surface-forms.md` JS Interop and Kernel form passthrough. The upstream wildcard handler body contract explicitly requires narrowly guarded native `Function` construction; this authorized compatibility behavior is not permission for general authored JS helpers or evaluation elsewhere. Plain mutable object identity, exact shallow merge, cell/live-reference distinction, `bind`/`kernel:let` boundaries, and the explicit source-only/generated-output workflow govern the design.

At source388, read the complete 36-key config declaration; runtime `attr-value-with-policy`, `is-disabled`, `process-element`, `process`, `deinitialize-node`, `maybe-deinitialize-and-hash`, `cleanup-element`, `insert-nodes-before`, `trigger-event`, `request`, `get-swap-specification`, swap functions and initialization/bootstrap definitions; every `config` read in runtime; actual `mod.lykn`, `browser.lykn`, `cold-import_test.lykn`, package README and `lib/htmx/deno.json` plus workspace import manifest. The initial module uses ESM-only re-exports, cold import calls `process null`, and ordinary runtime sites currently close over a top-level `config` object.

At upstream `fa978b24`, read config defaults lines77–289, `mergeObjects`/`parseJSON` 803–821, deinitialization/cleanup 1647–1685, wildcard discovery 2798–2842, handler setup/normalization 2943–2999, process ordering 3041–3079, `maybeEval` 4019–4029, and ready/style/meta/bootstrap 5125–5212, including complete function boundaries. Read the full17 `test/attributes/hx-on-wildcard.js` declarations and the four `test/core/security.js` cases at173–213 plus `test/core/internals.js` metadata-absence case at212.

From Arc01 `case-index.tsv`, inspected exactly the22 relevant records: all17 wildcard rows at11,18,25,36,47,58,69,79,90,102,116,136,143,150,176,194,222; security rows173,180,188,201; internals row212. Read API contract catalog Config section lines68–89, which lists exact36 defaults. This is a frozen behavioral population, not22 successes.

## Source-grounded contract readback

The36 defaults are a plain mutable `htmx.config`; current upstream meta handling queries the first `meta[name=htmx-config]`, parses JSON with logging/null on malformed input, and truthy parsed values produce `Object.assign({}, old, parsed)` into a new shallow object. Missing/falsy/invalid values retain identity; untouched nested references are shared; unknown keys survive. Runtime policy reads the canonical current `htmx.config` so external whole-object replacement changes policy. Internal meta replacement must update the public field and the named Lykn export together; a later external replacement need not synchronize the named alias. No Proxy/accessor or deep copy is introduced.

Startup order is ready → metadata merge → indicator stylesheet policy/CSS with current classes and optional nonce → initial BODY process → BODY `htmx:load` on timer. ESM can begin at `interactive` before DCL, so the normal initial import still waits for DCL unless complete/DCL-started source evidence says initialization is late. A true late import at complete processes immediately. Initialization is idempotent. The current Lykn cold import cannot construct browser objects at module top level.

Wildcard work belongs in the actual process pipeline: hash/deinitialize discovery first, find/rebuild wildcard handlers on every process next, changed node initialization after. Upstream discovery tests only the four `hx-on:`/`data-hx-on:`/`hx-on-`/`data-hx-on-` prefixes, supports root itself plus descendants and DocumentFragment child roots, and does not count bare `hx-once` as an event-handler prefix. A discovered node is reset/rebuilt even when its init hash did not change. Request listener/hash ownership must remain distinct from wildcard listener ownership because current `process-element` replaces the processed record. Handler suffix normalization includes colon, dash, `htmx-`, `::`, and `--` forms. Each actual event listener lazily constructs/caches `Function('event', code)`, invokes it with `this` equal to its element and actual event, checks live `allowEval` before the inner disabled guard, and emits `htmx:evalDisallowedError` on denial. Deinit/cleanup removes owned wildcard listeners.

No S03 acceptance is inferred from config field presence or handler registration source alone. Real metadata/style/request policies, same-runtime exports, dynamic replacement, actual native/body behavior, and generated package consumers require their own witnesses. Full load/revealed trigger integration stays S04; public dispatch methods stay S09; responseHandling consumers S07; request indicator concurrency S06; history startup S08; actual SSE remains Arc04.

## Frozen config catalog and 22 assigned source records

The source catalog freezes36 values: history keys (3); swap defaults (3); indicator/request/added/settling/swapping classes and inclusion switch (6); eval/script/nonce controls (4); attributesToSettle/credentials/timeout (3); WebSocket defaults (2); disabled selector/scroll/focus (3); cache-buster/transitions/methods (3); self-request/title/boost-scroll (3); trigger cache and disableInheritance (2); responseHandling (1 array); OOB/history-restore/validation (3). Total36. Only fields whose consumers S03 actually implements are claimed as effective; other consumer policies remain named owners.

| Source record | S03 disposition/owner |
| --- | --- |
| hx-on-wildcard.js:11 basic click-only | Current S03 ordinary handler route. |
| :18 dashed name | Current shorthand normalization. |
| :25 configRequest parameter change | Current request integration; real POST body/response. |
| :36 dashed configRequest | Current shorthand route. |
| :47 `::` shorthand | Current shorthand route. |
| :58 `--` shorthand | Current shorthand route. |
| :69 event cancellation | Current handler / actual configRequest cancellation. |
| :79 data prefix | Current event discovery case. |
| :90 `this` element | Current function-call binding case. |
| :102 multiline object | Current event body data case; scalar receipt. |
| :116 multiple handlers + multiline | Current handler multiplicity case. |
| :136 `load` trigger | Registration source is current; trigger delivery is S04. |
| :143 `revealed` trigger | Registration source is current; trigger delivery is S04. |
| :150 deinitialize/replaced content | Current cleanup/rebuild path. |
| :176 allowEval false | Current denial/error/no-body case. |
| :194 innerHTML swapped handler | Current inserted content activation case. |
| :222 event-handler cleanup | Current explicit cleanup/reprocess case, without claiming public `htmx.trigger` API. |
| security.js:173 own static disable | Current own static guard. |
| security.js:180 ancestor static disable | Current ancestor guard. |
| security.js:188 own dynamic disable | Current native second-click guard after success. |
| security.js:201 ancestor dynamic disable | Current ancestor second-click guard after success. |
| internals.js:212 absent getMetaConfig result | Underlying absent-meta behavior is observed here; private method assertion remains S09. |

All22 records were inspected; this table allocates claims and owners, not results. The11 `config.js` responseHandling assertions remain S07. Full Arc03 denominator remains862 ordinary declarations plus one upstream skip across50 files; SSE28 stays separate.

## CDC-proven live-binding escape and starting point

CDC independently compiled/executed a bounded live-config-export scratch under `/private/tmp/lykn-p09-a03-config-bindings.ViVZJLqp`: `kernel:let` owner binding, `kernel:=` replacement, facade re-export and consumer old/new identity markers all passed with the pinned compiler/Deno. It emitted one retained unused-before warning. This proves only the narrow binding syntax/module route, not S03 metadata behavior or browser identity. Product must still inspect generated export and prove actual package/runtime use.

The exact388 source status was clean immediately before this intake and remains unmodified. The initial focused source reads show current runtime captures `config` at module initialization, meta merge/bootstrap and indicator stylesheet are absent, and wildcard handler discovery/body execution/ownership is absent. `mod.lykn` exports current runtime bindings; `browser.lykn` assigns `globalThis.htmx` only through its browser entry; no root ESM auto-global is intended. This is the implementation baseline, not a claim of successful S03 behavior.
