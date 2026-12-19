---
project: project15-named-options-and-filesystem
arc: arc02-await-context-validation
slice: slice01-native-await-authority
status: closed
version: "1.2"
depends-on: []
---

# Native lexical await authority

Use the actual native check/compile/emit shared prepared Source unit
to diagnose await and for-await-of occurring in lexical regions that
cannot suspend. The [independent preflight](../artifacts/preflight.md)
reproduces nine baseline geometries on both backends and identifies the
historical formal-default negative. Native source checks currently
accept direct and macro-produced await inside ordinary sync functions,
then emit JavaScript that cannot parse. Add a role-aware diagnostic
before emission and before assertion stripping. Top-level ESM and
explicitly async callable bodies remain valid, including async
generators and nested independently asynchronous callbacks. Neither
formal defaults nor sync bodies inherit outer async authority.
Class members, fields, calculated keys, contracts and pattern/default
roles must follow actual supported lexical execution boundaries.

Prepared after the Arc01 surface instance candidate ee3ee6e4, pending
independent acceptance and final Arc01 composition. Same Luna 6 High
CC and Sol 6.1 High CDC. Source work on codex/named-options-fs with
fresh release ancestry verified by root. Public/browser Source parity
is S02 of Arc02. No source implementation starts until activation.

Two source constraints: use the existing resolved-head and lexical
region projections rather than a generic text-head recursive scan;
do not alter valid codegen/completion staging. Existing native raw/lax
CLI modes use shared validation, so disposition those actual routes
explicitly. Low-level raw writer APIs retain their documented
admission boundary.

Arc01 composed acceptance at source
`ee3ee6e42f984605b121e0e45bed2694ef76b463` /
`a81db06b1356f214bf349f5aae9f204943a27069` activates
[cc-prompt.md](cc-prompt.md) after the fresh release ref check.

CC proposed all three rows done after the full gate. Source candidate
`05aeddae4f161a54469449d1d8da30ba30538f0f` /
`7e1a06e5c4d3d2f206186938f3ee7fa9aef4cda6`, all eleven source
hashes verified. See [CC report](artifacts/closing-report.md).
Independent review now holds the exclusive main source/build lease.

Sol verified the full canonical gate but held all three rows for
one substantive executable computed-binding-key projection gap.
The [independent review](cdc-verification.md) preserves exact inputs,
outcomes and the shared traversal assessment. Activate
[correction01](cc-prompt-correction01.md) after reviewer release.
Keep unrelated prior emitter observations in the Project03 backlog.

Correction01 CC proposed all rows done at source
`adfd87475f000697494bf26206e0bfc6a7a2de29` /
`eb8315ebe9ff34444f63568939f99bec8efe6a1d`.
All nineteen correction hashes verified; see
[correction evidence](artifacts/correction01-evidence.md).
Sol has the independent main source review/build lease. Initial
HOLD remains until exact corrected candidate review.

Exact corrected candidate independently accepted and published on
the dedicated source branch. See [closing report](closing-report.md).
