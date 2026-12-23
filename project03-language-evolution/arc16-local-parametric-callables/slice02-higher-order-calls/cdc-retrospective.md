# C2 review lessons

## Assess the entire definition

The simplest false positive looked convincing at first. A generic
function saved A, called an arbitrary handler and returned A. A call
with 4 cannot expose a stale object. A caller with an aliased parcel
can. Test both the unused definition and the harmless-looking call,
then make the saved parameter explicitly numeric as a positive control.
Also try the return through a branch. Checking only a final name hid
this problem.

## Keep expression roles apart

A thread step is a call with one argument supplied by its context.
A callback literal in an ordinary untyped binding and a callback used
to establish a generic result have different obligations. Applying
generic callback constraints everywhere broke three existing native
examples. The next interface review should include earlier consumers
that never opt into generic checking.

## Measure changes on frozen inputs

Preview runs against live source usefully exposed mistakes but could
not establish acceptance. Keep each staged build separate, with an
unchanged worktree and an independently identified corpus. Preserve
a failed check even when a later definition of the witness is stronger.
For a cross-cutting change, run the untouched legacy tests at the first
integrated milestone. A new positive suite alone missed ordinary match
and construction regressions.
