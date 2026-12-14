# CDC retrospective

2026-12-13. The maintenance slice reused the evidence from issue #11 rather
than changing the already merged import-resolution work. The released CLI
reproduced two distinct problems in real workspaces. A deleted source's
old output became a staged module. At a reused path, a current authored
file lost to a generated file with a newer timestamp.

Source presence and source contents required separate witnesses. Checking
only that a path was still in the package would miss a stale body. The new
tests exercise direct warm staging for runtime, tooling and macro, and
compare the source and staged bytes for the path transition. The existing
real plugin tests preserve asset and export behavior. CDC also used a
fresh package consumer to verify the actual configured exports.

The implemented boundary avoids classifying every file in the build cache
as removable. Existing guidance lets explicit compile output reside
there. If a future slice introduces cache pruning, its plan should first
establish how that operation identifies owned outputs. The forward
heuristic is to verify both artifact membership and artifact content
when the current source can change while an output path persists.
