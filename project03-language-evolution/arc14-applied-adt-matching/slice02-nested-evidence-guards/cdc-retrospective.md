# Slice 02 CDC retrospective

Sol 6.1/high independently reviewed the nested-pattern and guard work
through technical compiler `09e7f233`, Book `92919b4`, and the private
cap-close candidate `36da0b14`. The
[verification record](cdc-verification.md) contains the acceptance evidence.

The first 270-observation review passed before a named opaque guard
exposed a gap in native fallthrough. It wrote an ordinary
`Option<number>` field and returned false. Checked output then threw at
the next arm's numeric use, and stripped output printed the changed
string. The early matrix exercised mutation in a direct guard but
missed the same effect through a named call. The first repair also
rejected the corresponding protected scalar. The final 24-outcome
review exercised both outcomes together and preserved the control for
a writable child of a frozen outer.

Literal-only rows exposed an earlier coverage error. The depth-32 list
witness exposed repeated usefulness queries. With exact query reuse,
the independent final native check completed in about 0.22 seconds.
That timing describes the bounded witness. Deep emission scaling
remains outside the measurement.

The approved change from 98 to 108 KiB addressed the packaging threshold
after technical verification. Both pinned measurements returned the
same bundle size as the historical 98 KiB failure. Stable source and
artifact identities made it possible to retain the earlier proof without
rerunning unrelated checks. The packaged-size audit remains queued.

For the next authorized boundary slice, carry forward the ordinary
opaque-guard rejection, selected-frozen scalar success, and writable
nested child control together. They exercise how proof changes across
the same effect in distinct producer profiles. This follows the Slice
01 practice of preserving exact runtime outcomes and candidate pins.
