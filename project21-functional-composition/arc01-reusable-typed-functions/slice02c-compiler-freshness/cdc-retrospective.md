# CDC retrospective — compiler freshness

Finalized after all five rows met on `9c69bcb9`. The separate worktree and
explicit model/role assignment let this urgent delivery fix proceed alongside
S02a without borrowing unverified source or binaries. A single missing-file red
made the stale-cache guarantee concrete; full-tree and two-build controls
distinguished metadata agreement from actual payload identity.

Three correction passes addressed cache helper assumptions, Lykn property
access and strict Clippy guards. In-flight CDC feedback also needed precision:
protecting owned cache ancestry must not reject the configured external base
or normal macOS aliases. Preserve that correction and the original failure,
then test a real `/tmp` path. Exact source/binary identities matter when focused
tests precede a final guard-only edit; final gates rebuild the frozen candidate.

For future compiler edits, include the tracked embedded mirror in the initial
scope, use explicit refresh, and verify extraction after execution. Keep cache
identity private and package checks independent of workspace source. Full-file
integrity has observable I/O cost; report actual samples and limits instead of
assuming metadata-only checks or claiming insignificant differences as proof.
