# Independent Arc14 acceptance review

**HOLD at compiler `5b895dcd23c02cd6c585ded44525483c4b51ed63`.**
The paired Book promotion to `9c769baf` has its separate valid delivery
receipt. The assembled three-slice compiler result does not yet meet PA-03:
strict Public/browser compilation misses an incompatible concrete typed bind
when it is a prefix inside a selected arm's `do`. PA-04's overall composition
gate therefore remains open. No product repair is authorized by this finding.

Reviewer: fresh independent Sol 6.1 High CDC `/root/arc14_gate`, assigned the
arc acceptance gate on December 22, 2026. No compiler or Book implementation,
source edits, commits, pushes, GUI or delegation. Helpers are Lykn; generated
JavaScript is compiler output. Evidence writes are confined to this directory;
working scratch is the assigned task checkout's ignored
`target/a14-publish/cdc-arc`. Deno 2.9.6 executed emitted modules.

## Blocking finding: selected payload typed prefix

[The minimal source](typed-prefix.lykn) needs no nesting, function inference,
mutation, host input, imported evidence, macro or unusual match position:

```lykn
(type (Option T) (Some :T value) None)
(bind (:Option :number) reading (Option:Some 0))
(console:log (match reading
  ((Option:Some grams) (do (bind :string wrong grams) wrong))
  (Option:None "none")))
```

Native `check`, checked compilation and `--strip-assertions` compilation all
reject at the numeric payload with `constructor payload type :number does
not match expected :string`, under ordinary and selected frozen Option.
Neither native emission mode reaches runtime.

Strict Public `lykn`, modular browser `compileLykn`, and the actual classic
browser bundle admit the same source under both producer profiles. Their
emitted modules throw `TypeError: bind 'wrong': expected string, got number`.
The newly assembled nested result witness exposes the same omission with
`(do (bind :string invalid grams) invalid)`, across build/dist and both
producer selections. A generated runtime assertion does not discharge the
arc's promised static incompatible-use check.

The API observations are **checked Public output**, executed in Deno. The
public option normalizer accepts `strict`, `adtProducerProfile` and
`adtProducerOwner`; these routes do not expose the CLI's stripped-emission
mode. This review does not claim a Public stripped bypass or that the observed
Public runtime check disappears. It does establish native/strict-Public
static-checking divergence. No interactive browser observation is claimed.

Discriminating controls:

- Put the same wrong typed bind directly in the arm tail: all ten native/
  Public/browser route/profile observations reject; classic rejects twice.
- Change the prefix annotation to `:number`: all ten observations admit,
  all eight emitting observations print `0`; classic prints `0` twice.
- The minimal wrong prefix has six native rejections and four Public/browser
  admissions followed by expected TypeErrors; classic adds two admissions
  and TypeErrors. These are repeated configurations, not distinct defects.

The source explains the difference. At immutable revision `5b895dcd`,
`packages/lang/expander-core.js:3858` checks a primitive typed bind when
`inferExpression` visits it. The `do` prefix loop at lines 3915–3936 infers
only the special unannotated three-form bind. Its other prefixes take
`invalidateAfterArgument` without checking this concrete typed use. The
surrounding applied-match traversal does check ordinary arm-prefix binds,
which does not reach the bind hidden in this `do` prefix.

This is inside the stated local envelope: Arc14's selected-payload contract
names concrete typed `bind` sinks, requires static rejection in both build
modes, and requires native/Public/browser implementation. The recorded
guarded-formal, generic call-result, imported-evidence and conditional-pattern
limits do not exclude this source. Parent CDC independently agreed that this
blocks PA-03. It must not become a silently widened proof limit at closure.

## Fresh composition evidence

The new positive starts with one captured host property, validates type and
exclusion of NaN, reconstructs `Option<number>`, constructs an expected
`Result<Option<number>,string>` through a match, aliases that result, then
opens its nested pattern into a typed numeric consumer. It subsequently
mutates the original host, demonstrates the old host alias, and distinguishes
an authentic result from a shallow copied tag using an explicit fallback.
Its exact stdout is `0 g\nlater\nauthentic fallback\n`. String and NaN
variants print `no measurement` instead of `0 g`.

The independent 11-source packet also checks incompatible Result payload,
missing `Result:Ok Option:None`, rereading the unvalidated host slot, failed
mutating guards, current dynamic reads, a frozen own scalar, mutable nested
referents and stale applied arguments. Four inputs are exact retained S03
controls; the other seven are newly authored composition/negative variants.

| Fresh execution | Population | Result |
| --- | ---: | --- |
| Build native + strict Public/browser | 110 | 106 expected; four blocking typed-prefix admissions |
| Dist native + strict Public/browser | 110 | Same 106 expected and same four failures |
| Minimal prefix/tail/safe isolations | 30 | Six native wrong-prefix rejections; four Public wrong-prefix admissions; ten wrong-tail rejections; ten safe admissions |
| Classic bundle | 28 | Positive compositions run; both wrong-prefix forms admit and throw; wrong tails reject; safe prefixes run |
| Earlier-write effect isolation | 15 | All reject the applied construction conservatively |

Each 110-row stage includes 59 admissions, 51 rejections, 44 successful actual
executions and four thrown runtime assertions. Eleven successful observations
per stage are check-only. Native observations repeat between stages; classic
is a single separate run. Do not sum these as distinct behaviors. The initial
110-row attempt had 42 oracle mismatches because an earlier write invalidated
the shared precursor; it is retained separately and is not a product-failure
count. [Statistics](stats.log) and all raw records/helpers are retained in
[replay.tar.gz](replay.tar.gz), checked by [SHA256SUMS](SHA256SUMS).

### Effect ordering: a conservative limit, not a second established blocker

The first composition source mutated `host:grams` after reconstruction but
before placing `reading` in Result. Both native modes/check and strict
Public/browser reject the later Result payload for missing admitted applied
evidence. The separate 15-row isolation repeats that outcome under ordinary,
frozen Option and frozen Result selection. Moving only the write after the
typed nested projection permits the positive composition on every route.

That is a loss of proof at an effect boundary, not stale proof being accepted.
The current local contract admits conservative invalidation around effects
and does not promise precise independence for every host property store.
This review therefore establishes **no separate PA-06 blocker** from that
ordering. It also establishes no promise that a reconstructed applied value
remains available to every later concrete sink after unrelated writes. Keep
the rejected input and this limit visible. The fresh reread control rejects;
no annotation or validation retroactively repairs an old alias.

## Identity, retained evidence and six-row walk

Release and task checkout tracked trees were clean at the reviewed compiler.
Release `bin/lykn` SHA-256 is
`9d53769778359a035f2554e0e8c9899ed32a06430e4ef86fd5e3b523a22af1e4`.
Release source, build and staged dist `expander-core.js` are identical at
`8d070710be486a5298087d94edd45b7a649d3eb2bf15d6ca0f83779d2a3c90ae`.
Classic execution uses only the task checkout's pinned bundle
`d6f6e2224ab13c4775c635209088af909a4b37106c6a9acdad70440a3799171e`.
The known stale ignored release `dist/lykn-browser.js` was excluded.

Read all three slice plans and independent verifications, the S03 final
independent retention decision, typed-result receipt, current arc plan and
ledger, and Project03 scope/ledger. All **three** planned slices and **six**
arc claims remain accounted for. Earlier independent evidence is retained
at its original revision/executor, not relabelled as fresh execution here.
S03 independently checks the integrated unchanged compiler, the two intervening
repairs, the named replacement retention corpus and all five match positions.
The historical 31-source S02 packet remains unavailable; behavioral replacement
does not recover that packet's identity or unknown extra cases.

| Arc ledger claim | Independent disposition at this gate |
| --- | --- |
| Entry | Satisfied: promoted L2/Arc10/F1 pins, both producers, approved census and slice entry retained in the accepted child records. |
| PA-03 authentic patterns and typed fields | **HOLD:** qualified ownership/substitution positives and prior controls remain useful, but the reproduced concrete typed-prefix omission violates this row. |
| PA-03 coverage and guards | Satisfied within the recorded scope: missing-inner and mutating/current-read controls reproduced; prior independent full-family, positions, regular recursion and guard limits retained. |
| PA-06 boundary discipline | Satisfied within the supported local envelope: fresh validation/NaN/reread/copy/stale-child controls supplement accepted wrapper/alias/repair evidence; effect precision limit above is explicit. |
| PA-07 erased ABI | Applicable independent ABI evidence retained; coordinator's current 11 compile/nine audit/runtime and TS2540/TS2322 negative consumers inspected. The unchanged compiler ABI mechanisms and current package results support this bounded row. Timing/cost additions remain coordinator-executed, not an independent benchmark. |
| PA-04 composition and teaching | **HOLD overall:** representative cross-slice positives compose and published Book delivery has valid separate evidence; the assembled compiler misses the PA-03 static check. Green package/full-suite/Book totals cannot close that gap. |

The three child slice closes remain their historical accepted verdicts with
their recorded evidence. This arc review identifies a previously uncovered
interaction; it does not rewrite earlier witnesses or infer Project03,
Project11, generic library, broad performance, release-version or publication
acceptance.

## Packet reviewed and re-entry

Inspected current acceptance `publication.md`, `composition/README.md`,
`cost/README.md`, current `compiler.tar.gz` gate logs and `consumers.tar.gz`
ABI logs. The coordinator's full `make check` passes; the pinned Deno 2.7.7
size is 104,049 gzip bytes against 110,592, with existing astring warnings.
The ABI consumers pass the valid use and reject readonly write/unrelated
owner. Book deployment/HTML/EPUB checks and the 16-expectation independent
Book review are attributed to their actual executors. The cost packet
correctly limits identity counts to observable objects and avoids claiming
a timing difference. These receipts remain useful; none tests the omitted
typed-prefix negative.

Re-entry requires a separately authorized planned remediation and fresh
independent review at its exact resulting compiler revision. Required controls
include this minimal prefix, the nested composed prefix, their matching-type
positives, direct-tail negatives, lexical shadowing/arm-local aliases, nested
`do`/prefix traversal, once-only/source-order behavior, and the current guard,
stale-argument and abrupt-result controls. Exercise native check/checked/
stripped and strict build/dist Public, modular browser and pinned classic
routes under both producer selections. Re-run affected composition and normal
required repository/size gates; retain the present failed records. No whole
arc acceptance follows merely from changing this one oracle.

## Final assembly review

Reviewed the coordinator's current `acceptance-review.md`,
`cdc-verification.md`, acceptance repair brief, arc plan/ledger diff,
Project03 plan/ledger diff, receiving-scope update and packaged-size backlog
update. They accurately retain the three child decisions, hold PA-03 and full
PA-04 parity, leave Arc14 active, withhold the L3 handoff, and preserve the
separate successful Book publication. The repair is a proposed re-entry, not
an implementation authorization. No wording correction is required.

The final verdict remains **HOLD**. Entry, bounded coverage/guards, boundary
discipline and erased ABI evidence remain applicable; their preservation does
not close the missed selected-payload static check. No Project03/Project11 or
subsequent-arc acceptance is established. Planning `git diff --check` and this
directory's checksum verification pass. The coordinator owns the final
covering manifest and planning commit.

The archive also preserves a statistics-helper draft that applied a member
suffix after an expression instead of naming the returned array. Its first
stdout printed arrays rather than counts and was not saved to a standalone
log. The corrected named-array helper produces `stats.log`. This was a
reviewer-helper error and does not change any compiled fixture or raw outcome.
