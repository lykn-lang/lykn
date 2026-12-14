# Independent S09 correction review: hold one scalar contour

Reviewer: Sol 6.1 High independent CDC context.
Exact candidate `8d081a7442de05d8cefcfe4b4d38b5354a80215c`, tree
`bc880e9939aba5c86696edefce6f34da9c4d9b35`, parent held `29ef52d9`,
maintained published release base `7fb021a3`.
Checkout clean before and after checks. No task source/planning/external Git
writes. Source/build lease returned after all gates and route census.

## Disposition

The three original findings are repaired for their original probes and
independently strengthened controls. HOLD PO-02 and final S09 only for the
already-admitted singleton macro result in a scalar let initializer. Root
confirmed this is the existing PO-02 actual scalar-consumption contract.
PO-01 is retained at its accepted checkpoint; the present successful gates
and repaired original probes are independently reproduced evidence, not a
claim of whole-slice acceptance.

## Before/after original findings

Unchanged original native-compiled Lykn probes were copied from the exact
29 review and executed against the immutable 8d source archive.

- Literal true/false/null and contextual this/super now create no bind-rhs
  request; their alias annotations resolve null. Before, both requests falsely
  resolved an owner. Literal and atom raw before/after logs are retained.
- undefined, NaN and Infinity remain ordinary identifiers resolving their
  admitted owner. Valid RHS spellings number/string/array/any/promise now
  resolve and preserve aliases. Annotation :number still has builtin precedence
  and creates no named-owner annotation request.
- Direct and macro-produced owner initializers now both resolve the original
  owner, unlike produced:null before. A stronger independent source witness
  observes exactly five macro evaluations across direct/grouped/export/let
  and parameter-shadowed contexts. Original returned syntax remains unchanged.
  The four owner-visible annotations equal the same owner; the parameter-shadow
  annotation, member/computed/conditional/statement values all remain misses.
  The matched case and original size payload share that actual Source owner.

## Remaining material finding: admitted singleton scalar normalization

A callback macro returns the actual Source result array `[PacketAtom]` once:

```lykn
(type Packet (Packet :number value))
(let (alias (cdc-single-owner) :alias observed (Packet 1)) observed)
```

The existing let initializer's expandSingle accepts and unwraps this one result
as the actual scalar identifier. Public release7fb and candidate8d both compile
and execute the ordinary runtime specimen successfully, printing 1. Yet the
candidate prepared Source unit's alias annotation resolves null. The sidecar
observes the pre-normalized array at expandAt, before the scalar consumer
unwraps it. This is not new macro array admission or a new source form.

The correction must retain the actual consumer distinction below. In
particular a global singleton-array unwrap based only on an authentic Source
binding event would incorrectly manufacture aliases for discarded statements.

## Exact ordinary route census

One frozen authored Lykn harness ran 6 routes x 4 shapes on release7fb and
candidate8d. All 24 summary cells match exactly; each macro evaluates once.
Raw generated JavaScript, full child stdout/stderr and compile diagnostics are
retained. The source uses a real callable flat constructor so actual value
forwarding versus discarded statements is observable at execution.

| Route | Empty array | Single atom array | Two atom array | Nested array |
| --- | --- | --- | --- | --- |
| ordinary module bind | existing compile rejection | same rejection | same rejection | existing unexpected-node rejection |
| grouped module bind | existing compile rejection | same rejection | same rejection | existing unexpected-node rejection |
| inline-export bind | existing compile rejection | same rejection | same rejection | existing unexpected-node rejection |
| direct-statement bind | compiles; alias undefined | compiles; alias undefined | compiles; alias undefined | existing unexpected-node rejection |
| direct grouped bind | compiles; alias undefined | compiles; alias undefined | compiles; alias undefined | existing unexpected-node rejection |
| scoped let initializer | rejects not-single result | executes scalar Packet; prints 1 | rejects not-single result | existing unexpected-node rejection |

The direct-statement singleton specifically emits `Packet;` followed by
`completionValue = void 0; const alias = completionValue`. Its call fails with
the pre-existing TypeError alias is not a function. Multi and empty arrays use
the same undefined completion. Retain these as non-alias or existing rejection;
do not change their established ordinary output behavior to fix this sidecar.

## Exact independently reproduced green gates

- Narrow `cargo clean --release -p lykn-cli` (20 files, 15.5 MiB) followed by
  authorized normal standard-workspace `make check`, exact candidate, exit 0.
  No source patches, alternate target, stale-target facade or skip flags.
- Build, cited paths (64 documents, 601 historical citations), Clippy, format,
  syntax/lint (231 files), Rust gates green. JS/Lykn 1729 passed (76 steps),
  zero failed; documentation 485 passed, zero failed.
- Separate actual fresh public owner/context + current release scoped-let
  population: 24 + 12 = 36 passed, zero failed.
- Cold actual copied-CLI M6 and mirrors pass. Raw materialized Deno stdout
  literally reports 102 passed (6 steps), zero failed. Cache/compile/status and
  canonical/embedded/materialized byte receipts are retained.
- Standard release binary SHA256:
  `7d6c3928479ace67a9e129fc006724c1316f6c1254a38058cb724638d1dc3629`.
- Frozen public/browser/whole/fragment/JSON/let replay: all fifteen ordinary
  artifacts remain byte-identical to release7fb and eight ordinary executions
  pass. Actual guard argument/rejection, macro, scrutinee, field, clause guard,
  body and wildcard order match; caller Sets and serialized output remain plain.
- Authentic private paired Source/occurrence replay passes unchanged.
- All six declared package namespaces inspected; no new private facade exports,
  export-name artifact exactly equal to release7fb.

## Scope and retained history

Correction changes six scoped paths: type context/core, their mirrors, the
existing public tests and M6 assertion. Actual scalar Source initializer
observation is the only new core call. No grammar, public facade/options,
guard implementation, nominal activation, documentation/API contract, release
or publication change occurred. S10/S11 and later ABI/guide/book/human/Arc06
owners remain unchanged; Project11 remains a downstream proposal.

Raw original 29 probe results are copied under before/. Prior complete hold
packet is SHA256 b6da7234820085aa368d5a265ba1eb3603f4457776b65f0ed6b0fb813901ce41.
Frozen public replay helpers are unchanged. No earlier witness failure was
rewritten. This review adds the positive/negative result-array route census
after the original three repaired observations. Source snapshots/packages and
build caches are omitted from this compact packet; reconstruct from exact Git
pins. All newly authored research logic is Lykn; bundled JavaScript is its
native-compiled output.
