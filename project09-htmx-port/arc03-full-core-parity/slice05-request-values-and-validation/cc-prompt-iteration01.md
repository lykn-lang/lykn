# A author clarification: exact filter aliasing

This is a source-grounded correction to the initial author's overbroad phrase
'distinct filtered FormData', before any frozen A behavior trial. Initial
cc-prompt.md remains preserved. No behavioral corrective return has occurred;
this numbered directive does not reset or enlarge the five-return cap.

Pinned filterValues (upstream3772–3800) returns the SAME input for missing/*,
mutates and returns that SAME input for not-list, and allocates only for none
and explicit allow-list. requestConfig.unfilteredFormData remains allFormData,
the actual input passed to filtering. Therefore not-list removal is observable
through that reference too. parameters and unfilteredParameters are distinct
new proxy objects even when the underlying FormData aliases. Preserve exact
source effects rather than cloning defensively. Observe actual FormData
identity, proxy inequality and filtered/unfiltered reads in native configRequest
for each branch. Root identified this source nuance; CDC accepts the correction.

All initial source/record ownership, safety and real gates apply unchanged.
Research/helper/JSON/orchestration logic is Lykn only. No Python execution or
temporary exception; no handwritten JS/Node/Ruby, mock/fake substrate, exploit,
vulnerability reproduction or offensive tests. Ordinary local values only.
Explicit source/commit allowlist and both contiguous trailers remain required.
Proceed A under this clarification; no other product or API scope is added.
