---
project: project09-htmx-port
arc: arc08-consl
slice: slice02-live-host-members
status: closed
version: "1.1"
planned-release: null
---

# Live native console members

Extend accepted `@lykn/consl` so the same opt-in default namespace exposes the
current host's actual extra functions, data and accessors, string and symbol
keys, ordinary membership and absence. Preserve the 19 standard methods and
native state ownership. Delivery is a locally committed, independently reviewed
candidate plus real staged Deno and in-app browser proof, not release integration.

## Authority, source and ownership

Duncan explicitly approved **Slice02 only** on 2026-12-14 in the same Autonomous
Mode: Sol 6.1/high CDC and Luna 6/high CC plus a distinct Luna 6/high reviewer.
Reuse the approved contexts `/root/consl_cdc`, `/root/consl_cdc/consl_cc` and
`/root/consl_cdc/consl_reviewer`; explicit launch settings remain unchanged.
No new model/provider substitution is inferred. This authorization ends at
Slice02 close; Slices03–05 remain pending.

Planning is `.worktrees/planning` / `planning`, inspected clean at `fda153c7`.
Source is `.worktrees/project09-arc08-slice02`, dedicated branch
`codex/project09-arc08-slice02-consl`, created clean directly from accepted
Slice01 `fa6441ea9fb2ed74549586e1f4fd9b0825837b33`. The newer release tip
`7c61da5c` is separate. Do not rebase, merge, push, publish or release.

CC owns only source/index/build output and this slice's `artifacts/reproduction.md`
plus necessary actual fixture/log evidence. Allowed tracked source edits are
`lib/consl/mod.lykn`, `test/lib/consl_test.lykn` and a focused new
`test/lib/consl-host_test.lykn` if needed. Retain package manifest and root
workspace/import wiring unchanged unless an actual delivery defect is escalated.
CDC owns all planning/closure mutations and records the actual reviewer's verdict
in `cdc-verification.md`. Root owns the actual in-app observation AND its external
browser transport; CC must not duplicate that transport. Reviewer uses only an
owned temporary clone/consumer/logs after stable source SHA arrives.

Build the real assigned-source `bin/lykn`; use actual Deno 2.9.6 from
`/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime`. Keep the empty legacy
cwd until all tools/cleanup finish. Real validation only: no mocks, fake CLIs,
consoles/services, replacement native methods/accessors or invented host members.
Only the explicitly authorized existing writable-data witness below may change
real console data temporarily; production code must never write host properties.
No Python execution, handwritten JS helper logic, Git identity changes, compiler/
Rust changes, helpers, htmx, docs/book/README/example rollout or remote action.

## Binding API and reflection contract

Use a separate Proxy target containing the accepted 19 own enumerable getter
properties. Keep those getters/non-configurable descriptors and standard lisp-case
colon call behavior. Callable results bind the current host; no native methods
are cached at import and no authored invocation wrapper is added.

The resolved recommended design is a Proxy over that target:

| Operation | Binding behavior |
| --- | --- |
| Standard own property read | Return its existing target getter result; it resolves the current global console and current native member at access |
| Other property read | Read `Reflect.get(host, key, host)` using one current `globalThis.console` binding per lookup; bind callable values to that host, return non-callable values unchanged |
| `has` / `in` | True for target own standard keys; otherwise exactly `Reflect.has(currentHost, key)`, including inherited native members |
| `ownKeys` | Current native own string/symbol keys in native order, followed by mandatory target own keys missing from that list; remove duplicates by key identity with Set |
| Standard own descriptor | Return the actual unchanged target descriptor |
| Extra own descriptor | If native own descriptor exists, return a configurable read-only accessor projection with native enumerability and a zero-arg getter that performs the live native read/binding above |
| Missing/inherited own descriptor | Undefined; inherited native names remain available by get/has but are not invented as own keys/descriptors |
| `getPrototypeOf` | Current native console prototype; safe because the separate target remains extensible |
| `isExtensible` | Actual target result via default trap; true, not a lie about native console extensibility |
| set / defineProperty / deleteProperty / preventExtensions / setPrototypeOf | Reject with trap result false, with no target or host change; Reflect variants return false and throwing Object/strict variants throw TypeError normally |

Virtual extra descriptors deliberately project a read-only live view; they do
not clone native data/accessor descriptor kind, writable or configurable flags.
Descriptor lookup must not invoke a native accessor. Its projected getter reads
the current host/member each time, including when retained across group-state
changes. An actual native accessor runs with the native receiver, and any native
getter effects/errors propagate without added handling. Passive means the façade
adds no logging/host writes; it does not suppress native accessor semantics.
Native call results/errors/arguments remain untransformed. Missing extras read
undefined and remain absent from `has`, own keys and own descriptors.

Own target keys have priority, which also leaves a future place for the two
owned helpers without implementing them here. Do not reserve/invent missing
helper properties in this slice. Property keys are native strings or symbols;
never stringify symbols or normalize runtime key strings.

## Invariants and implementation spine

The target is private and extensible. Existing non-configurable standard keys
must always appear in ownKeys, has and exact own descriptors. Extra projected
descriptors are configurable because they are virtual, and may track a changing
native own-key population. Denying all mutation/extensibility/prototype traps
prevents consumers from freezing/sealing/defining a target property and invalidating
that projection. Do not freeze/preventExtensions on the target or proxy. Do not
Proxy the native console directly: its property attributes could conflict with
bound-function results and it would make the native object the mutation target.

Recommended module recipe: retain the 19-string list and private target getter
construction; define a private `read-native-member(key)` with `:any` key and no
return validation/normalization; it captures current host, Reflect.get with host
receiver, then returns js:bind only for typeof function. Define trap callbacks
with typed surface params and straightforward early returns/ternaries. For own
keys use a local Set over native Reflect.ownKeys and add missing target keys,
then Array.from. For getOwnPropertyDescriptor first return target own descriptor,
then inspect native own descriptor without invoking it, then construct its live
getter projection. Add the five denying mutation traps, native getPrototypeOf
and export the Proxy as default. Handler-only helpers/callback names are local
discretion; behavior/reflection policy is binding.

Adjust the former exact-19 Object.keys test to assert the standard callable
subset, since extras now legitimately appear. Keep the real 19 colon calls,
returns, extracted log, shared native counts/timers/defaults as positive regression.
Add focused reflection/live/mutation tests and an actual fresh standalone consumer.
No compiler work is authorized if surface compilation exposes a blocker.

## Source grounding and guidelines applied

CDC inspected accepted `lib/consl/mod.lykn`, its correct JS-root runtime manifest,
root project wiring, existing source tests, Slice01 reproduction/retrospective
and the relevant source guidance at fa6441ea. The framework v3.2.0, planning,
prompt-authoring, testing, verification and JS/Deno guidance from Slice01 remain
applicable; AGENTS was re-read and framework/mode guidance refreshed.

- Source guide00 Colon/keyword normalization and JS Interop: keep native camelCase
  strings and use explicit js:bind; source06 ID-19 permits native receiver binding.
- Source02 ID-09: import constructs only a private façade/handler, not native effects.
- Source04 ID-16/17 and prototype lookup section: freezing is deliberately unsuitable
  for this live virtual view; mutation is rejected without making target non-extensible.
- Source01 ID-41: bind intermediate Reflect/get results before method sugar;
  Set/Array.from preserve symbol identity and avoid duplicate reflection keys.
- ECMAScript Proxy internal-method invariants were checked in primary
  [sections 10.5.3–10.5.11](https://tc39.es/ecma262/multipage/ordinary-and-exotic-objects-behaviours.html#sec-proxy-object-internal-methods-and-internal-slots).
  Separate target, exact standard descriptors, configurable extras and rejection
  of preventExtensions are the concrete invariant-preserving choices.

## Checks, oracles and evidence

[Ledger](ledger.md) is the six-row contract. Record actual native descriptor/key
inventories and runtime version before testing, including symbols and extra
availability; never treat the earlier 24-method observation as current truth.

Fresh Deno consumer must import the copied actual staged package by name through
its generated root export. Reuse Slice01's accepted runtime manifest, setup and
consumer shapes. Run actual `lykn build` / `lykn dist`, verify both generated
root targets exist, inspect emitted JS/declaration limits, and capture no-import/
consl-only graphs and source/compiler/staged/copied hashes. Do not bypass a broken
manifest with a handpicked import path. Send root source/CLI/staged-root paths and
SHA as soon as staging is usable; root builds the browser transport separately.

Root's actual native-only Deno2.9.6 probe found public indentLevel reads
`[0,0,0]` across group/groupEnd, so do not assert group changes this public data.
Capture ordinary/projected reads across balanced native/façade groups and require
equality with each actual native read; preserve the observed unchanged sequence.

For the decisive live-value check, root explicitly authorized an isolated fresh
Deno-process witness on the EXISTING writable numeric indentLevel data property:
save its exact own descriptor and complete native key/descriptor/prototype
snapshot, capture the façade's projected getter, Reflect.set only this property
to a different numeric value, assert native read/ordinary façade read/retained
getter all equal that actual value, then restore the exact descriptor in finally
and verify complete pre/post equality. No console replacement, function/accessor
replacement, invented property or persistent host change is allowed. Check the
actual descriptor prerequisites before this witness; missing support is a real
reported host limit, not permission to synthesize a substitute. This narrowly
authorized verification setup does not weaken production façade no-host-write
or mutation-rejection rules. Native createTask→task.run→42 was also actually
observed by root and is the concrete Deno callable-result witness. Root owns the
already authored real `live-deno.lykn` fixture in
`/private/tmp/lykn-consl-a08-s02-root.UxjndOgW/target/consumer/`; reuse it rather
than authoring a second mutation harness. CDC inspected it: it also exercises
the real inherited `__proto__` accessor with native receiver and a task result42.
Root's real Slice01 staged-package negative control exits1 at the absent projected
indentLevel getter before any write. Root will replay the same fixture on final
staged bytes; reviewer independently replays the retained source. Use every
actual native symbol for available non-callable equality/kind checks; a fresh
unregistered symbol and a distinct absent string must remain absent. Check own
vs inherited `toString` where the host supplies it. Call a safe extra such as
extracted timeStamp (undefined native result); where actual createTask exists,
compare native/façade tasks' run callbacks returning the same marker/42. Record
actual returns and any naturally observed errors; retain Slice01's standalone
native table-error witness for standard error regression. Never compare fresh
native objects/errors from distinct calls as if identity were promised.

Test Reflect.ownKeys/Object.keys/descriptors/hasOwn/has/prototype against the
projection policy. Attempt Reflect mutations on standard, extra and missing names;
verify false returns, unchanged native descriptors/values, target extensibility,
and continued reflection/live reads afterward. Object.freeze/seal/preventExtensions
and defineProperty should throw normally without changing the façade/host.
Static inspection supports current-member/native-receiver/error-identity semantics
that a host does not expose naturally; disclose such limits rather than fake them.

Root's actual browser probes dynamic bare import after a native snapshot; own keys,
symbols, available extras/enumerability/kinds, own/inherited/absence, safe native
extra call, standard all19/shared count and unchanged native descriptors. Native
accessors may return fresh/volatile objects, so cross-read reference equality is
not assumed. Root supplies actual UI/native logs and exact served-byte receipts;
reviewer independently matches final regenerated package/consumer bytes to them.

Run focused check/lint/fmt for lib and test paths (Makefile omits lib), then final
canonical `make check` with full log capture. Commit the exact stable source before
that final gate finishes so reviewer can replay in its own clone in parallel.
Use explicit git add and commit --only paths, an actual multiline message file,
normal hooks/config and both physical trailers; parse them immediately. Reviewer
owns independent judgement and actual replay; CDC closes/retrospects only after
all source/Deno/browser/full-gate evidence is reconciled.

Durable supporting evidence: this slice's `artifacts/`, serving intake/readback,
actual native/package/browser identities, required gate logs and the minimal
real Lykn fixtures needed for reproducibility. Generated output remains ignored
under owned target directories. Preserve failures, blocked attempts and real exits.

## Author readiness and assignment history

Source-grounded, design-complete, guideline-applied, executable, falsifiable and
coherent: consequential lookup/reflection/mutation decisions above are resolved;
no host mocking or unbounded investigation is delegated. The smaller packet
reuses accepted Slice01 staging/error fixtures and gives browser transport to
root. CC may improve private mechanics within the contract and must escalate
compiler/scope/public-policy gaps. Five refinements maximum; no next slice.

| Date | Assignment | Predecessor | Reason | Disposition |
| --- | --- | --- | --- | --- |
| 2026-12-14 | `cc-prompt.md` | none | Operator authorized live host pass-through increment | independently accepted; slice closed |

## Current candidate and review boundary

Source candidate is `877c8cb8bd62be072214baebe655d99368bc5d04`, tree
`e2a4c54c25866fb354d146fc34e94bd07afdf80d`, clean with only module/test
changes and correctly parsed physical trailers. Focused checks and 11 actual
native tests pass. Real build/dist emits root SHA-256
`d5cb064354d01ee481c9bb2ea796f7e130afd19206ff5ec1c210a0f01ba34550`.
Root's independent staged Deno/live-data/inherited-receiver/task and actual
in-app browser proof passed on these bytes; receipt and exact sources are in
[root observation](artifacts/root-native-observation.md) and `artifacts/root-fixtures/`.
The initial prompt is independently accepted. Both CC and reviewer full gates
exited 0 (1672 suite tests, 76 steps, 482 docs; zero failures). The reviewer
accepted all six rows, including exact final package/page/client GET matches,
native data restoration and an outer prototype check. See [verification](cdc-verification.md),
[close](closing-report.md) and [retrospective](cdc-retrospective.md). Root stopped
only its owned server after byte checks. Slices03–05 remain pending; endpoint
reached with no integration or release action.

## Version history

- 2026-12-14 v1.1. Close Slice02 after independent ACCEPT on exact 877c8cb8,
  actual staged Deno/in-app proof, final-byte replay and both complete full gates.
  Preserve Deno data-only/accessor observation and public-type limits explicitly.
