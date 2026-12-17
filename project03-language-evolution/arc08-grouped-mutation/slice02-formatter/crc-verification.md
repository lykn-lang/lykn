# Independent formatter verification

The Luna/high reviewer approved `5bff3d7570eab9ad4c4fc2b3a08c7da0806120f5`.
The isolated `formatter_source_preservation` suite passed 19/19 using
the real Deno binary on PATH. The initial run missed Deno on PATH and
failed only the runtime check, which passed in the corrected invocation.
The two changed files contain the formatter and its test coverage.

Exact goldens exercise compact and wrapped forms, long nested operands,
extra updater arguments and a callback. Comment, malformed input, quoted
and macro-data controls preserve source. Check mode preserves bytes, two
writes converge, and Deno-observed output matches before and after.
