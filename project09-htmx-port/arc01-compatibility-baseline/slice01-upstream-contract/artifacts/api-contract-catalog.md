# Core source/API contract catalog

This catalog is a static index of the pinned htmx v2.0.11 source. It supports
review of the complete public boundary and distinguishes declared API from
HTML attributes, HTTP headers, events, internal/source-only names and dynamic
name families. It does not claim runtime conformance or any upstream test
result.

## Source identities and locators

- Core source: commit `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`.
- Implementation: `src/htmx.js`, Git blob
  `f87a39b6bdaa25ecec3a6d3de192d749b6edf0e0` (same Git blob as `dist/htmx.js`).
- Type declarations: `src/htmx.esm.d.ts` and `dist/htmx.esm.d.ts`, Git blob
  `5499bd979ad1aa38534ce7714901cd16ffe60c03`.
- The object is explicitly labelled `// Public API` at `src/htmx.js:4` and
  defined at lines 5–299. The declaration is ESM default export at
  `src/htmx.esm.d.ts:1`; types occupy lines 2–154 and namespace `htmx` lines
  155–219. Package metadata selects ESM main and declaration `types` entry.

## Exported JavaScript API and declarations

The source object and `declare namespace htmx` match for the following members.
Every public object member below has a declaration; the source-only discussion
that follows separates internal/private and dynamically supplied behavior.

| API family | Exact members | Source / declaration locator |
|---|---|---|
| Event/content processing | `onLoad`, `process`, `on`, `off`, `trigger` | Source object `src/htmx.js:7–18`; `.d.ts:156–160` |
| Requests and values | `ajax`, `values` | Source `:18–39`; `.d.ts:161,165` |
| DOM query helpers | `find`, `findAll`, `closest` | Source `:20–26`; `.d.ts:162–164` |
| DOM mutation helpers | `remove`, `addClass`, `removeClass`, `toggleClass`, `takeClass`, `swap` | Source `:40–52`; `.d.ts:166–171` |
| Extensions | `defineExtension`, `removeExtension` | Source `:53–57`; `.d.ts:172–173` |
| Debugging | `logAll`, `logNone`, `logger` | Source `:58–69`; `.d.ts:174–176` |
| Configuration | `config` | Source `:70–289`; `.d.ts:177–214` |
| Utility / identity | `parseInterval`, `location`, `_`, `version` | Source `:290–299`; `.d.ts:215–218` |

`htmx._` is declared but documented in source as the `internalEval` function;
its underscore name is an internal escape hatch, not a stable extension API
promise. `location` is the proxy used for page reload/navigation. `version` is
runtime identity. `logger` is deliberately untyped (`any`). `values` returns an
untyped value object. `HtmxExtension`'s `init` receives `any`; these declarations
are visible limits in static type precision.

### Exported type declarations

`src/htmx.esm.d.ts:2–154` exports these named types:

- Scalar/swap/trigger: `HttpVerb`, `SwapOptions`, `swapCallback`,
  `HtmxSwapStyle`, `HtmxSwapSpecification`, `ConditionalFunction`,
  `HtmxTriggerSpecification`.
- Validation/header/request: `HtmxElementValidationError`,
  `HtmxHeaderSpecification`, `HtmxAjaxHelperContext`, `HtmxRequestConfig`.
- Response/lifecycle: `HtmxResponseInfo`, `HtmxAjaxEtc`,
  `HtmxResponseHandlingConfig`, `HtmxBeforeSwapDetails`, `HtmxAjaxHandler`,
  `HtmxSettleTask`, `HtmxSettleInfo`.
- Extension: `HtmxExtension`.

No public named type is declared for built-in HTML attributes, string event
names, header-response control fields beyond the generic header record, or SSE
extension events. `HtmxTriggerSpecification` is a parsed shape, not a closed
union over event/modifier strings. `HtmxExtension` declares `init`, `onEvent`,
`transformResponse`, `isInlineSwap`, `handleSwap`, `encodeParameters`, and
`getSelectors`; `defineExtension` accepts `Partial<HtmxExtension>`.

## Configuration keys

`src/htmx.js:77–289` initializes these 36 mutable configuration keys;
`src/htmx.esm.d.ts:178–213` declares all 36. Defaults below are literal source
defaults. The type namespace is `htmx.config`.

| Keys and defaults | Source / declaration |
|---|---|
| `historyEnabled=true`, `historyCacheSize=10`, `refreshOnHistoryMiss=false` | Source `:83–94`; `.d.ts:178–180` |
| `defaultSwapStyle="innerHTML"`, `defaultSwapDelay=0`, `defaultSettleDelay=20` | Source `:100–112`; `.d.ts:181–183` |
| `includeIndicatorStyles=true`, `indicatorClass="htmx-indicator"`, `requestClass="htmx-request"`, `addedClass="htmx-added"`, `settlingClass="htmx-settling"`, `swappingClass="htmx-swapping"` | Source `:118–148`; `.d.ts:184–189` |
| `allowEval=true`, `allowScriptTags=true`, `inlineScriptNonce=""`, `inlineStyleNonce=""` | Source `:154–172`; `.d.ts:190–193` |
| `attributesToSettle=["class","style","width","height"]`, `withCredentials=false`, `timeout=0` | Source `:178–189`; `.d.ts:194–196` |
| `wsReconnectDelay="full-jitter"`, `wsBinaryType="blob"` | Source `:195–201`; `.d.ts:197–198` |
| `disableSelector="[hx-disable], [data-hx-disable]"`, `scrollBehavior="instant"`, `defaultFocusScroll=false` | Source `:206–217`; `.d.ts:199–201` |
| `getCacheBusterParam=false`, `globalViewTransitions=false`, `methodsThatUseUrlParams=["get","delete"]` | Source `:223–235`; `.d.ts:202–204` |
| `selfRequestsOnly=true`, `ignoreTitle=false`, `scrollIntoViewOnBoost=true` | Source `:241–253`; `.d.ts:205–207` |
| `triggerSpecsCache=null`, `disableInheritance=false` | Source `:260–262`; `.d.ts:208–209` |
| `responseHandling=[{code:"204",swap:false},{code:"[23]..",swap:true},{code:"[45]..",swap:false,error:true}]` | Source `:264–268`; `.d.ts:210` |
| `allowNestedOobSwaps=true`, `historyRestoreAsHxRequest=true`, `reportValidityOfForms=false` | Source `:274–288`; `.d.ts:211–213` |

Meta configuration is the source-preferred page setting mechanism (source
comments at `:71–75`); runtime overrides and DOM meta behavior are distinct
inputs. The downstream application's `allowEval:false`, `allowScriptTags:false` and
`selfRequestsOnly:true` override three defaults, while private `hx-history` and
custom `responseHandling` are DOM/page-level consumer constraints.

## Recognized attributes and response elements

`src/htmx.js` builds verb selectors at `:354–357`, resolves `hx-` and
`data-hx-` via `hasAttribute`/`getAttributeValue` at `:405–419`, and scans
special on-handlers at `:2806–2821` and `:2970–2993`. Thus the values are
strings on DOM nodes, not exported TypeScript declarations. Attribute test
files in the 2.0.11 runner supply the direct source oracle where named.

| Name/family | Disposition / oracle |
|---|---|
| `hx-get`, `hx-post`, `hx-put`, `hx-delete`, `hx-patch` | Request-verb attributes; `data-hx-` aliases recognized by verb selector; tests `test/attributes/hx-{get,post,put,delete,patch}.js`; verb configuration also has `test/core/verbs.js`. |
| `hx-boost`, `hx-confirm`, `hx-disabled-elt`, `hx-disinherit`, `hx-ext`, `hx-headers`, `hx-history`, `hx-history-elt`, `hx-include`, `hx-indicator`, `hx-inherit`, `hx-params`, `hx-preserve`, `hx-prompt`, `hx-push-url`, `hx-replace-url`, `hx-request`, `hx-select`, `hx-select-oob`, `hx-swap`, `hx-swap-oob`, `hx-sync`, `hx-target`, `hx-trigger`, `hx-vals`, `hx-vars` | Source-readable attributes; each has matching `test/attributes/hx-<name>.js`. `hasAttribute`/`getAttributeValue` resolves `data-hx-<name>` aliases; selectors with explicit forms are also visible at `src/htmx.js:1529,1901,1965,2670,2850,2864,3203,3317`. |
| `hx-encoding` | Form encoding attribute read in body encoding path; no same-name file in configured attribute test population; include in URL/form encoding contract mapping. |
| `hx-disable` | Disable-selector marker, default selector also includes `data-hx-disable`; security/disabled behavior tested in `test/core/security.js`. |
| `hx-validate` | Per-element validation attribute; `test/core/validation.js`, including case-specific validation behavior. |
| `hx-partial` | Special response element (`<hx-partial ...>`), not an ordinary request attribute; processed in `src/htmx.js:1857–1888` and response parsing near `:2004`; 2.0.11 release note and `test/attributes/hx-partial.js`. |
| `hx-on:<event>` / `hx-on-<event>` | Dynamic event-handler attribute family; also accepts `data-hx-on:*` and `data-hx-on-*`. The event suffix is open-ended; exact normalization at `src/htmx.js:2970–2993`; test `hx-on-wildcard.js`. |
| `data-hx-revealed` | Internal marker set after a `revealed` trigger; not an author-facing `hx-revealed` input attribute. Source `:2670–2689`. |

`data-hx-*` is a general prefix fallback for ordinary attribute lookup, but
special raw selectors and response parsing require their own explicit alias
paths. Do not infer that arbitrary internal/user attributes have every
case-insensitive, selector or response alias merely from the general getter.

## HTTP headers

The request header type is in `src/htmx.js:5273–5284`, built at `:3750–3766`
and for history at `:3363–3372`. Response behavior is read around
`:4718–4725`, `:4863–4920`, `:4987–5001`. Header comparison is case-insensitive
and the exact names below are protocol names.

| Direction | Header names and meaning | Source / test oracle |
|---|---|---|
| Request, standard | `HX-Request`, `HX-Trigger`, `HX-Trigger-Name`, `HX-Target`, `HX-Current-URL` | `getHeaders` `:3750–3758`; `.d.ts` JSDoc `:5273–5284`; `test/core/headers.js` |
| Request, conditional | `HX-Prompt` when a prompt response exists; `HX-Boosted` for boosted request; `Content-Type` for encoded body; `HX-History-Restore-Request` for history cache miss; `HX-Request` conditionally on history restore | `:3367–3372`, `:3760–3765`, JSDoc `:5280–5284`; request config/verbs tests |
| Response control | `HX-Push`, `HX-Push-Url`, `HX-Replace-Url`, `HX-Trigger`, `HX-Location`, `HX-Refresh`, `HX-Redirect`, `HX-Retarget`, `HX-Reswap`, `HX-Reselect`, `HX-Trigger-After-Swap`, `HX-Trigger-After-Settle` | `:4718–4725`, `:4863–4920`, `:4987–5001`; `test/core/headers.js`, push/replace URL attribute tests |
| User extension | Any user-specified entries through `hx-headers`, `htmx.ajax(...,{headers})` or extension hooks | `hx-headers.js`, `api.js`, `extensions.js`; open string map, not an enumerated protocol set |

Response `HX-Trigger*` values carry dynamic event names; they are not a closed
set of events. Exact server strings are user/application data.

## Core event catalog

Static event literals in `src/htmx.js` resolve to the events below. Most events
use `triggerEvent`/`triggerErrorEvent`; lifecycle and payload contract oracles
are in `test/core/events.js`, request/config cases in `ajax.js`, `headers.js`,
`config.js`, `validation.js`, and specific attribute files. Event names are
strings, not exported named TypeScript types. Extensions can register handlers
for custom names and response trigger headers can create arbitrary names.

| Event family | Exact static event names / locators |
|---|---|
| Process/load | `htmx:beforeProcessNode`, `htmx:afterProcessNode` (`:3001–3026`); `htmx:load` (`:1580`); `htmx:restored` (history/event integration) |
| Request setup and transport | `htmx:configRequest` (`:4541`), `htmx:beforeRequest` (`:4674`), `htmx:beforeSend` (`:4693`), `htmx:afterRequest` (`:4628,4655,4662,4669`), `htmx:afterOnLoad` (`:4629`), `htmx:xhr:<name>` dynamic with names `loadstart`, `loadend`, `progress`, `abort` (`:4682–4690`), `htmx:abort` (`:4406,4415`) |
| Response/swap | `htmx:beforeOnLoad` (`:4861`), `htmx:beforeSwap` (response path), `htmx:beforeTransition` (`:2085`), `htmx:afterSwap` (`:2038`), `htmx:afterSettle` (`:2056`), `htmx:swapError` (`:2111`), `htmx:targetError` (`:4342,4845`), `htmx:badResponseUrl` (`:4087`), `htmx:responseError` (HTTP response error path) |
| History | `htmx:beforeHistorySave` (`:3319`), `htmx:historyItemCreated` (`:3240`), `htmx:historyCacheError` (`:3253`), `htmx:historyCacheMissLoad` / `...LoadError` (`:3376,3384`), `htmx:historyCacheMiss` / `...Hit` / `htmx:historyRestore` (`:3387,3402,3408`), `htmx:beforeHistoryUpdate`, `htmx:pushedIntoHistory`, `htmx:replacedInHistory` |
| Trigger/parser errors | `htmx:trigger` (`:2629–2706`), `htmx:syntax:error` (`:2234,2359,2367`), `htmx:eventFilter:error` (`:2536`), `htmx:validateUrl` (`:4176`), `htmx:invalidPath` (`:4584`) |
| Confirmation/prompt/validation | `htmx:confirm` (`:4374`), `htmx:prompt` (`:4467`), `htmx:validation:validate`, `htmx:validation:failed`, `htmx:validation:halted` (`:3618–3621,4556`) |
| OOB/partial processing | `htmx:oobBeforeSwap`, `htmx:oobAfterSwap`, `htmx:oobErrorNoTarget` (`:1491–1507`); `htmx:partialBeforeSwap`, `htmx:partialAfterSwap`, `htmx:partialErrorNoTarget`, `htmx:processTemplate` (`:1864–1888`) |
| Cleanup/generic errors | `htmx:beforeCleanupElement` (`:1681`), `htmx:error` (`:3168`), `htmx:evalDisallowedError` (`:4026`), `htmx:sendError`, `htmx:sendAbort`, `htmx:timeout`, `htmx:onLoadError` (`:4647–4670`), `htmx:sessionStorageTest` (`:827`) |

Dynamic external event names are outside this static literal catalog: XHR
transfer suffix, any event in `hx-on`, arbitrary `HX-Trigger*` response header
values, and extension-defined events. Extension SSE contributes `htmx:sseOpen`,
`htmx:sseError`, `htmx:sseClose`, `htmx:sseBeforeMessage`, and
`htmx:sseMessage`; these are not core events and belong to the byte-matching
SSE source/test inventory.

## Source-visible declaration boundary and remaining work

- The JS public object has the same API member list as `.d.ts`; configuration
  names also match exactly. The `.d.ts` does not enumerate HTML attributes,
  HTTP response headers, lifecycle event strings or extension-provided events.
- The source object exposes internal helper methods through `htmx._`; the type
  declares `_` but marks it internal in implementation JSDoc. Core internal
  helper object `api` is passed into extension `init`; see `src/htmx.js:317–352`
  and `.d.ts` `HtmxExtension.init(api:any)` at `:146–154`. This internal helper
  dictionary is distinct from the supported object API.
- String-valued unions remain open (`string` in swap styles/response handling,
  `string` event names, arbitrary headers and trigger strings); this catalog
  cannot make them closed.
- The file-to-test-family map and complete case declaration index are separate
  companions. They establish source populations and navigable case titles, not
  assertion execution, exhaustive event-payload semantics, browser support or
  downstream application compatibility.
