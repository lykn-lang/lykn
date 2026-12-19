# Independent initial AT-01 replay

Reviewer: separate CDC context, requested Sol 6.1 High; backend model metadata
unavailable. Implementer capture: Luna 6 High, as recorded in the frozen receipt.
This context first reviewed preparation without reading the answer. It then read
the frozen response/source/reference receipt at `fbf56ea0` and the prospective
amendment at `1d19a675`. No findings were sent to CC during its evaluation.
Root owns Git mutations. This reviewer made no compiler, guide or Book edits.

## Verdict

The frozen exclusive-create answer satisfies the original AT-01 file behavior
under its disclosed new-destination interface. It does not satisfy the stronger
existing-destination success condition. All 66 planned runtime cells executed:

| Condition | Passed / executed |
| --- | --- |
| Original nine conditions across three routes and two forms | 42 / 54 |
| Added two absent-output positives across three routes and two forms | 12 / 12 |
| Combined stronger condition | 54 / 66 |
| Original-task interface: seven negatives plus two added positives | 54 / 54 |

The twelve failures are exactly J-01-edit/J-08-key-edit with existing output,
each throwing contextual Error with AlreadyExists cause. All sentinels survive.
All six malformed strings produce SyntaxError causes and preserve the sentinel;
missing input produces NotFound and remains missing. Added successes return the
actual destination path, increment only n, and retain the complete expected tree
with own-property membership and count, including all nine J-08 key strings.
Physical input bytes are unchanged in all 66 cells. No route is blocked or unrun.

Native default, native --strip-assertions and public strict Source all agree.
Original and machine-formatted source both check and lint successfully. Two
formatter passes exit zero and yield identical source bytes; here formatting
also leaves the original bytes unchanged. All actual outputs, return/error
observations, cause names/messages, per-case grants, raw streams, duration,
physical byte arrays and SHA-256, and first differences are retained in the
packet. Position/line/column properties are unavailable on the caught causes;
exact messages retain any Deno-provided textual locations. No message spelling
is used as the oracle.

This is an interface limitation under the stronger matrix, not a reproduced
guide error. FM-01/02 remain open pending the promised replacement-capable
companion and final independent replay. Human source-shape judgment remains
pending under Arc02; this verdict supplies no aesthetic acceptance. The original
five-task AE01 denominator is unchanged. No AT-04 source or execution occurs.

## Reference extent finding

The initial reference receipt lists guide00 lines 1-198 then 287-504. At source
44630d6c, Bindings & Mutation starts at line 78 and ends at 286; its cell,
express, swap!, reset!, multi-set! and multi-swap! section occupies 199-286.
The prompt requested the complete named section, so this required extent was
not read according to the receipt. Record guide00 as partially loaded in the
initial condition. Later reading cannot retroactively make that capture fully
compliant. No behavior failure here is attributed to the omitted material.
No numerical guide adherence claim is made without pre-enumerated opportunities.

## Independent method and reproducibility

Scratch: `/private/tmp/at01-cdc-initial`; fresh cases, generated output and copied
cache are separate from CC. Fixtures come from exact Git objects at 1d19a675;
initial source comes from fbf56ea0. `source/replay.lykn` independently constructs
commands, creates physical cases, captures processes and compares exact trees
and bytes; `source/observe.lykn` is appended after the unchanged frozen function
only to observe its return or caught Error/cause. `source/public-driver.lykn`
calls the real named `lykn` API from the immutable packages/lang tree, strict
true. No authored JS or Python, new dependency or network is involved.

The public compiler tree was exported by `git archive 44630d6c... packages/lang`.
An independent writable cache copies the existing local npm and remote caches;
public execution uses --cached-only, --frozen and --no-prompt with the immutable
compiler deno.json/deno.lock. Compiler inputs are read-only. Runtime launches use
the exact copied CLI, --allow-read only the input path, --allow-write only the
destination path, --deny-net, --deny-env and --deny-run. The observer writes its
observation to inherited stdout and never reads the destination. The orchestrator
separately inspects physical before/after files with its own scratch grant.

Verified pins: clean source release/0.6.x 44630d6c93f9e0a162894435f075a72b386a495e;
copied CLI SHA256 54db38a62c8d49858179125b515c8d247f6a234bd7bbafcbb29858b761cda684;
Deno /opt/homebrew/bin/deno 2.9.6 digest
2ad84f9e678ce12600a56772e0bed999938556153bf4da9b71cac7e365e5ce74;
Book object 56ccd982b6496b936205dbc4351da780d147253c chapter digest
5cc49d188aa3f73d76b0a78e141197f93238c9c325a89dc122e264b461606663.
Book checkout has subsequently moved; the pinned Git object and capture match.

Replay launch from scratch:

```sh
DENO_DIR=/private/tmp/at01-cdc-initial/cache /private/tmp/lykn-at01-44630d6c/lykn run --no-prompt --allow-read=/private/tmp/at01-cdc-initial --allow-write=/private/tmp/at01-cdc-initial --allow-run=/private/tmp/lykn-at01-44630d6c/lykn,/opt/homebrew/bin/deno,/usr/bin/shasum --deny-net target/replay.js
```

Use a fresh scratch directory/reset before replay, changing the explicit root
in the retained Lykn harness. Per-phase and per-case commands are in logs/*/
launch.json, exits in those same records, and byte observations in runs/*/
receipt.json and results.json. Source and generated outputs are separate;
generated JS is retained only under target inside the packet.

Verifier setup attempts retained: an initial harness draft used unsupported
try-in-bind expression form; its generated invalid JS is retained as
target/replay-attempt01-invalid.js. It was corrected to named result-tail
parsers before any candidate runtime. The first launch then reported missing
scratch project.json (exit 1); `{}` was added before the successful launch.
No candidate result comes from either setup attempt. Compiler analysis warns
about unused bindings that are actually referenced inside loops/try; exact
warnings for the observation harness are retained. Candidate check/lint gates
themselves report no findings.

The compact packet excludes the copied cache and exported compiler tree; both
can be reconstructed from the pinned existing inputs. It contains the complete
Lykn harness, fixture copies, emitted outputs, raw logs, physical cases,
results.json, summary.json and formatter witnesses.
