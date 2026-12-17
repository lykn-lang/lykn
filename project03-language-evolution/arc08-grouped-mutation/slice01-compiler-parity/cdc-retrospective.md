# Compiler slice retrospective

The group uses ordinary mutation operations in both compiler pipelines.
The public equality and assignment dispatch made intrinsic marking essential.
The first public output used equality until the existing kernel marking
made the ordered writes observable. Testing the emitted program caught
that error even though the generated syntax itself was valid.

Independent browser-entry review first observed a false negative caused by
a warmed build directory from the baseline. The browser package resolves
bare `lang/` imports through that directory. The reviewer rebuilt with the
candidate CLI and compared actual consumed sources before repeating the
controls. Include source-to-staged comparison in future review probes when
the application entrypoint imports through a build directory.

An actual native grouped/expanded pair observed byte-identical stdout,
including a throw after completed writes and ordinary repeated evaluation
of a complex cell target. Its stderr nevertheless reported false unused
bindings on the grouped path. The canonical lint gate also caught a new
collapsible conditional. This corrected the assumption that runtime
equivalence and focused compiler tests were sufficient for the slice.
Retain source-analysis and diagnostic parity when adding syntax that
wraps existing executable operands.
