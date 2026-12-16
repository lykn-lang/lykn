# Demonstrate the shape type at its function boundary

The independent reviewer identified a remaining instructional inconsistency
at `eb3b832d470ac09a32abd0f99504a23ee1f26eb8`. The perimeter function
matches the local Shape ADT, but its parameter uses `:any`. Use
`:args (:Shape shape)` in `examples/surface/geometry-and-units.lykn`
and preserve everything else. This is the only source change authorized in
this refinement.

Carry forward the branch, provenance, no-new-infrastructure and Operator
layout rules in [the initial assignment](cc-prompt.md). Use the real pinned
CLI to check, lint and run geometry. Preserve exact stdout and the existing
compiler advisory on stderr. Run diff check, commit only the geometry file
locally with both trailers and return the exact SHA. Independent review
reruns geometry, retaining the evidence for unchanged files. CDC runs the
full gate at the amended pin.

Use Lykn for authored helper, validation, evidence-processing,
orchestration, JSON and command-construction logic. Shell is for direct
invocation and simple lifecycle. No Python execution, new infrastructure,
mocks, fake harnesses, Git identity changes, external actions or use as
#10 goldens.
