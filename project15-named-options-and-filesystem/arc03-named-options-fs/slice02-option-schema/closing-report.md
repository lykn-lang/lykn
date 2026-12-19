# Generic named-option schema closing report

NS-01–03 independently accepted at exact source
`5af89fb9c8992387bec22dce57b3f70981d519ea` /
`8494919c565857d0aecac9c05b8d0f04c1605399`, published on
`codex/named-options-fs-producer`. [Initial CC report](artifacts/cc-results.md)
and [CDC verification](cdc-verification.md) preserve initial
functional acceptance and guide-only HOLD at e35321d0.

The actual pure Lykn library uses private role ADTs (Required and
Choice), validates generic schema choices and defaults, retains exact
raw syntax and supplied option order, and compiles two independent
macro clients with different option vocabularies through the accepted
producer. Both native/public relocated consumers pass 5 macro
invocations, 4 compile/run paths and 25 negatives per backend;
independent extra 28 assertions and producer regression passed.
Exact keyword spelling preserved. Native callback diagnostic
location 0:0 and public macro-name message without source span remain
recorded limitations.

Guide correction only removed the not-yet-existing fs source path
citation; exact committed cites, canonical 1809/117+491 and targeted
fixture gates independently passed. Retrospective: precommit
canonical path scan omitted an untracked guide, so final committed
cited-path verification is mandatory whenever adding a new guide.
Preserve previous failure and exact corrected result; no actual
parser implementation changes in correction01.

NO-01 generic mechanism accepted at this checkpoint. FS-03 and
actual fs/package obligations await read/write and final composed
source on accepted Arc02. Source release, registry publication,
Book main and Project07 authoring remain separate.
