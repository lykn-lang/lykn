# Linear compiler/library composition plan

Wait for independently accepted Arc02 public enforcement. The
producer/schema/read development history is prepared at
`5b91fce203670215b62160616c941a14ac82ca24` /
`516c4dd0779529b5910af4283acd67858a53a952`, branching from
accepted Arc01 `ee3ee6e4`. Its last published accepted producer/
schema checkpoint is `5af89fb9`; preserve that ancestry and the
pre-composition read proof. The main task branch will publish the
exact independently accepted public authority checkpoint first.

After a fresh GitHub release/task ref check, create a new
composition branch at the prepared producer tip in its existing
clean worktree (or an isolated checkout if simultaneously needed).
Rebase only this new local branch onto the exact accepted public
source tip, using `ee3ee6e4` as the common starting point.
Do not rewrite either published task branch or make a merge commit.
Check changed-path sets and byte equality of all producer/read
tracked paths against its frozen original, and verify accepted
compiler paths remain identical. If release branch moves, first
reconcile current release ancestry by linear rebase/independent
verification before proceeding.

Build exact composed source and use that immutable actual compiler/
public package, not the prior ee3 executable, to stage fs with
explicit true source identity and platform. Run the entire actual
producer/schema and optional read tests, including both frozen
sync/default/explicit async negative sites, native checked/stripped
and public strict diagnostics, no emitted failed output, normal
module/async and sync host results, publisher-style relocated
consumers and the literal bounded-permission source example.
No-library output control and actual size evidence remain required.
Run committed canonical, cold package and size, and independent
exact source review. Only then accept RF rows and fast-forward
the main task branch to this composed source and push normally.
S04 write uses the accepted composed branch. Published release
integration and registry publication remain separately scoped.

Prepared local `codex/named-options-fs-compose` at unchanged
read handoff pin 5b91fce2 in .worktrees/named-options-fs-producer
after fresh release check. Original producer branch remains at
its historical tip; rebase waits for actual public correction
acceptance.

After independent public correction acceptance, pushed compiler
task `ff3617b8`; local composition-branch preparation advanced
to `32d032ae` with explicit compiler provenance in companion
and schema harnesses (actual prior replay passed). Fresh GitHub
release/task ancestry check passed. Rebased seven local commits
onto `ff3617b8` without conflict, preserving published branches.
Exact composed source `52172fdf65165026982496114717f4fe12dfa73d`
/ `e99c644b0a186e6317ea9a23a0e813108a7af1a4`. No overlapping
changed paths; compared all 53 producer/read/tool paths to
32d032ae and 68 compiler paths to ff3617b8 byte-for-byte,
changed path set invariant, diff whitespace and clean status.
CC has composed source/build lease; independent review remains.
