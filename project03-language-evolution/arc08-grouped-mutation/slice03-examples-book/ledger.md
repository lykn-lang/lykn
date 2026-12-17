# Grouped mutation composition acceptance

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| MB-01 | A runnable source example and mutation guidance explain both forms | Run actual example and guide snippets on the accepted CLI and complete `make check`. | serious | GM-04 | done | [Independent review](crc-verification.md) | Show left-to-right operation order, preserved unit behavior and limited use. |
| MB-02 | Actual Book chapters use the forms and their principal examples work | Replay Chapter 36 excerpt on a heading, fenced code and blank line. Compare actual rendered DOM for Chapter 38 via the in-app browser with its pinned control. | correctness-grade | GM-05 | done | [Independent review](crc-verification.md) | Preserve exact compiled snippet and validate anchor, sibling text, stats, button and absence of parsed injected markup. |
| MB-03 | Book and compiler compose in both output formats | Run full Book doctests and normal HTML/EPUB build, inspect changed listings and archive integrity. | serious | GM-05 | done | [Independent review](crc-verification.md) | Record exact source/compiler and Book commits, command exits and counts. |
