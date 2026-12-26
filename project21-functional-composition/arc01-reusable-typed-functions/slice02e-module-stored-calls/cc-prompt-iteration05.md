# Correction-3 supplement — guards are executable value trees

This preserves the concrete wrapper evidence for iteration04's existing general
guard obligation while correction 3 is still in progress. The substantive count
stays **3**. All prior source/write/freeze/gate/exclusion rules remain binding.
**No Python execution is permitted. Newly authored tooling remains Surface Lykn;
no Ruby, Fennel, handwritten JS/Node or shell scripting substitute.**

Lead observed six Public/browser misses on an in-flight private JS snapshot:
selected guards wrapped in `not`, `do` and `?` compile and reach invalid runtime
calls. The eight-head operator whitelist is not a general exact-use mechanism.
Required-data: all eight input bodies and complete log in task
`target/p21-lead/s02e/guard-review/export/target/p21-lead/guards/inputs` and
`target/p21-lead/s02e/guard-review/guards.log`; inspect the preserved
`delta.patch` for the scoped source snapshot. The original native in this
snapshot is a control, not new native build proof.

Paired `not`, `inner` (do) and `wrapped` (?) guards must reject actual
bad/unproved number input on every route, selected or skipped. Paired `valid`
guards keep outer offset and print 42. Target: **8 successful executions and
24 relevant rejections /32 route observations, eight unique native checks**.
Record these within the existing correction-3 report and preserve first results.

Replace a wrapper whitelist with semantic exact-use traversal. Cover actual
call identity and lexical scopes under arbitrary supported executable wrappers,
while preserving normal guard inference and unrelated admission. Do not infer
new arithmetic or generic policies. Prevent duplicate operand checking/effects;
any call-visit tracking must be local to the current guard/context and cannot
globally suppress another instantiation of the same AST. Reuse existing paths
where they already check a call. Add representative durable wrapper/positive
tests and run this population before the next product freeze. It belongs to
the same correction 3, as lead explicitly directed, not an extra repair round.
