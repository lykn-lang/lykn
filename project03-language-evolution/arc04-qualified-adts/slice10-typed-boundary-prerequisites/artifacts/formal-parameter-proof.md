# TB-02 formal-parameter lowering proof

Luna 6 High investigated the implementation boundary at published source
`62120687d14f979787f9561bfc7dddc22a8f4897`. Sol 6.1 High independently
replayed the ordinary scope discriminator and generator mechanism. No
tracked compiler source changed.

## Accepted observations

- Luna's named `func` and anonymous `fn` witness reads the nested
  selection once, then evaluates the later default using its leaf.
  Native reaches both bodies and returns 23. Public Source checks the
  unrelated outer variable `c` and throws before either body. The native
  generator trace places getter and default effects before the caller's
  after-call marker, with body effects after that marker.
- The ordinary discriminator compares the original formal shape, staged
  initialization with a body block, and staged initialization with a
  separate arrow body. On native and public, the block lets a hoisted
  body `var` alter what the default closure sees. The separate body
  restores the original result. It gives its colliding `var name` the
  original parameter value while the default closure retains the
  original parameter binding. The receiver, `arguments.length`,
  inferred default function name and callable arity agree.
- The generator probe evaluates setup in a computed rest-object
  binding, writes the frame to a private raw slot, and selects
  `length`, an own property of the fresh rest array. Independent
  execution confirmed generator kind and prototype, synthetic arity,
  and distinct state under reverse resumption order. Getter exceptions
  retain identity at call and guard exceptions on resume. Returning
  from an unopened iterator preserves initialization while skipping
  guard and body.

## Implementation boundary

Native `PreparedParam` and public `prepareTypedParam` represent a
pattern and checks. The single-clause and anonymous/generator
consumers emit that pattern as a JavaScript formal and the checks
in the body. The published multi-clause path supplies the ordered
selection operation. Formal lowering additionally needs to preserve
the parameter environment and the body environment.

Model raw argument capture, ordered parameter initialization, and
guard/body entry as distinct steps. Preserve native binding defaults
in the staged region, including function-name inference and TDZ.
Where a body `var` redeclares a parameter, give the body its proper
initial value in a separate binding. Copying every parameter would
split the binding even without such a redeclaration. Use the existing
lexical binding facts to distinguish the cases. Keep signature length,
receiver and argument observations in the differential fixture.

The generator witness establishes a setup mechanism that retains the
native generator object. The experiment constructed its computed key
through ESTree because the current ordinary object-pattern writers
lack this general key expression. Product lowering needs an owned
representation, proof of live binding behavior between defaults and
the body, and composition with existing rest and assertion stripping.
The synthetic callback in the probe is experimental.

Retain the earlier iterator-close and direct positional alias
admission findings. A typed selector reached through iteration still
needs original-versus-lowered tests for partial close and close after
an abrupt nested selection.

The [proof packet](formal-parameter-proof-replay.tar.gz) contains the
current Source traces, the mechanism experiments, the reviewer report,
the cancellation control and the first ordinary authoring failure.
Its 139 entries have archive SHA-256
`65b7790b68b536c91c0cb68c7fb4f8643633eace4ec8f6e166acedcb1cf9ee2d`.
The independent disposition accepts feasibility evidence. TB-02 remains open.
