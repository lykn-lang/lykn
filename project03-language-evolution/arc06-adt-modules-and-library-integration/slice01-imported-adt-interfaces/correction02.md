# Correction 02 · declaration visibility

CDC's private payload consumer on the first candidate found an unused
TypeScript expectation. Correcting the trial to separate a type import
from a value read left a real defect. A dedicated CLI regression on
`404ce3c0` accepted all three names that should stay private, resulting
in three TS2578 errors. The metadata type, shared symbol key and generated
variant alias are implementation details. JavaScript did not publish the
key. An explicit empty export list in a copy caused TS2459 for both the
private type and key.

Narrow the declaration module's exports without changing its ESM,
public type/value merging, private field access through a public case,
case token, named ABI exports, or unrelated declarations. CC owns
declaration emission and native unit checks. The coordinator owns
the strict CLI regression and full checks. Independently repeat the
declaration controls, including a real forwarding module.

Visibility checkpoint `69e8977c` passed the three name controls. A second
test used the explicit graph producer. The native constructor enforces
a real private Metadata owner, but the declaration accepted a structural
lookalike and a writable tag. A Public graph producer emitted the old
flat case instead. For a graph producer, match the native nominal choice,
declare an internal token for active private types and check that the
payload is writable, the tag immutable and the type distinct. Leave a
plain legacy producer flat when no qualified use activates it. Retain the
unmodified control and the graph case separately.

Retain the separate direct `:any` observation. Current native checking
requires an unguarded fallback and Public leaves the subject open.
This is documented in the existing Type Discipline guide, ID-04.
Compare with a local control. Do not infer exhaustive ownership from
the import graph or change no-graph behavior in this correction.
