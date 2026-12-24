# S02d retrospective

The functional input was 253 gzip bytes over 112 KiB. Retained sharing reduced
it to 46 over; it did not meet that budget. Duncan then chose a temporary
120 KiB policy and declined the separate split. We measured that policy alone,
then restored the clearer original classifier and measured again. This keeps
the engineering result, policy decision and acceptance criterion distinct.

The repeated budget problem spans the arc. S02a had only two bytes of margin
while more browser compiler work was planned. That checkpoint's closure could
not settle the cost of local signatures or subsequent features. Early LS-04
measurement exposed the issue, and the explicitly authorized functional/size
separation kept the candidate reviewable. Future arc planning should record
remaining compiler work against available capacity before treating a passing
slice measurement as room for the next feature.

Source reductions do not predict gzip savings. Parameter sharing worsened gzip
by 8 bytes, Fn/GenFn extraction by 28, and surface lookup sharing by 49 despite
smaller raw output. Each was measured, preserved and reverted. Small retained
changes were also reviewed for clarity: the 2-byte discard consolidation was
removed once policy allowed it. Keep official measurements tied to exact inputs;
avoid a cycle of arbitrary compression experiments.

Independent proof mattered beyond a green suite. Catch traversal required two
phases with different fallback/key/RHS behavior. Label cleanup required a leaf
path proof, preserved foreign-field normalization, and exact initial versus
suffixed preference. Full 48/30 snapshots and real formal/label tests supported
the source review. The role-correction prerequisite also retained definitions
as definitions rather than admitting a tag workaround. Preserve these paired
positive/negative controls for future changes.

The lead's nested-export measurement initially found the parent Git root.
That reconstruction was excluded and repeated with effective root/worktree
verified. Source export alone is not measurement isolation. Future receipts
should state effective measurement root along with hashes and tool versions.
CDC used its own copied export for tests and the actual task worktree for both
policy gate measurements, keeping shared build paths undisturbed.

Follow-through: lead and Operator review the temporary 120 KiB budget at Arc01
closing and before another increase, as documented in source. LS-05 retains
ordinary-return/module-host-argument boundaries; LS-06 retains teaching, Guide,
skill and Book review. No further optimization or separate split is authorized
by this closure. Parent ledgers and source integration remain lead-owned.
