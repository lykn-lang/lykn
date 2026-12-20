# S02 prospective snapshot replays

2026-12-20. Independent CDC execution of copied, real compiler binaries.
These are in-progress snapshots, not independently built frozen candidates or
acceptance receipts. All commands, real exits, stdout/stderr and runtime
observations are retained in the JSON reports under target. Strict Public is
the real repaired 4c39dd12 package, measured as an unchanged route.

## Candidate 1

Copied arbiter s02/target/candidate1 to tools/lykn-candidate1. SHA-256:
`5ec992ba5da459adad9f652b06646abcb3236ab9b5951c291e64787bef5166dc`.

- 65-case matrix: nine failures, comprising check and both compile modes for
  second-argument-after-escape, getter-forward-capture and
  getter-existing-capture. All incorrectly retain evidence and reject missing
  Beta where the approved conservative oracle requires an unproved subject.
- 23-case S01a repair backstop: zero failures, including its three explicit
  prospective S02 diagnostic changes.
- 12 new held-out escape controls: repaired baseline zero failures; snapshot
  has 15 failures from storage-object-alias, storage-array-alias,
  storage-field-alias, uninvoked-capture and forward-uninvoked-capture. All
  overprove and reject. Independent origins, extracted-value negatives and
  unrelated parameter/local shadows pass.

Reports: target/candidate1-matrix.json, target/repair-candidate1-matrix.json,
target/candidate1-escapes.json. Source helpers and fixtures are retained here.

## Candidate 2

Copied implementing CC's updated real CLI to tools/lykn-candidate2. SHA-256:
`0196b052ca99fa9801332aa5843898413f8f348c5409fca9089e6788763cff1c`.

- 65-case matrix: former three cases now pass. Nine new failures comprise
  call-body-after-argument, first-argument-before-escape and unrelated-getter
  in all three native routes. These lose evidence and accept instead of
  diagnosing missing Beta.
- 12 held-outs: 18 failures. Storage object/array/external-field aliases and
  forward-uninvoked capture still overprove; unrelated parameter/local shadows
  newly lose evidence. Existing uninvoked capture now declines correctly.

Reports: target/candidate2-matrix.json and target/candidate2-escapes.json.
The draft capture implementation uses shared spelling-based forward-capture
sets and inherited capture-origin maps that shadowing did not clear. This is
a plausible source explanation, not a claim of source/binary tree equality
while the shared tree continues to change. The exact failures and locations
were sent to compiler CC and arbiter; final evidence needs a frozen tree and
an independent rebuild.

## Candidate 3

Copied implementing CC's next real CLI to tools/lykn-candidate3. SHA-256:
`bc05d0af56a1b67749197e56614d734f36b766d117c9d88b6deb35e50576c77c`.

- 65-case matrix: again overproves second-argument-after-escape and both getter
  captures, for nine failures.
- The boundary suite now has 14 cases after adding genuine captures through
  qualified member reads and receiver calls. It reports 15 failures from
  external-field storage, both uninvoked captures and both member captures.
  Object/array storage and unrelated parameter/local shadows pass.
- 23-case repair backstop passes with zero failures.

These actual reports are candidate3-matrix.json, candidate3-escapes.json and
repair-candidate3-matrix.json. All failures were sent together to compiler CC
and arbiter. The approved uninvoked-declaration capture oracle was explicitly
reconfirmed; a callable invocation registry is not required.

## Final boundary oracle refinement

The retained boundary helper now has 15 baseline-green cases. A direct first
argument, as in (sink x (match x partial)), does not expose x to sink until
the call body begins, so the nested match retains proof. This differs from
(sink (escape x) (match x partial)), where the nested escape call has finished
before the second argument is evaluated. The draft per-argument invalidation
appeared to conflate these; the precise additional positive was sent to CC
before freezing. No final snapshot result is claimed for this added control.

## Candidate 4

Copied real CLI SHA-256:
`40127bacda66b56e9b853ccbb32826a73bfe2b1fbf6b9b74b190b699088970fb`.
The 65-case matrix now fails only getter-forward-capture (three native routes).
The 15-case boundary matrix fails only forward-uninvoked-capture and both
qualified-member captures (nine routes). All object/array/field storage,
independent origins, unrelated parameter/local shadows and both argument-order
distinctions pass. The 23-case repair backstop remains green.

Two additional scope controls were then retained, making the final boundary
suite 17 baseline-green cases. A nested function's forward local value binding
must hide the module binding of the same spelling from a deferred capture.
Candidate4 incorrectly expires the unrelated module alias and accepts its
later incomplete match. The companion same-name let initializer genuinely
reads the outer value and correctly expires it. The extended receipt is
candidate4-scope-escapes.json; candidate4-matrix.json and
repair-candidate4-matrix.json preserve the other runs. Both CC and arbiter
received the exact failure set and source explanation before freeze.

## Candidate 5

Copied real CLI SHA-256:
`f2c6f38bc2abaccb9660f92fefc557209d8818072aee805afef87f333eb26c86`.
The 65-case main suite and 23-case repair backstop both pass with zero
failures. The 17-case boundary suite has six failed route assertions from
two controls: qualified member-call capture still overproves, while the nested
forward-local shadow still expires the unrelated module origin. Member reads,
root forward/uninvoked captures and all prior argument/storage controls pass.
Compiler CC received the precise raw atom-head and inherited-origin lookup
seams and was asked to add both cases to durable CLI coverage before freeze.
No frozen-source or final acceptance claim yet.

## Green snapshots and frozen-tree review

Snapshots 6 and 7 passed all 65 main, 17 boundary and 23 repair cases. Snapshot
7 SHA-256 is f989e90f19bd9afa48a49e6f9cb304b2338e0d0282f3ce847c8b1f047c0989b4.
Frozen compiler 85599f0e57f649d93c823a540bf1aef645b98302 was independently
fetched and built locked/offline. Its own CLI SHA-256 is
af9f1cf7e174b7d2b99d6a997c057347c92b8855ef856235dceca38132cd9a8d.
All 105 prior cases, seven exact Book controls, 26 match-subject unit tests,
nine native integration tests and the three Book wrapper gates passed.

Final source review then found a distinct completed-local capture bug.
callable_scope first added active function-local producer origins and then
removed them because their declarations appeared in the same sequence's
deferred declarations. An uninvoked closure referencing that already-created
function-local value consequently failed to expire the origin. This differs
from the earlier forward-local shadow test, which must preserve the unrelated
outer origin.

The new exact source is fixtures/escape-function-local-existing-capture.lykn.
It is retained in the boundary helper as case 18. All 18 pass the repaired
baseline; the independently built frozen compiler fails only this case in
check and both compile modes, incorrectly diagnosing missing Beta where the
approved conservative boundary requires an unproved subject. Receipt:
target/frozen-local-escapes.json. Arbiter and compiler CC were immediately
notified; the arbiter held close and S03 acceptance. No policy widening or
final S02 acceptance was made while this correction remained open.
