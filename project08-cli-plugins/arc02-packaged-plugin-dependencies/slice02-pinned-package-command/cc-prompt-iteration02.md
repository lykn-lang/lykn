# S02 correction02 — terminal cleanup and validation-before-publication

Second candidate correction, count2/5. Input is clean committed
d4ff15766c6093709eb9a5ada28668f051995891. Same approved models/Autonomous
endpoint and original source allowlist. Source/index passes from CDC back to
CC on explicit issue; CDC retains planning. Preserve every prior issued prompt,
followup and original log. No publication/push/CI authority or registry success.

The actual d4 canonical gate passed0, including release/lint/format, native
tests, JS1578/67 and docs482. That is meaningful attested evidence, but source
review still finds contract defects. CDC independently read the relevant
committed paths; the same approved fresh reviewer confirmed these three source
issues without edits/tests/network. Green tests do not waive them.

## C1 — join all terminal workers and propagate inner input errors

registry.rs308–315, normal child-exit branch: stdout join uses ? before stderr
join, so a late stdout failure can return while dropping stderr's JoinHandle.
The input join result is Result<io::Result<()>,_>; is_err tests only panic and
discards Ok(Err(write/flush failure)) when the notification loses the exit race.

Collect every worker join outcome before propagating any error. Inspect both
levels of input completion, preserve correct infrastructure/operation classes,
and retain bounded diagnostics. No detached worker or false success on a late
read/write/cap error. Keep the existing kill/reap and foreground boundary.

Add deterministic late-terminal-failure/join-completion and stdin-inner-error
oracles; current cap/write/deadline tests do not prove those branches. Include
a read-error notification case, with the owned child reaped and workers joined.
Use small private test seams/controlled workers if needed, not probabilistic
timing stress or a production backend override. Preserve existing positives.

## C2 — restore required transaction order without losing alias dedup

package.rs398–434 publishes GenerationWork before validate_descriptor and
prepare_graph, including before later aliases validate. This contradicts the
binding shared contract and original recipe. No necessary reason was found:
GenerationWork already shares a staged path/metadata; graph preparation accepts
that files root, runtime regenerates its map from final root, and actual native
relocation controls showed no local absolute entry paths in opaque Deno locks.

Keep unique verified stages until ALL selected descriptor/code/assets/graphs
succeed, recheck source/prior lock, then publish each unique generation once
and finally perform the sole atomic tool-lock commit. Keep per-alias locks,
same-pin unions, integrity conflicts, frozen missing-byte restoration and
unchanged-lock behavior. Do not rewrite/normalize Deno's opaque lock internals.
The allowance for safe unselected generations after a later commit failure
does not permit publication before the selected checks.

Test a cold multi-alias transaction where a later descriptor/entry/graph fails:
no new final generation or lock may be selected/published before validation.
Retain successful cold dedup, prior-byte/actual-command recovery and relative
alias graph execution AFTER final rename. If an actual native constraint blocks
this recipe, return the exact evidence before changing the public contract.

## C3 — truthful diagnostic source and foreground documentation

Root independently reviewed provider README. Its ordinary lykn run inspect
recipe does not receive a five-field plugin context from cmd_run/exec_deno;
those environment values are inherited and can be absent. Teach the raw source
behavior separately from actual registered dispatch context/actual LYKN.
Do not fabricate context or change ordinary source-run behavior to match prose.

The watch handler calls Deno.exit0, but foreground Ctrl-C also reaches the host;
accepted Arc01 persistent-shell evidence was cleanup plus outer status130.
Distinguish provider handler intent from wrapper/shell outcome; do not promise
command status0 without actual proof. Preserve accepted inherited foreground
lifecycle, no new signal supervisor or arbitrary descendant/PID recovery.

## Return and gates

Self-review complete diff, meaningful focused tests and fmt/Clippy first. Commit
exact allowed paths/static real-LF contiguous trailers, send SHA immediately,
then one originally captured unchanged canonical make check through the known
narrow network route and committed-HEAD citations. Keep old failures, current
green d4 log and exact population scopes. Do not attach old104/216 observations
to an exact candidate without proof or call E0603 release-only; uncertainty is
already recorded. Passing captured tests do not erase the publisher slow-types
warning or docs exclusions/optional external-body limits.

All nine S02 rows remain open; no registry/platform acceptance or S03 source
issue. Request the serial four-file planning evidence window after the next
stable candidate/full result; CDC independently reproduces and accepts.
