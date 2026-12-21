# Iteration20 actual advance readback clarification

After issue, Root clarified the existing scalar observation scope. Bind the
actual server ACK fields accepted, runId, mode, nonce, case, stage and ordinal.
Also preserve actual arrivalCount, globalAttempts and globalArrivals when
present, and actual rejection reason when supplied. Safe own-presence, type and
scalar values preserve malformed or omitted data without serializing a raw ACK
object. The actual frozen server returns these success counters at
trigger-timed-server.lykn:321–323 and named failure reasons on rejected gates.

This adds no request, stimulus, validation relaxation or scope. Existing strict
ACK validation and terminal behavior stay intact. The exact call timestamp is
taken with already-built options and no trace publication between the stamp
and native Fetch. Author and reviewer both received these details before source
freeze. This note supplements the unchanged issued numbered prompt.
