# Grouped mutation composition retrospective

The Book's real app excerpts covered contexts the isolated compiler suite
did not initially exercise. The parser loop ran through the native CLI,
but the full Book doctests exposed the public compiler's protected
statement-routing problem in a typed function. Keeping the annotated
example and repairing the compiler preserves the intended public behavior.
Include checked function prefixes and loop bodies when introducing new
statement forms, and verify the actual downstream compiler path before
closing the feature.

The original parser also used stale receiver syntax and a call to the
nullary variant value. Running a real representative heading, fenced code
and blank line was stronger evidence than standalone fence doctests. The
renderer control showed byte-identical output before and after grouping,
and direct in-app observation confirmed the anchor and literal text.
[Baseline and browser evidence](artifacts/book-baseline.md)
