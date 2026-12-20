# S03 independent release preflight

2026-12-20. CDC context `/root/pt02_cdc`, requested Sol 6.1/high.
Scope: S03 plan, prompt and CA-01–05; accepted S02 Option A/typed-bind
decision; S01 callback/return/mutation witnesses; optional Option/Result API;
Arc10 mutation close and controls; release Guides 05/06 and actual source.
No generic feature, language decision or Book acceptance is claimed here.

## Real substrate

Clean checkout `/private/tmp/lykn-arc10-ship.53c52XJP/release`, HEAD
`c2fdff160fb5e300373de03630dc3b5181bb5b9a`. Actual `bin/lykn` SHA-256:
`7464d75baa588913dc1ee91949fbf0566750aa2f45ee7e61b974b782e72585ab`.
Used Deno 2.9.6 from
`/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/tools/`, the same
directory on PATH, and
`DENO_DIR=/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/gate-deno`.
Public imports resolve via the integrated release's `project.json` and
real built `lang/mod.js`.

Authored only Lykn fixtures and drivers under this `cdc/` home. The main
driver [replay.lykn](replay.lykn) executes 12 inputs; [capture.lykn](capture.lykn)
adds one independent captured-alias input into separate fresh output paths.
Each runs native check, checked compile/run, stripped compile/run, and strict
Public compile/run. Provider `foreign-write` is a genuine Lykn module compiled
separately for each route; its consumer imports the emitted ESM module.
Generated modules run with real Deno `--no-config --cached-only`, with no
added runtime permissions. No mocks, Python, network, new dependencies,
canonical edits or commits. All 13 inputs compile on all routes.

Raw process exits, stdout and stderr are in
[main observations](observations.json) and
[capture observations](capture.json).
[report.lykn](report.lykn) prints a readable summary. Driver compilation
reported unused-binding warnings for loop-used `native` and `run-output`;
the reporter likewise warned for `observations`. Driver execution exits were
zero; individual expected runtime errors remain in the JSON.

## Observations

| Input | Checked native and strict Public | Native stripped | What it establishes |
| --- | --- | --- | --- |
| identity-dynamic | `42 text false null` | same | Existing explicit `:any` is dynamically reusable; it proves no universal identity relationship. |
| bad-uncalled | prints `defined` | same | This uncalled number-to-string mismatch is not rejected by definition checking today. |
| bad-called | return TypeError, expected string/got number | prints 5 | The concrete return annotation is enforced only at the checked execution boundary in this witness. |
| callback-good | prints `n=6` | same | A numeric callback is callable through the broad `:function` parameter. |
| callback-mismatch | anonymous callback argument TypeError, expected string/got number | prints 6 | No compile-time relationship is established by `:function`; the selected callback guard catches this input only when executed. |
| callback-result | enclosing invoke return TypeError, expected number/got string | prints `n=6` | The caller's return guard catches a wrong callback result; the callback parameter annotation did not establish its output type. |
| dynamic-bind | binding count TypeError, expected number/got string | prints `bad` | A concrete annotation on a dynamic expression currently relies on a removable runtime guard. |
| mutation-read | prints `mutated` | same | An immutable alias can mutate the original payload; reading it through a successful owner/case pattern repeats no numeric check. |
| foreign-consumer | `field string`, then `caught TypeError` | `field string`, then `unguarded foreign` | A real imported mutator changes the object. A later active named boundary rechecks the current payload only while guards remain enabled. |
| reconstruct | numeric object becomes Alpha(17); wrong-string object becomes Beta | same | An authored ordinary typeof/NaN decision followed by fresh construction survives assertion stripping. This validates one observed primitive field of record-like input, not arbitrary objects or callbacks. |
| unbranded | prints Beta, then owner TypeError | prints Beta, then 17 | Matching foreign tag/payload shape does not establish the active local nominal owner. |
| captured-alias | prints `captured` | same | A numeric callback can mutate a container through a captured alias even though that container is not its argument. Signature shape alone implies no purity. |

The provider-only `foreign-write` module executes successfully without output
on each route. The thirteen files are real controls of existing behavior,
not a second implementation of proposed generic checking.

Source inspection agrees: `analysis/mod.rs` applies overlap and narrow binding
literal checks; the tested nonliteral wrong return is not abstractly checked.
The emitter supplies concrete runtime guards. Existing declaration tests map
`:function` to TypeScript `Function` and `:any` to `unknown` in
`emitter/dts.rs:990–1010`; that static inspection is not proof of a new generic
declaration or trusted Lykn interface. No declaration build was claimed.

## Reproduction

From this directory, compile `replay.lykn` with the assigned real Lykn to
`target/replay.js`. Run with the assigned real Deno, `--cached-only`,
`--config /private/tmp/lykn-arc10-ship.53c52XJP/release/project.json`,
`--allow-read=probes --allow-write=target`, and `--allow-run=` limited to
that Lykn executable and Deno executable. Pass the Lykn path as the sole
argument. Compile/run `capture.lykn` similarly with write access limited to
`target/capture`. Preserve these observations and use fresh output paths for a
new observation. Helper logic is entirely in the two retained Lykn drivers.

## Preflight outcome

No release observation blocks the accepted S02 syntax decision. It does rule
out claiming that today's broad callable checks already establish rank-1
relationships. The proposed S03 contract must answer the [review risks](risks.md)
before CA rows can close. Draft review, private Book examples, both renders,
receiving compiler scopes and the Operator's callable-language decision remain
pending. This preflight authorizes no work beyond the assigned S03 scope.
