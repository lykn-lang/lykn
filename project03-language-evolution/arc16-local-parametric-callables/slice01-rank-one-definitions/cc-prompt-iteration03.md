# Correction 03 · make the relationship visible in errors

The independent review of [C1](slice-plan.md) found that existing
rejections do not consistently explain the conflicting choices.
Use the same paired branches and assignments. This is a diagnostic
correction, with no new accepted syntax, inference or runtime effect.
Preserve all existing negative cases and the restored pre-C1 wording.

For repeated-parameter and result-context conflicts, show which
function and type parameter were involved, both origins and their
incompatible types. For missing type evidence name the unresolved slot
and suggest supplying a typed bind when the result determines it.
Diagnose mutually recursive generic groups directly. Retain the
first relevant source location. Do not reorder the runtime computation
or re-evaluate source expressions to obtain error text. Use the existing
independent cases as controls, add durable assertions, and preserve
the precise messages from both routes. Native CC owns Rust, Public CC
owns canonical and embedded JS. Sol 6.1 High CDC independently verifies
the combined result. The coordinator runs release, checks and Book
gates privately. No contributor commits or publication.

Use Lykn exclusively for authored helper, script, orchestration, validator,
evidence-processing, JSON and command-construction logic. No Python
execution or parity exception. No Ruby, Fennel, handwritten JS/Node,
shell helpers or other substitutes. Direct shell/CLI invocations and
simple filesystem lifecycle only. Repository compiler source and its
normal product tests remain in their own languages.
