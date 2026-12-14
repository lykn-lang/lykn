# Arc 07 retrospective

Validate the integration base before assuming a small patch is
isolated. Project 10 expanded the teaching inventory, and the
release compiler added a raw declaration observer that changed
the meaning of an otherwise clean cherry-pick. Separate snapshots
of the accepted branch, unmodified release, and composed result
made the new regression easy to attribute and the fix verifiable.

Keep the proof attached to the artifact that actually runs. For
source examples this meant pinned stdout, a native loopback
browser bundle, and final path hashes. For the Book it meant the
generated doctest imports and the rendered HTML and EPUB from the
exact Book commit. This exposed both a stale local Book baseline
and sidebar fences that the extractor could overlook.

The most useful Git check was the parser's output on the committed
message, paired with the exact tree ID. Keep that check with every
handoff so the git history cleanup does not require a separate
round of investigation. Record a legacy failure against its
release baseline and let the approved work finish with a narrow,
explicit follow-up.
