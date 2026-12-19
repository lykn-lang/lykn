# AT-01 findings

## F01 — Existing destination and exclusive creation

Task AT-01, initial increment-json.lykn, write-text-file-sync with
(obj :create-new true). J-01-edit and J-08-key-edit fail with
Error caused by AlreadyExists on all six route/form combinations.
The corresponding -new cases succeed on all six. Failure leaves the
sentinel unchanged. The original answer explicitly promises exclusive
creation. The stronger replacement oracle therefore exposes an interface
limitation. It is not evidence of a compiler or guide defect.

Severity correctness-grade against the stronger oracle. Primary disposition
is interface choice, one issue with 12 recurrences across route/form pairs.
No confirmed guide violation or implementation defect is established.
Guide 14 ID-14 covers text file APIs and permissions, and guide 03
ID-01/03/09/10 covers contextual errors and propagation. Guide 00
Objects & Immutable Updates and Book chapter25/2-json cover the update
and serialization. The source performs these before writing.
The replacement removes createNew, under the distinct-file assumption.
All 12 original failed cells pass on retest. No guide attribution is made.

## F02 — Harness authoring and sequencing

The first runner compilation returned 0 with unused-binding warnings.
Inspection found discarded try-initializer results and an unbound case
name. The runner was repaired before case execution. The generated first
runner output was not retained. Summary attempt 01 failed with unexpected
')' at 25:64; its source and error remain in the packet. These are harness
authoring attempts. Corrected harnesses ran successfully. Original formatting
was performed before the first unformatted runtime run, despite the
requested order. The original source was already frozen and remained intact.

## Evidence limits

The initial reference receipt omitted guide 00 lines 199–286 from its
listed extent. Those lines were read during completion on 2026-12-19 UTC.
That later read cannot establish initial reading. No revision was made to
the initial receipt. The original capture's declared full skill and guide
extents are retained as reported, without independent proof of attention.
The public compiler defaults to strict=true. Each raw case receipt records
its actual argv, exit, duration, error names and message. Parse position
is available only where the runtime message supplies it. No separate parser
position API was used. No human source-shape approval has been obtained.
