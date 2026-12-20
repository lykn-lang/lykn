# S03 CDC retrospective

2026-12-20. Accepted exact compiler1cd0abf8 with Bookef72051. Functional
evidence and independent/arbiter distinctions are in cdc-verification.md.

The S02 machinery paid off: the first requested snapshot passed the61 new and
106 retained semantic controls. Independent exact-head replay later added two
actual macro controls without changing the approved behavior. Warm isolated
clones/caches made the rebuild fast while preserving the predecessor binary
and evidence. No production/planning writes were delegated to CDC.

The important new distinction was singleton identity. Distinct reads are not
distinct fresh objects. The arbiter settled shared expiry, fresh-read recovery
and re-escape through old aliases before implementation; the permanent native
tests now capture these rules. Existing ordering controls also caught a draft
per-argument premature barrier before freeze rather than after a broad green.

Book review caught an evidence-ordering mistake: Object:is inspections passed
the value to calls before the match, exhausting the very proof the lesson
claimed to teach. Moving inspection afterward and testing an omitted sibling
in expression position made the explanation and executable evidence agree.

One CDC setup issue was useful to retain honestly: Public persists user macro
definitions within a process. Two controls reused a name and failed equally
on old and new compilers. Distinct names fixed test isolation; original receipts
remain, with no grammar or production change. Future multi-source Public
replays should use unique macro names or explicit fresh-process isolation.

Carry forward the same practice in S04: settle join/effect distinctions before
coding, preserve both sides in durable native and independent Lykn controls,
and verify actual expanded if/cond routes. Keep static evidence, runtime
dispatch, payload facts and current Public limits separate. No new blocker
or process-policy exception remains; no promotion is authorized by this close.
