# Lessons for the next callable review

A pair of successful calls can hide a bad definition. Start with a
function whose body returns a constant, leave it uncalled, and require
the type checker to explain why that body breaks its promise. Then
call it only at the type of that constant. C2 needs an equivalent
callback that the runtime never invokes.

An error exit can hide a weak diagnostic or a malformed fixture.
Record which binder, types and origins explain each conflict. Test the
positive twin of each rejection. The [checkpoint history](artifacts/independent/cdc-checkpoints.md)
distinguishes a genuine recursion test from a demand for arithmetic
inference and separates an unsupported body from an invalid result.

The canonical package, embedded copy and staged copies can disagree
during a correction. Freeze the entire candidate before running the
combined suite. Keep the preceding run as history when a pin changes.
Replay the legacy cases unchanged, including diagnostic expectations.
See the [four gates](artifacts/verification-history.md).
