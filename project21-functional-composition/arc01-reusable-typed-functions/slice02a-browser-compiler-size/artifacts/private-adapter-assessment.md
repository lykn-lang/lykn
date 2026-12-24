# Private adapter assessment — design only

Lead requested this assessment after the 114,751-byte checkpoint. No additional
implementation or size experiment is authorized. The candidate is frozen after
the expressly authorized M6 count and JSDoc correction.

The full-services factory is non-exported and lives in surface-type-context.js.
Passing genuine same-unit WeakMaps and the request list directly, together with
a live sealed-state getter, is simpler than six fresh lookup accessor closures.
Those facts must remain inside trusted local closures: no returned context
property, callback record or exported service may expose them. Inspection keeps
exact handle membership, frozen snapshots and method insertion order; producer
collect still receives only serialized records. This reduces allocation and
adapter indirection without changing authority. It is the lower-risk candidate.

One private preparation descriptor could replace parallel imported, context-
factory and private-setup plumbing. It must preserve three distinct modes:
full inspection with ordinary global names; truthy imported/producer setup with
per-unit local names; and false/null fallback with ordinary names. Empty imported
declaration sets do not imply ordinary mode. Keep the original collect object
and .prepare/.frozenDefault, macro/counter save/restore and initialization stage.
Public v1 graph and producer-profile validation stays on the normal path. This
may be clearer, but has a larger ordering review surface.

Neither has a credible unmeasured gzip estimate. Positional parameter names
shrink during minification; object property keys generally remain. Consolidation
can improve readability while increasing gzip, as earlier trials demonstrated.
Any further authorization should cover one coherent adapter cleanup, test APIs,
identity, fallback and order, inspect actual inclusion, measure, then stop.

Crossing the cap would not establish usable room for S02b. Its smallest correct
local-signature increment needs its own measured cost and explicit design.
Do not promise headroom or spend an assumed reserve.
