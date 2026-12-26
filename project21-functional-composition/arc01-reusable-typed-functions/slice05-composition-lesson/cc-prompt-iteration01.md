# S05 initial-pass review corrections

This record preserves the consolidated review instructions sent directly to
Luna during the initial implementation, before product freeze. It was written
after those messages, not before dispatch. The initial prompt remains intact.
No additional source scope or compiler work is authorized.

Keep the existing lesson stdout as an exact prefix. Replace every remaining
local `pipe` invocation with `>>>`, including the throw control. If retaining
the appended retry example, use `RetryResult` with precise wrapped and result
annotations instead of blanket `:any`. Match ASCII digits before `Number`,
retain the ten-retry limit and original Err identity, and observe the skipped
validator and zero payload. The lead's Book lesson and
`target/p21-lead/s05/trace.lykn` supply tested shapes. Broad local callable
annotations prove callability only, not a typed generic Result join.

Correct the duplicated opening word in Guide 06. Ensure its and the skill's
prose contrast `(>>= wrapped next)` with `(>=> first next)` and describe local
helpers today. Names and future language-level intent are settled; no public
implementation is authorized here.

The lead's pre-freeze lint found the inner `with-count` shadows the existing
lesson binding. Give the retry formatter a distinct name, update its use,
format and run targeted lint before freezing. Preserve all stdout.

Run the lesson across native checked, stripped, Public and browser and compare
the full S04 prefix plus declared additions. Check the affected guide/skill
fences. Retain the initial failed attempt and actual logs, then notify CDC
immediately at freeze with hashes. Only the initial named source teaching
paths and private `target/p21-cdc/s05/cc` are writable. No Book edits, Git,
Make, Cargo, shared staging or remote operations. All new tooling must be
Surface Lykn; no Python execution, Ruby, Fennel or handwritten JS/shell helpers.
