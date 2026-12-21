# S03a independent release preflight

2026-12-20. CDC `/root/imm_cdc`, assigned Sol 6.1/high. Independent of
CC's compatibility research and Arbiter's controls/Book authoring. This is
release-behavior evidence and review risks; it does not close IM-03/04/05 or
approve freezing, variance, purity, compiler work or S04.

## Substrate and population

Clean real release checkout `/private/tmp/lykn-arc10-ship.53c52XJP/release`,
`release/0.6.x` source state
`c2fdff160fb5e300373de03630dc3b5181bb5b9a`. Actual `bin/lykn` SHA-256:
`7464d75baa588913dc1ee91949fbf0566750aa2f45ee7e61b974b782e72585ab`.
Real Deno 2.9.6, V8 15.0.245.2-rusty, TypeScript 6.0.3 from
`/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/tools/`; that
folder on PATH. `DENO_DIR` is
`/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/gate-deno`.
Strict Public `lykn` comes from the real built `lang/mod.js`, resolved via
the release's `project.json` import map. No network, dependencies, production
edits, commits, mocks, fake compiler or alternate implementation. Authored
helper, command and JSON logic is solely [Lykn](replay.lykn).

Read the S03a plan/prompt/5-row ledger, real project AGENTS, accepted S03
callable-decision and S03 retained driver, release Lykn skill and relevant
type guide. Inspected the actual generated native shells, release
`packages/lang/classifier.js:2032–2119` and
`crates/lykn-lang/src/emitter/dts.rs:701–724`. Declaration evidence below is
static source inspection, not a declaration build or installed-package test.

[Raw final observations](observations.json) preserve six source inputs,
24 compilation/check outcomes (6 native checks plus 18 compiler routes),
and 18 execution outcomes, all exit zero. The provider is ordered before
its consumer and genuinely compiled separately for every route. Thus six
files include five observing programs and one provider-only execution.
Expected TypeErrors are caught by the input programs and printed. Warnings:
`LegacyCrate` is unused because this declaration takes the legacy path;
exported mutation helpers lack return annotations; the driver warns about
loop-used `native`/`run-output`. These do not imply lint-clean source.

## Reproduced observations

| Input | Observed on checked native, stripped native and strict Public unless stated | Implication |
| --- | --- | --- |
| [shells](probes/shells.lykn) | Qualified fielded case is unfrozen; payload writable/enumerable/configurable. Qualified tag is enumerable, nonwritable/nonconfigurable; owner brand is nonenumerable, nonwritable/nonconfigurable. Owner namespace and qualified singleton are frozen. Legacy fielded and zero-field values are unfrozen, unbranded, with writable/configurable tags. Both payload writes succeed; qualified tag write returns false, legacy tag write succeeds. | Namespace/singleton immutability is not payload immutability; legacy is a distinct compatibility path. |
| [nested](probes/nested.lykn) | `Object.freeze` returns the same real qualified instance. Shell is frozen; held object and array are not. Captured alias changes count from 4 to string, and array push changes length to 2; primitive snapshot stays 4. Reflect replacement returns false and direct assignment raises TypeError. Fresh constructor plus fresh object makes a distinct replacement with count 10. A frozen Date still changes year to 2020. | Shallow freeze blocks shell writes, preserves aliases and identity, and establishes neither transitive immutability nor effect freedom. Date is a separate foreign-object control, not an ADT. |
| [boundary](probes/boundary.lykn) | Mutation writes `wrong` into number field. Checked native/Public raise TypeError at the later active owner boundary and at a bad constructor. Stripped execution returns `wrong` and constructs a wrong-field case. Frozen field assignment raises TypeError on all routes; valid frozen boundary reads 7. | Existing static checking does not reject these writes. Explicit runtime freezing survives stripping; removed assertions establish no surviving runtime guarantee. |
| [copy](probes/copy.lykn) | Object.assign to an empty object copies tag/count, zero symbols; qualified match chooses foreign fallback. Constructor replacement has distinct identity, retains owner and changes count from 3 to 4 while original stays 3. Object.assign into frozen source raises TypeError. | Ordinary copying does not preserve nominal brand; update/reconstruction must use the real evaluated constructor, not a spread/assign substitute. |
| [provider](probes/foreign-write.lykn) and [consumer](probes/consumer.lykn) | Real imported function replaces current payload with count 2, cannot replace frozen payload (TypeError), and changes nested count inside frozen shell to `foreign`. | Opaque foreign effects remain material even with frozen shells; module boundaries do not make nested aliases safe. |

Source inspection of `public_variant_type` agrees with runtime's present
contract: `tag` and brand are emitted readonly, payload members are not.
Namespace case members are separately readonly at `dts.rs:570–572`.
Changing payload declarations would be a static API compatibility change;
this inspection alone proves neither TypeScript consumer results nor a
packaged declaration surface.

## Risks for decision review

1. Distinguish readonly case slots from deeply immutable values and purity.
   The accepted S03 rule that callable shape implies no purity still applies;
   nested generic mutable references can remain invariant even if an outer
   case shell is frozen. No automatic covariance follows from these controls.
2. Mixed legacy, current qualified and future producers need explicit static
   trust/migration rules. A type spelling or tag cannot prove a producer froze
   its value. Imported mutation and untyped JS consumers need receiving tests.
3. A shallow freeze is an observable breaking change: failed writes and
   reconfiguration, errors in strict ESM, and nonextensibility. Constructor
   reconstruction changes identity. Ordinary copying can lose owner evidence
   and still share nested aliases. No performance or code-size result follows.
4. Deep freezing needs a supported-domain policy for aliases, cycles,
   accessors, proxies, foreign builtins and external identity/ownership.
   The Date control refutes treating Object.freeze as a universal internal-
   state freeze; this study implements no deep-freeze algorithm.
5. Keep runtime and static claims separate. Existing stripped constructors and
   owner annotations permit the demonstrated wrong payload. Proposed generic
   checking, import proof, read-only declarations and enforcement on both
   compiler paths remain receiving-slice tests, not achieved research outputs.

## Reproduction

Run from this directory (or its integrated `artifacts/independent` copy).
The source inputs are the six retained `probes/*.lykn` files. `target/` is
scratch; preserve an earlier observation before rerunning into the same paths.

```sh
export DENO_DIR=/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/gate-deno
export PATH=/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/tools:$PATH
mkdir -p target/checked target/stripped target/public
/private/tmp/lykn-arc10-ship.53c52XJP/release/bin/lykn compile replay.lykn -o target/replay.js
/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/tools/deno run \
  --cached-only \
  --config /private/tmp/lykn-arc10-ship.53c52XJP/release/project.json \
  --allow-read=probes --allow-write=target \
  --allow-run=/private/tmp/lykn-arc10-ship.53c52XJP/release/bin/lykn,/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/tools/deno \
  target/replay.js /private/tmp/lykn-arc10-ship.53c52XJP/release/bin/lykn
```

Driver calls native check plus checked and `--strip-assertions` compile, then
strict Public compile. Generated ESM runs in real Deno with `--no-config
--cached-only` and no runtime permission grants. Results land in
`target/observations.json`; the checked-in observation is this run's copy.

The [initial observations](initial-observations.json) are preserved rather
than overwritten. Two input-authoring errors initially caused runtime exit 1
on all three routes: [initial shells](initial-source/shells.lykn) incorrectly
expected bare `Full` to remain after the same type was used qualified;
[initial nested](initial-source/nested.lykn) mapped `set-utc-full-year` to
`setUtcFullYear`, rather than JS's exact `setUTCFullYear`. Corrected shells
uses a separate genuinely legacy-only declaration; corrected nested uses the
exact foreign method spelling. Those failures are not compiler defects or
successful semantic observations. The other four initial programs succeeded.

Book replay, both renders, compatibility-search review, combined planning
candidate review and closing retrospective await the Arbiter's follow-up pin.
