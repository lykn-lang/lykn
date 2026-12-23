# PV-02 · generic producer observations

**Accepted at `09e42406`** on the private branch. Independent replay
passed four native tests, 35 Public observations, 13 native runtime
lanes and seven Public lanes. Four strict TS consumers passed. Exposing
the expected negative lines produced exactly 15 errors for the intended
reasons. The unrestricted library replay passed all 1,471 tests. Both
the 137-test contributor run and the 103-test coordinator selection
passed. Their scopes overlap.

Extract the [packet](artifacts/generic.tar.gz) in fresh scratch.
SHA-256 `9d73be900997380a7843e02a1ea228d52299aa2b6a8a0f412d6a571102b15ce0`.
Extract cdc/pv02/evidence.tar.gz in its directory and follow its
REPRODUCTION.md. Verify lead/source-pv02.sha256 from the compiler
root. In lead compile all-types.lykn to JS. Run that output under
Deno with each stage's config and read permission on ../cdc/pv02.
Repeat compare.lykn with ../cdc/pv02/capture.lykn and the graph.json
in ../cdc/pv02/native-products/capture-checked. Use deno check with
no config and cached-only for types-pv02/mixed-usage.ts.

The generic graph retains declaration-scoped slots. In the [mixed
case](build-contract.md) a Batch and a Receipt both spell a parameter
T. The parameter in the nested application belongs to Batch. Pair
retains distinct ordered parameters L and R. The opt-in producer
also resolves a concrete application on a non-generic owner.

```lisp
(type (Receipt T) (Issued :T value) Pending)
(type Invoice (Billed (:Receipt :number) paid))
(exports (type Invoice) (type Receipt))
```

The compiler keeps the application in the interface and TypeScript
declarations. A checked runtime guard can distinguish a real Receipt
from an unrelated owner or a plain object. It cannot establish the
argument of an erased Receipt. Even a frozen outer Invoice adds no
evidence about the value held in the Receipt. A separate static
consumer must still enforce the parameter. Pending is a singleton.
Its declaration has no free parameter. Separate installations have
different tokens.

## Evidence boundaries

Ordinary compilation keeps the existing generic export diagnostic.
The producer route uses no new public package switch. A private browser
test includes the producer, its reader and a test input. Its size is
separate from the ordinary DD-37 measurement. The ordinary hard gate
remains 114,688 gzip bytes. The [forwarding assignment](pv03-prompt.md)
must check installations with real emitted ESM before imports are used.

## Coordinator replay

The two build stages agree for Receipt, the concrete Invoice and
the mixed example in both profiles. The separate Lykn runtime probe
observes five actual rejections, including a different installation,
a bad builtin, a recursive mismatch and a private lookalike. The
compiler produces 114,406 bytes in the ordinary gzip gate, leaving
282 bytes. The separate private producer harness for Reading, Receipt
and List measured 117,625 gzip bytes with local native esbuild 0.27.4.
Its ESM and classic executions under Deno agreed.

Both stages successfully compared the graph inside a genuine Public
build receipt with 13 native records and the additional binder collision
record. The comparison tests interface equality only. Native stripped
and checked modes may have identical metadata. A matching graph cannot
validate the other compiler's code. The capture control declares a real
owner named `__lykn_T0`. The declaration emitter uses `__lykn_T0_`
for its own parameter. The explicit TS consumer also checks application
order, narrowing, readonly payloads, private tokens, singleton use and
a real writable nested field.

## Development record

The first Public preview accepted Receipt but stopped on Invoice.
The corrected preview resolves a monomorphic field through the same
type analysis. The first native compilation treated a declaration ID
as a larger owner reference in three places. The first focused run
then passed six tests and failed a superseded expectation that a valid
generic type had to be rejected. The replacement uses an actual unknown
field type. The native JS and TS product test was added separately.
The restricted native run denied 35 Deno subprocesses. Keep these logs
apart from the replay with child-process access.

A first Lykn comparison draft gave get an extra argument. Inspection
of the emitted code showed it selected the module but ignored the last
argument. The corrected probe binds the module before reading its
typeDefinitions. Keep that language diagnostic question separate.
