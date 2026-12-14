# Formatter layout checkpoint retrospective

The work covered native source preservation, compact layout and the
configurable 88-display-column default for #10. Evidence covers exact
source commits, the fresh GitHub release tip and the separate real CLI
runs by the Luna/high reviewer and Sol/high coordinator.

The frozen 17 were an effective check for changing the author's layout.
They passed at the default width even when a closing delimiter exceeded
the budget on a newly formatted form. The independently constructed
small controls exposed that defect and the incorrect continuation
column. The real 60-column replay exposed another class of failure in
goal planning after the full repository gate passed. The first output
moved again on a second pass. The resulting narrow-corpus test carries
that evidence forward alongside the unchanged default-byte test.

A parallel release change moved the ordinary `fmt` entry point from
the original task base to the native command host. Reviewing only the
task SHA would have missed the route actually shipped. Fetching and
building the current release established the remaining issue with a
real function body and made the extra transport explicit. For format
work on release branches with parallel contributors, check the
published command route when starting and repeat that check when
preparing integration. Compare physical line width, local structure
and second-pass bytes directly on representative and real source.
