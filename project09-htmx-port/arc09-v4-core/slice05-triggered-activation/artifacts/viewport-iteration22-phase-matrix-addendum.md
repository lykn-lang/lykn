# Iteration 22 phase-matrix clarification

This addendum supplements, and does not rewrite, the frozen source review at
`/private/tmp/s05-iteration22-source-review-crc.md` (SHA-256
`d0e820436207a4fed148562d54df974b26482aed0fb47e43e040e02e1c8c8c9e`).

Two further exact omissions are confirmed in the same bounded request-phase
finding:

- The host's `before-response` record at `trigger-viewport-host.lykn:1007–1012`
  compares saved ctx, request and signal, but does not record or assert
  `ctx.sourceEvent === saved.event`. `verify-phases` at `:769–775` has no
  `sameEvent` predicate for this phase. The prelude records `sameSourceEvent`
  at `trigger-viewport-prelude.lykn:160`, but finalization asserts it only for
  `after-swap` at host `:742`.
- The prelude `after-swap` record checks that the request signal is native and
  un-aborted (`trigger-viewport-prelude.lykn:165–166`), but it does not compare
  the signal reference with the config-time saved signal. `verify-phases` at
  host `:740–756` therefore proves ctx/request/event/raw identity there, but
  not actual signal-reference identity. The saved signal is already available
  from `contextRefs`.

These can be completed in the approved host-only observation/predicate scope:
record and assert the actual original event at before-response; at after-swap,
look up the saved config record by the actual ctx and compare the actual signal
reference. The same host-only matrix should assert the saved resolved target
Element, phase-specific sourceElement identity/rebinding, and configured
FormData native type/empty entry count described in the original review. No
new prelude path, case, stimulus, or phase is needed. No edit or execution was
performed.
