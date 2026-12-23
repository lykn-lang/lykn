# Slice 03 retrospective

The cross-arm failure only became clear once a small recursive list
was tested with a named tail. A write in a failed guard can affect the
next alternative. A call in a body that already won cannot. Keeping
those controls together made the difference testable and avoided
weakening the guard checks to recover the recursive example.

The Book also served as a compiler test. A reader changing an `Ok`
payload now sees why the error slot still has a type. Trying an
indirect `Choice` and both signs of infinity exposed two separate,
older discrepancies. Small comparisons on the promoted compiler kept
these distinct from the new proof rule.

## What worked and what to change

Retaining the failed observations made the changes in the ten
applied-result rows explainable. The original Slice 02 totals alone
could not identify the exact tests after a machine handoff. Keep
inputs, profile selectors, expected outcomes, helper sources and raw
observations together in planning before the next handoff. Verify
from an extracted copy and record the bundle digest separately from
the Git tip. This caught an older ignored browser build in a clean
release checkout.

The [coverage decision](artifacts/closure/README.md) records the
limits of the substitute evidence. Book promotion and any decision
to close Arc14 are separate from this slice.
