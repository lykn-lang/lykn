# What the Arc14 review changed

The release examples matched the intended behavior. The first assembled
review found a different path by moving a bad selected binding from the
end of an arm into a sequence. Keep the position of the *use* independent
of the position of the match. Include the second binding in a group, a
name shadowed inside a nested block, a preceding effect and a path that
never reaches the use. The focused regression suite now varies these cases.

The analyzer's two walks serve different purposes. A declaration should
stop being visible when the nested scope ends, while a write through its
alias can still change an outer value. A draft that dropped the alias lost
that distinction. The mutating guard control caught it. Preserve that
control alongside the positive scalar and inert nested-block cases.

The first repair left a tracked embedded copy unchanged. Fresh workspace
and browser builds could pass while a new CLI still embedded the old
compiler. For edits to packaged compiler files, compare the tracked
canonical, embedded, build and dist copies before accepting focused
results. Keep M6's cold-cache test as the independent check of that invariant.

Pin source, expected diagnostics, failed inputs and generated outputs
together. Losing the historical Slice 02 packet cost an extra investigation.
Its behavioral replacement is useful evidence, but cannot establish that
the original 31 inputs have all been recovered.
