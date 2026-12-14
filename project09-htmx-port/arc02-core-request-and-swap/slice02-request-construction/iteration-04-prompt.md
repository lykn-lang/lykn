# Generic repeated-array invocation and conditional swap preparation

Fresh independent source review found that the exposed fixed-arity splice
wrapper breaks splice(start) and multi-insert calls. Raw returned array methods
can also leave the backing FormData stale. This is an RQ-03 correctness item,
not a requirement for exhaustive Array API testing. The lead and CDC prefer
the small source-aligned correction over knowingly retaining incorrect code.

Use documented ordinary Lykn rest arguments. Keep upstream's one-value push
append-only special case; for other callable array properties apply the full
arguments against the raw repeated-value array, then delete/reappend using
forEach semantics (holes skipped). Preserve pinned non-push return undefined.
Index assignment remains a separate backing-data synchronization path. Do not
expand broader object/enumeration/filtering policy; that remains Arc03.

Add two real native form callbacks with exact upstream/candidate wire order:
splice(1) and splice(1,0,'green','gold'). Existing push/scalar assignment proof
remains retained. Compile/freeze this scoped corrective source snapshot early.
Root's targeted UI and exact normal/canonical gates, plus independent source/
package delta, still determine S02 acceptance.

The lead explicitly allows S03 bounded intake/source preparation immediately
after this corrective freeze, while RQ-03 validation runs. Preserve S02 served
assets during active UI and record its exact corrective SHA. Do not mark S02
done or accept S03 until S02 closes. No additional Operator gate is inferred.
S03's issued conditional prompt records the ordinary swap/composition scope.

No Python execution is permitted. Every authored helper/orchestration/
validator/evidence-processing/JSON/command logic is Lykn, no handwritten JS/
Node/alternate scripting or shell-logic replacement. No mocks/fake DOM/XHR/
services/CLI, generated-byte or identity edits, permission/safety/staleness/
citation bypass, unrelated compiler/Rust/license changes, merge/rebase/push,
remote CI/publication/release or other-arc implementation. Protect other work.
