---
project: project09-htmx-port
arc: arc08-consl
slice: slice03-iterable-log-helpers
status: closed
version: "1.1"
planned-release: null
---

# Iterable log helpers

Deliver `log-lines` and `log-lines-with` on the SAME staged `@lykn/consl` default
namespace, preserving standard 19/native host behavior and the accepted Proxy
invariants. A locally committed, independently accepted candidate must work from
fresh staged Deno and the actual in-app browser. No integration/release is promised.

## Authority and ownership

Duncan approved Slice03 ONLY on 2026-12-14, same Autonomous Mode and explicitly
selected Sol 6.1/high CDC plus distinct Luna 6/high implementer/reviewer. Reuse
`/root/consl_cdc`, `/root/consl_cdc/consl_cc`, `/root/consl_cdc/consl_reviewer`.
The endpoint is this slice; Slices04–05 stay pending. No model substitution.

Planning: `.worktrees/planning` / `planning`, initial inspected HEAD c576f7ae,
parallel Arc03 artifact paths preserved. Source: `.worktrees/project09-arc08-slice03`,
`codex/project09-arc08-slice03-consl`, created clean directly from accepted Slice02
`877c8cb8bd62be072214baebe655d99368bc5d04`. Live release was separately observed
at fe14d206 (Operator packet referenced fede5999); neither is an integration pin.
No merge, rebase, push, publication, release or remote CI is authorized.

CC exclusively owns source/index/build outputs: `lib/consl/mod.lykn`, relevant
`test/lib/consl_test.lykn` regression updates and new
`test/lib/consl-lines_test.lykn` if needed. Manifest/project wiring stays intact.
CDC owns planning/closure and preserves the distinct review verdict. Root owns
external browser/server transport, actual CUA, independent standalone staged Deno
proof and real native logging-failure witness. CC must not duplicate that server.
Reviewer writes only owned temporary clone/consumer/logs after stable SHA handoff.
Evidence belongs in this slice's PLANNING `artifacts/`, never source artifacts/.

Use real Deno 2.9.6 from `/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime`
and build the actual assigned-source CLI. Explicit command workdir and absolute
patch paths are mandatory; keep the empty compatibility cwd until all tools end.
Current AGENTS was re-read, including linear-integration guidance, which grants
no integration authority here. The framework 3.2.0 and previously loaded method,
verification, testing and JS/Deno/source skills remain applicable.

## Binding helper contract and implementation

`log-lines(values)` accepts a synchronous iterable. For each yielded original
value, perform one current native log call with exactly that ONE argument, then
advance the iterator. `log-lines-with(formatter, values)` calls the formatter
once as a bare unary function with the current value, then looks up current
native log and logs that single formatter result before asking for another item.
Both return undefined/void; empty input makes no formatter or log call. Preserve
original values/references, native inspection and embedded newlines. No collect,
Array.map, join, spread, stringify/coercion, async/await, output batching or
native logging cache. No added validation/wrapping changes exception timing.

Recommended exact shape (uncompiled design sketch): two typed surface `func`s
with `:any` inputs and `:returns :void`, each using one `for-of`. `log-lines`
binds `(read-native-member "log")` inside the loop after the value is yielded,
then calls that local binding with the value. `log-lines-with` first binds
`formatted` to `(formatter value)`, next binds current native log, then calls it
with `formatted`. The accepted private native reader supplies receiver binding;
no authored invocation wrapper is added around native logging. The `:any`
formatter deliberately avoids eager argument checks before iteration. Valid
formatters are synchronous functions; their return value is logged untransformed.

Before Proxy construction, define own `logLines` and `logLinesWith` on the
private target as enumerable DATA descriptors, explicit writable:false and
configurable:false, whose values are the two helper functions. Do not bind
helper functions on get: a non-configurable/non-writable target data descriptor
requires that exact function identity. Existing target-own-first get/has/descriptor
logic gives helper collision precedence over a same-named native extra. Existing
native-first unique ownKeys union appends missing owned helper keys exactly once.
No native helper collision is synthesized in tests; prove priority structurally.
Keep every native/standard trap and mutation rejection unchanged.

## Failure and resource semantics

Use native synchronous for-of semantics without an authored catch/finally or
manual iterator implementation. Formatter or native logging errors in the loop
body escape as the SAME error and trigger normal IteratorClose; completed logs
remain and no subsequent value is requested. A generator's finally runs once.
An iterator next()/value-step failure escapes according to native iteration;
no synthetic return/extra cleanup is promised. A throwing generator unwinds its
own finally. Do not conflate those two mechanisms or hide partial output.

Root has proved that a caller-owned object with standard
`Symbol.for("Deno.customInspect")` throwing a sentinel causes actual standalone
Deno console.log to throw that exact object. This is a real native input protocol,
not a replacement console or fake logger. Reuse root's actual reference/staged
fixture to verify native logging failure and IteratorClose through both helpers.
Do not close stdout, monkeypatch globals or invent host methods. Other hosts may
not supply this inspection hook; report actual host limits rather than emulate it.

## Verification and source grounding

Six-row [ledger](ledger.md) owns acceptance. CDC inspected accepted module/tests,
manifest/project wiring, `examples/surface/contracts.lykn`, actual source guide00
void/generator/for-of definitions and tests, source06 generator/effect-loop idioms,
Slice02 retrospective and root's real helper/native-inspector fixtures. Guide00
`:returns :void` explicitly suppresses return values/checks; no return guard is
needed. Source06 ID-05/24 supports genuine generators and for-of side effects.
Primary [IteratorClose](https://tc39.es/ecma262/multipage/abstract-operations.html#sec-iteratorclose)
semantics support engine-owned cleanup instead of a second implementation.

Use the EXACT multi-clause `format-value` definition from the pinned contracts
example (copy only that function, not the example's top-level logs). It distinguishes
unary string/number/boolean handling and rejects map's extra arguments. Preserve
its original definition as the witness, including existing source spelling.
Test mixed scalar/object/multiline raw values, Set and genuine generators, void
returns, empty silence and zero formatter calls; stream order must be
`yield A → format A → log A → yield B`, never eager collection or batched formats.
Use actual native output and source/ESM inspection for single-argument/object
identity properties the host does not expose in console text.

Test exact formatter sentinel plus one generator finally and no post-failure
resume; iterator-thrown sentinel plus its own finally; and root's actual native
inspection sentinel through each helper with completed prior output and cleanup.
Genuine generator/Set/caller-inspection inputs are real input values, not fake
external services. No console spies/stubs/mocks or duplicated logging behavior.

Update reflection regression to include BOTH owned helper keys and data descriptor
shape while retaining all 19 standard/native extra/symbol/own-inherited/absence/
mutation/prototype/passive checks. Use target-owned helper precedence, not an
assumption that every non-standard name has a virtual getter. Keep actual native
inventory versus owned additions separate. Reuse Slice02 real host/data regression
fixture where applicable; no broader new host-write exception.

Build/dist actual package, check generated root export exists and any declaration
limits, copy it to a fresh owned external consumer and derive bare-package import
from generated metadata. Preserve zero-import/consl-only graphs and hashes. Root
already prepared exact fixtures at
`/private/tmp/lykn-consl-a08-s03-root.mea601w3/target/consumer/` (browser-client,
native-inspector-reference and a staged logging-failure fixture when supplied).
Its accepted Slice02 negative rejects missing helpers. Root supplies actual Deno/
CUA/native-log/served-byte receipts; reviewer regenerates final package and matches
those exact bytes. Send root usable stage path/SHA BEFORE long source gates.
No duplicate browser server/transport or handwritten JavaScript helper.

Run focused source check/lint/fmt (lib is omitted by Makefile traversal), then
commit stable exact source promptly with explicit paths, an actual multiline
message file and both parsed physical trailers. Run final `make check` with
COMPLETE stdout/stderr capture while independent reviewer replays the candidate
in its own clone. No duplicate docs gate. Preserve failures, actual exits/counts,
root observation attribution and useful public-type/integration limitations.

## Author readiness, evidence and assignment

The recipe is source-grounded, consequential behavior is resolved, relevant
language/invariant rules applied, outputs/paths are executable, and real old-
package rejection/order/arity/error oracles falsify incorrect implementations.
Private naming is discretion; compiler/scope/public-policy gaps return to CDC.
No new investigation or later slice is delegated. Five refinements maximum.

Artifacts home: this slice's planning `artifacts/`, for intake/readback, actual
required gate logs, package/host identities and minimal used real Lykn fixtures.
Keep generated output ignored under owned target paths. CDC alone writes close,
ledger, independent-verdict record and retrospective after actual acceptance.

| Date | Assignment | Predecessor | Reason | Disposition |
| --- | --- | --- | --- | --- |
| 2026-12-14 | `cc-prompt.md` | none | Operator authorized the two iterable helpers | accepted at 6a823051; endpoint reached |

## Accepted result and version history

2026-12-14 v1.1 closes the original six-row contract at
`6a8230512c3c814cae60eb52c14e2dd9373215bc`, tree
`487454e76033edd85606a1869c6c811a19ff4284`. Both helpers compose with the
standard/native façade and pass actual staged Deno/in-app checks. The distinct
Luna reviewer ACCEPTED all rows without findings after independently rebuilding,
matching exact served bytes and completing make check (1,678 tests/76 steps,
482 docs, zero failures, exit 0), matching CC's full-gate outcome. See
[close](closing-report.md), [verification](cdc-verification.md) and
[retrospective](cdc-retrospective.md). No contract amendment or corrective
implementation iteration was required. Slices04–05 remain pending; no integration
or release occurred. The initial v1.0 contract above remains preserved.
