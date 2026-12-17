# D04 independent construction readiness and runtime proof packet

2026-12-17. Compiler parent `d7d7c61a771f7f92307a49c15ae1e2f4eb2f8b6f`,
Book parent `b69fa88367614121f6db2d9cefadd8fedfce6f7f`.
Read planning S11 record 59ebb827, S01 Source/runtime/ABI contract,
constructor preflight, D03 receipt, and issued D04 prompt at 458d2277.
No source/Book/planning changes, Python, CUA, integration or publication.
All authored runtime inputs and the producer/consumer programs are Lykn.

## Construction checkpoint readback

The issued bridge activates only a private top-level owner with a real strict
Source qualified call/value occurrence resolving to an exact owned case.
This selection is a temporary task-checkpoint boundary, not final language
semantics. Active owners have no implicit flat case bindings. Inactive,
inline-exported, raw/lax and fragment routes retain their actual old behavior.
No user flag or new compatibility export aliases are invented. Final S11
migration must remove the selection bridge; same-unit inline-export construction
and changed public ABI still require the recorded S12 composition.

Selection must reuse authentic same-unit occurrence and lexical facts. A quote,
annotation spelling, property key, computed/dynamic receiver, explicit escape
or raw/lax fragment must not accidentally activate an owner. An immutable alias
qualified occurrence can activate the original owner; a shadow cannot.
A bare owner value used only dynamically is not enough under this interim rule;
do not teach this as a general finished namespace feature.

Exact d7 source inspection confirms a real pre-emission dependency: native
collect_analysis_inputs registers every type into TypeRegistry's global short
case map and introduces short cases into ScopeTracker. It rejects duplicate
short cases before emission. Emission-only changes cannot make the D04 two-owner
witness work. Active owner declarations and bindings must be separated from the
legacy flat projection/conflict path, while inactive/inline controls retain
actual admission and output. An ordinary function/value sharing only an active
short case name must remain ordinary. Continue legacy pattern projection only
at its recorded scope; it is not nominal matching or owner membership.

The S01 object contract is precise: fresh private Symbol per evaluated owner;
Symbol.for metadata key shared but not itself identity; immutable enumerable
tag, immutable non-enumerable own brand, mutable/configurable own payload slots;
shallow frozen namespace and frozen zero singletons. Use finite compiler-owned
intrinsics and complete null-prototype descriptor tables/records. __proto__ is
safe own payload data. Construction must still evaluate the actual qualifier
before arguments. Detached fielded calls retain JS arity and existing field
checks, not a new runtime arity checker. Named membership and qualified dispatch
remain later evidence, and no anti-forgery/deep-freeze promise follows.

## Actual-module-instance discriminator

Sources:

- `owner-producer.lykn`, SHA256
  490c225bbb8f8a70fd1194a77b9d559a44dac4e70f07fcfb6da49c7b6068cc08
- `module-instance-proof.lykn`, SHA256
  e249652121556fdebb7ba5de0956058884a32cd4065072b88ef0d2a5c343c84a

Compile producer to `target/<candidate>/owner-a.mjs`, copy that exact generated
file to owner-b.mjs and verify cmp0. Compile the consumer into that same folder
and run with real Deno. It imports owner-a twice through named aliases and
owner-b as a distinct real module instance. Only ordinary functions cross the
module boundary; the type namespace/token is private. This does not invent
an imported-owner interface or S12 ABI.

Required candidate stdout:

    token-symbol true
    one-owner true
    same-instance-alias true
    separate-instance true
    zero-instance true true

This rejects per-call tokens, Symbol.for-derived owner identity, source-hash
identity or fresh zero values on each read. It also positively proves the same
actual producer instance shares a token through ordinary named aliases. Static
file copying is lifecycle only; actual Deno module evaluation supplies identity.

## Alias TDZ discriminator

`alias-tdz-proof.lykn`, SHA256
b1ca1843e2fedf238f5b85b0263e2b0a7f2c03f2e651583c88a4a30d0cc0978d.

A hoisted function is called before Later is initialized, then after its
immutable owner alias declaration. Required candidate stdout:

    tdz ReferenceError 0
    after hello argument

The zero effect count proves qualifier evaluation suppresses argument effects.
The late successful constructor disambiguates genuine TDZ from an absent
namespace. It catches lowering that substitutes a linked owner/helper and skips
the actual source qualifier read. Run checked and stripped, native/public/browser,
and actual kernel writer where it applies.

## Inherited descriptor discriminator

`descriptor-pollution-proof.lykn`, SHA256
b4b114c1f86e8c79c97ebd4a1a2208b775fda37537452a357bb2b8a3ae8f0067.

Run in a fresh standalone Deno process. It checks Object.prototype has no own
get property, installs a throwing inherited get accessor, then executes the
top-level Parcel declaration before constructing payload/zero values. Ordinary
prototype-bearing descriptor records would read that inherited accessor and
throw. Correct complete null-prototype descriptors allow namespace, singleton
and payload construction. The property is deleted on the successful path; a
failure aborts that isolated Deno process and cannot pollute another test.
No type is nested inside a try or function.

Required candidate stdout:

    namespace true
    singleton true
    payload hello
    inherited-reads 0
    clean true

This is a real host-descriptor check, not a fake Object implementation or copied
constructor algorithm. It does not test blanket prototype hardening. The setup
uses actual Object.defineProperty; it is not compiler-owned output under test.

## Frozen native before state and limits

Frozen native D03 binary copied to `target/d03/lykn`, SHA256
c07d309672a52ef3d79dfc13d131f5b22f234ceaff6b9166149567cea6d3b3dc.
This is the native stable binary previously reviewed; no new compiler was built
from the shared in-flight D04 source. Its native source corresponds to the
accepted D03 construction baseline. Generated files stay under target/.

All four Lykn sources compiled successfully with that real binary. Descriptor
proof compile reported unused previous-get despite its read; retained warning.
Producer output copied to A/B compares byte-identically. Actual Deno module
consumer execution exits1 at Label is not defined. TDZ execution prints
`tdz ReferenceError 0`, then exits1 at `const Later = Label` because the baseline
has no owner namespace. These are before oracles, not successful construction
proofs. The pollution program was compiled but intentionally not executed on the
known missing-namespace baseline; candidate runtime result remains unproved.

Use the same unchanged sources with each real D04 route when a stable candidate
exists. Do not infer constructor runtime acceptance, descriptor correctness or
instance isolation from these successful baseline compilations.

## Additional discriminators for composed review

- D04 canonical two-owner construction witness across checked/stripped, public,
  browser, actual kernel writer and copied embedded route.
- Active short case names coexist with ordinary same-spelled source functions/
  values; no flat local binding appears for the active family. Inactive and
  inline-exported producer/consumer JS+DTS remain their old exact boundary.
- A value-only qualified use activates its owner; inert syntax/annotation-only,
  shadowed, computed, kernel and lax controls do not.
- Bad field payload throws only with checks; stripped result retains brand/tag
  and mutable bad payload. Detached extra arguments remain ordinary calls.
- Tag/brand descriptors, shallow payload mutation, normalized hyphenated tag,
  safe __proto__ payload, namespace member immutability and host-root shadows.
- Namespace binding/name collisions follow the accepted exact Source lexical
  policy and stable public data-key collision rules; no old normalized lexical
  collision is reintroduced incidentally.

No independent candidate verdict is given until real D04 emission and its paired
Book construction lesson are available. Full match/guard/ABI and human gates
remain open after this construction checkpoint.
