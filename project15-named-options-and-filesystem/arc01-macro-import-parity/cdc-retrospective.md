# Arc01 retrospective

Splitting the observed export/alias bug from the underlying surface
module identity bug kept two public behaviors separately testable.
S01's explicit export and alias repair was independently accepted
before S02 widened the module-specific evaluator ownership. The
same-name control and subsequent callback-map control exposed actual
causal differences that a single successful imported test macro
would miss. The current composed native/public replay verifies
both layers with actual consumer code and no inferred module identity.

The Book revealed the established universal alias idiom, which
changed the surface repair in a small backwards-compatible way.
The example and source guide exercise the accepted form. The
substantive public Rust implementation representation changed in
S02 and needs downstream documentation/accounting; no general
macro evaluator rewrite or app runtime dependency was warranted.
Book editing waits for the fully delivered named-option/await
contract to avoid teaching incomplete examples.

Two canonical/setup failures and one missing raw failure receipt
illustrated the value of frozen candidate bytes, separate per-command
exits and independent actual runtime checks. The CC recovered
the missing tool event rather than recreating it. Record all
future failures promptly and keep generated artifacts associated
with their exact candidate. Arc02 may now use the accepted
macro imports/identity for its macro-produced suspension witness.
