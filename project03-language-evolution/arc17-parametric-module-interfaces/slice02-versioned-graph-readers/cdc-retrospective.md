# Lessons from the reader review

Fifty-three shared examples agreed even though the implementations
disagreed on four nearby cases. Compare source predicates as well as
outcomes. Test both directions of reserved roles and include unknown
future versions. A test for v1 versus v2 alone missed v3. Keep
non-generated explicit export names and legacy lift as positive controls.

Treat the exact reviewed source as immutable. The first CDC scratch
copy was reconciled against the committed candidate after correction
work began. A coordinator staging attempt captured an intermediate
native file while the contributor added a legacy regression control
and consolidated name conversion. The post-build pin check stopped
that attempt. Wait for an explicit freeze before capturing the next
manifest. Preserve the interrupted run alongside the completed one.

The consumer will need better diagnostics than an internal reader
exception. Retain the importing module, specifier and declaration path
at the adapter so a user knows which dependency to rebuild. Exercise
the actual selection failure before producer effects in S03 and S04.
