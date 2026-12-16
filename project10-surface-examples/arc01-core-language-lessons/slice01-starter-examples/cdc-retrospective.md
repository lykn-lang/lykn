# Starter examples retrospective

The first three examples moved from independently tested source proposals
to an Operator-approved formatter reference. This retrospective covers the
initial candidate, the approved usage-wrap iteration and the recorded review
and gate results.

The first full check stopped in the scaffold test because macro resolution
treated the managed worktree's URL-encoded directory as a filesystem path.
The same committed tree passed the same gate in a space-free checkout.
Using that checkout for the final check kept the normal gate intact and
preserved the original failure as evidence. Use a space-free local clone
for the full scaffold gate on the next example batch until its path handling
is repaired.

The initial tests also exposed the native BigInt guard and a lint finding on
a colon-method receiver. The examples used supported syntax and actual
runtime checks to keep these findings from becoming compiler dependencies.
A compact command/output receipt and a hand layout paired with the
formatter preview gave the Operator separate evidence for behavior and
readability. Keep that pairing for the next batch. Review any new compiler
findings on their own evidence before changing the arc's scope.
