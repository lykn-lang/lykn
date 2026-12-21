# Independent CDC preflight

2026-12-20. Assigned independent CDC context for Project11 Arc03 S04.
This record covers preflight only. Final integrated design review remains pending.

## Candidate and scope

Inspected `/private/tmp/lykn-arc10-ship.53c52XJP/release` on
`release/0.6.x` at `c2fdff160fb5e300373de03630dc3b5181bb5b9a`.
`git status --short` was empty before and after the checks.
No source edits, implementations, new harnesses, commits or network writes.
All retained outputs are in this CDC scratch directory.

Read the S04 plan, five-row ledger and CC assignment. Read the accepted
S02 syntax, S03 callable and S03a representation decisions. Inspected
Project03 Arc04 qualified contract, S13 trusted initialization plan,
Arc06 plan and LI-01 ledger, Arc10 plan, and Project11 PA/PG ledgers.

## Actual interface boundary

The Arc04 S01 contract specifies the exact v1 graph schema and rejects unknown
fields. It has builtin and resolved ADT field types but no generic binder,
application or callable signature. That is accepted design for LI-01, which
remains open. It is not implemented release metadata.

The release Public entry in `packages/lang/mod.js` accepts `strict` only.
Its `surface-type-context.js` explicitly owns fresh per-expansion local facts.
Native `crates/lykn-lang/src/analysis/local_types.rs` identifies an owner by
an analysis-unit `Arc` plus declaration ID. `AnalyzedUnit` retains the
corresponding forms and private facts. These are useful local capabilities,
not a canonical cross-module graph identity or durable sidecar identity.
A search of real `packages`, `crates` and `test` sources found no
`typeInterfaces` or `runtimeAbi` implementation.

Actual explicit type exports do carry the namespace and versioned v1 token
and case bindings. See `analysis/mod.rs`, `emitter/forms.rs`,
`emitter/dts.rs` and the Public export control. Current fielded values have
writable and configurable payload fields. Tag and hidden owner properties
are fixed. Empty cases and the namespace are frozen. Native declarations
model the exported unique owner token and exact cases.

## Trust and subject evidence

Separate four claims when reviewing the new contract. A runtime owner token
establishes neither producer immutability nor a generic instance. A frozen
outer record establishes no nested payload stability. A declaration file
alone establishes no verified helper body. A private initializer-removal proof
establishes no helper return type.

S13 remains a separate private optimization and host-premise contract. Its
plan binds proof to a complete compiler-owned initializer and expires proof
at plain JSON and kernel-text boundaries. It must not become a generic
interface trust channel by implication.

The current native `producer_fact_for_value` in
`analysis/match_subject.rs` accepts retained binding facts, resolved local
qualified calls and qualified singleton values. It does not establish an
arbitrary imported helper result. Arc10 explicitly leaves that proof with
LI-01 and PG-07. The existing Public controls distinguish full-family
coverage, payload writes, escapes, aliases and direct open-value parameters.
S04 must preserve those distinctions rather than treating a helper's owner
existence or annotation as sufficient evidence.

## Reproduced export control

From the pinned release directory, ran the existing real test unchanged.

```sh
env DENO_DIR=/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/gate-deno PATH="/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/tools:$PATH" deno test --config project.json -A test/forms/public-adt-exports.test.js
```

Exit 0. Nine passed and zero failed. Transcript in
`public-adt-exports.log`. The first control exercises both the maintained
Public and browser compiler entry points. It directly observes exported
case identity, hidden owner equality, writable field payloads and frozen
singletons. The suite also rejects unresolved and imported export owners,
collisions and incorrect export request shapes.

The initial invocation failed before Deno ran because PATH was not quoted
around existing spaces. Corrected the invocation and ran the control above.
The retained log contains the successful actual run.

## Reproduced subject-evidence control

```sh
env DENO_DIR=/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/gate-deno PATH="/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/tools:$PATH" deno test --config project.json -A test/forms/public-adt-subject-evidence.test.js
```

Exit 0. Eight passed and zero failed. Transcript in
`public-adt-subject-evidence.log`. This exercises actual generated programs
and compiler diagnostics through Public and browser entries. It reproduces
family coverage through local aliases and joins, owner retention across
payload writes, conservative loss on escape, scope distinctions, and runtime
unmatched-pattern defense. Its non-strict lane remains separately identified.

Neither control proves a new frozen producer, generic inference, imported
metadata, trusted imported helper results, native runtime parity, package
selection or raw TS compatibility. Those remain future delivery gates.

## Dependency review and preflight verdict

No blocking discovery at preflight. The accepted decisions fit the existing
release when treated as future versioned capabilities.

Keep LI-01's nonparametric imported-owner milestone independently useful.
Require a distinct schema revision for generic metadata, a separate producer
capability for frozen outer cases, and an explicit runtime ABI compatibility
decision. Preserve legacy writable producers and block unsupported package
readers or writers before activation. Raw JS consumers need runtime and
migration evidence because they can bypass package policy.

PA-03/06/07 and PG-03/06/07 still need their own generic and consumer proofs.
The final integration should identify precise Project03 receivers for
metadata, trusted helper results and producer migration, retain applicable
Arc04 and LI obligations, and tie Book claims to delivered behavior.
Do not close delivery gates from the present design controls.
