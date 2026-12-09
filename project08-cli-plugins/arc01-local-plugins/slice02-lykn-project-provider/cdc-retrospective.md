# CDC retrospective — Slice02

2026-12-08. CDC /root/cdc_arc01, requested gpt-6.1-sol/high. The local source
adapter is accepted atc8251a68 after one correction; nine rows independently
reproduced. Basis: preserved prompts/returns, actual source/tests/docs,
cdc-verification.md's failed and accepted reviews and current gate logs. This
analysis adds no independent acceptance or model-comparison claim.

S01's proposed follow-through produced concrete contrasting witnesses here:
provider alias versus consumer poison, actual broken consumer build, helper
edit followed by invalid/deleted source, lock variants and runtime deny/allow/
deny. Source inspection exposed incremental build output retention, so selected
authored input is checked before allowing an old generated file to run. The
implemented recipe also distinguishes explicit relative paths containing a
colon from URI schemes. These are observed engineering improvements in this
slice, not a controlled demonstration that a prompting change reduced rework.

The green initial suite still missed three issued requirements. Export-key
format checking was delayed until provider inspection despite the static
schema; an unrelated valid provider was listed but never executed; and the
permission negative did not contain the provider-authored request it claimed
to resist. The correction moved the pure predicate to discovery and added the
actual contrasting controls. For S03, ready-before-input and cleanup/PID
observations are specified explicitly so final output or declared context
cannot stand in for live I/O and process termination.

Failed-fixture retention recurred as a handoff omission: S02 did not initially
reuse S01's accepted Option<TempDir> unwind guard. Current correction repairs
future failures without reconstructing earlier deleted trees. This supports
carrying the small concrete resource-ownership pattern in S03's recipe rather
than relying on a general preservation sentence. It does not establish that
guidance was unread or identify a model-level cause.

Two mechanical costs were avoidable. Known isolated-cache network failure was
rediscovered, and an unchanged green gate was repeated merely to capture a
log. The correction used the narrow network route from outset and captured
the original invocation. Literal backslash-n between commit trailers also
required two bounded metadata-only amendments; equal trees preserved gate
applicability and original identities. Static actual-LF -F files plus inspection
of Git's real trailer output worked on the correction. Keep those concrete
rules in S03; do not broaden history rewrites or add general tooling.

Platform preparation first surfaced installed Multipass before establishing
the project's actual Linux route, prompting the Operator's workflow question.
Bounded Make/CI/history review found hosted Ubuntu evidence and no established
available local route. No environment action followed. Future platform intake
should first read the project's actual gate/CI routes, then assess installed
substrates. S03 keeps current-candidate Linux evidence open until separately
authorized; no local-host result substitutes for it.

CDC now owns checking whether S03's readiness-based process controls, fixture
preservation and exact candidate/platform identities hold in practice. Review
that follow-through at S03/Arc01 close. No broader skill mutation, comparative
trial or additional investigation is commissioned by this retrospective.
