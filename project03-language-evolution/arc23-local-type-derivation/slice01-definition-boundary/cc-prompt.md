# CC assignment · pin local type evidence

Duncan authorised the S01 investigation to guide the next compiler repair.
CDC (Sol 6.1 High) manages CC (Luna 6 High) in Autonomous Mode.
Use the planning branch for evidence. The lead owns all Git writes.
The source baseline is `lang/.worktrees/0.6.x`, release/0.6.x at
`249ab927a73267bea29662f13d9be1403d7aa9cd`. Recheck clean tracked inputs.
Work in your own ignored target scratch. Write only `artifacts/` here.
Do not change source, Book, prior packets or shared builds.

Research tooling must be authored in Lykn only, including helpers, scripts,
orchestration, validators, evidence processing, JSON and command construction.
No Python execution is permitted. No parity exception. No Ruby, Fennel,
handwritten JavaScript, Node or substitute scripting. Shell and native CLI
are for direct invocation and simple filesystem lifecycle only.

## Required reading before execution

1. Required-full, planning `AGENTS.md`, this prompt, [slice plan](slice-plan.md)
   and [ledger](ledger.md) on the issued planning commit. Confirm role,
   inputs, limits, output paths and exclusions to CDC before the run.
2. Required-full, [parent plan](../arc-plan.md), [source decisions](../../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/source-review.md),
   [local evidence](../../arc21-lexical-composition/slice04-acceptance-and-teaching/artifacts/local-type-evidence.md),
   [compiler intake](../../arc21-lexical-composition/slice04-acceptance-and-teaching/artifacts/compiler-intake.md) and
   [named reader](../../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/named-reader.md) for the definition boundary.
3. Required-section, [original protocol](../../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/typed-boundaries.md)
   from “For a live replay” through the observer invocation. Inspect the
   complete observer source, all ten fixtures and their historical records
   described below. Inspect the native selection failure in
   `crates/lykn-lang/src/emitter/forms.rs` around 8508 and trace the
   checked input to the corresponding native and Public paths. Name actual
   file and symbol evidence for recommendations. Avoid guessing root causes.

## Required data and procedure

Use planning c47fea8f as the historical source. Extract the three packets
separately and retain their observed group records apart from fresh output.
The following paths are under `data/<group>/inputs/`.

| Packet | Group | Files |
| --- | --- | --- |
| [causes](../../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/causes.tar.gz) | untyped | compact.lykn, annotated.lykn |
| [named reader](../../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/named-reader.tar.gz) | named-review09final | comparison.lykn, fence-6.lykn |
| same | named-review09g | named.lykn |
| [lookup](../../arc21-lexical-composition/slice04-acceptance-and-teaching/artifacts/lookup-context.tar.gz) | inference-review02 | isolated.lykn, bare.lykn, typed.lykn, conflict.lykn, inline.lykn |

SHA-256 in packet order, followed by the [observer config](artifacts/observer-config.tar.gz)
on the issued commit.

```text
7c819e08a1b88a9ba2575a6333022c0712ccddede5f2db201581f65e85a73155
8fd3ffa4c2cd1334bca5f7fac3d8311b83974086432b62744e5cf6120f724e97
a5326ea42b51583bf8fbcba55198cca2bf5cfe7a1141ce13e7750efeebbe35c1
2a2a38481bfc1db80b64d2cd7402faa1b2839783f4bb58ff4c1c1ec89a180e35
```

Copy release `bin/lykn` as `candidate-lykn` and fresh
`target/lykn/build` as `build`. Expect the
[release binary](../../arc21-lexical-composition/release-249ab927.md)
digest. Use the config archive and compile `observe.lykn` from causes
with the candidate. Stage the named files in fresh groups with empty
outputs. For each of the four groups run the documented command, e.g.

```sh
deno run --config project.json --cached-only --allow-read=. --allow-write=data --allow-run=./candidate-lykn,deno observe.js untyped
```

Keep complete raw observation JSON, emitted outputs, input digests,
commands, versions, failures and exits in a small packet excluding
binaries and the built package tree. The observer checks once per source
and repeats that result in four records. Count it once. Inspect each
check, emission, attempted run and stdout or first relevant diagnostic.
Distinguish a rejection from execution. Verify the annotated zero,
retry trace, None result, actual conflicting slots, alias with and
without a use, and the inline false write report. A None result alone
cannot establish callback counts. A successful process
does not on its own establish a correct answer.

## Handoff

Return `artifacts/definition-contract.md`, a replay packet and the proposed
disposition per row. Specify the required outcome for each case separately
from what happened. Flag limitations that a future test must address.
CDC must rebuild the observer and fixture staging independently, compare
the 40 outcomes and the ten checks, and inspect diagnostic and runtime
semantics before recommending acceptance. Preserve the original history.
No ad hoc correction to the observed language. Stop on absent inputs or
unexplained drift and bring evidence to the lead.
