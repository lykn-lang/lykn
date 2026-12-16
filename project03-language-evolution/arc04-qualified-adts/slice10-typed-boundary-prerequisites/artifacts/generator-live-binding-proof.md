# D19 named synchronous generator binding proof

CDC and root independently accept this mechanism for the fixed named
synchronous witness. A native inner arrow supplies real parameter bindings and
the separate body-var environment. Its private body accessors are distinct from
escaped defaults. No compiler emitter or Book changed. This is feasibility
evidence, not Source adoption or an S10 row close.

[parallel D19 mechanism-proof assignment](../cc-prompt-iteration19-mechanism-proof.md) and its
[correction](../cc-prompt-iteration19-correction01.md) retain the contract.
Luna 6 High produced the candidate. Sol 6.1 High CDC and root replayed it
separately through real compiler APIs and Deno.

## Exact substrate

Native Source baseline is `release/0.6.x` at
`c12e0da7373079be16b7f06a6cf45687a486242c` in `.worktrees/0.6.x`.
Its sealed executable SHA256 is
`0330f462df5f6cd4a367f386ef3d619158bb2521e019361489291a449571ffe0`.
The actual native and public writers are published task
`a1145d8146f3a79a5ba0bbfbfc4eb5bea55329c4`, tree
`6d19e681a89de2e0aa55812c98be70b533bbc528`.
The exact archive-built native CLI SHA256 is
`4a9f8d51d4ea672ec80c91472bf7db8f17f97097daf02efe1b56924ddec36aff`.
Public replay calls actual `lykn(source)` through the pinned export's import
map. Both run under Deno 2.9.6 with scoped permissions and cached dependencies.

The [published bounded checkpoint](https://github.com/lykn-lang/lykn/blob/52fb5b5b27e90e058914d463081876cf387ae637/project03-language-evolution/arc04-qualified-adts/slice10-typed-boundary-prerequisites/artifacts/generator-formal-delivery.md)
excludes defaults and body-binding conflicts. This proof addresses that gap.
Original public Source with defaults still hits the known outer-selected guard.
Native Source supplies the positive oracle. The manual kernel candidate changes
neither compiler's Source eligibility or behavior.

## Mechanism and observations

The original generator keeps four raw argument slots and length 2. A computed
rest key runs an untyped lexical initializer, then reads literal `length` from
the fresh array. It never reads a missing sentinel. The initializer captures
the parent once and invokes a native arrow with leaf destructuring and the
original defaults. In the conflict variant, actual `var leaf` belongs to that
arrow's body. New body accessors close over its real body binding while the
escaped defaults retain the parameter binding. Guards run only at first entry.

[FunctionDeclarationInstantiation](https://tc39.es/ecma262/2026/multipage/ordinary-and-exotic-objects-behaviours.html#sec-functiondeclarationinstantiation)
steps 28 and 30 explain the call-time parameter initialization and body-var seed.
The pre-resume mutation control makes that timing observable.

| Observation | Reproduced result |
| --- | --- |
| Shared A and B | Escaped writes 40 and 50 yield 41 and 51 on opposite first resumes, also seen by default readers |
| Body-var C | Call seed 11 yields body 12 while the reader sees 60. Later body 22 and reader 80 stay separate |
| Interleaved second resumes | A yields 51, C yields body 22 and reader 80, B yields 80 after escaped write 70, without cross-call leakage |
| Guard identity | Shared escaped string write rejects before body. Separate body seed 5 passes and yields 6 while the reader sees `foreign` |
| Timing and cancellation | Getter/default effects precede returned markers. Parent rejection waits for next. Unopened return runs setup and skips guards/body |
| Tested callable properties | Lengths 2, native iterator prototype equality, body receiver and arguments length, private rest length 0, reader name `readLeaf` and empty writer name |

CDC independently compiled and ran three frozen c12 inputs, six process calls
at exit 0. Its first two complete stdout files match root's frozen files, and
the third confirms the closure names. CC reproduced these baselines separately.
CDC, CC and root each compiled the corrected candidate through native a114 and
public `lykn(source)` and ran both outputs. Each four-call replay exits 0.
Native/public stdout is byte-identical. Static review confirms the inline
scopes, actual body var, distinct accessors and first-entry guard placement.

Final candidate SHA256 is
`ddfad11ec3f3050c0ebab962d9703535255c28f3ccba8694211dc287a639fa65`.
Common stdout SHA256 is
`77cabe5dda7110da74ca3489b94ef049f84e72eb72e13286b2d7e888010cd74f`.
Native generated JS SHA256 is
`eda4f99b55c86cbb14c3aed86c6ffdb62cce1031665c5be8b1420d38fe6829cd`.
Public generated JS SHA256 is
`aee63148d64e715b8bb4ca1034ebb419b3646b9491962769762fffd5d409636a`.

## Limits and reentry

The witness observes the generator body's receiver and argument count.
Defaults explicitly reading host `this` or `arguments` are not directly tested.
Anonymous and async classes, async adoption/settlement, source rest, iterator
crossing, nested defaults, wider TDZ/hoists, direct eval and exotic mutation or
scope remain unproved. Actual typed Source helpers provide guards named
`checkParent` and `checkLeaf`. Their labels differ from original generators.
This proves guard value and timing, not production diagnostic adoption.

Reentry requires reviewed Source ownership and occurrence mapping, eligibility,
default-expression handling, original diagnostics and composed backend gates.
No emitter edit, admission change, S11, integration or publication is authorized
by this proof. Product gates were not rerun on untouched emitter source.

## Durable evidence and review

The [replay archive](generator-live-binding-replay.tar.gz) contains exact Lykn
candidate and actual public driver, three baseline inputs/stdout, both final
stdout files, compile/runtime stderr, import map and the earlier marked trial.
Generated JS and binaries remain in ignored targets. Archive SHA256 is
`3ebf55871a2229bbf5bfbe22e6ee097e34a2b52c867e9b29c41e3b199b40d9a1`.
Extraction reproduced final input/stdout hashes. Root independently compared
the archived candidate, both final outputs and two baseline oracles, five exact
byte matches against its own copies.

Early missing-index, shared-default-accessor and repeated-guard drafts were
returned. The marked named-helper trial passed its leaf observations but did
not retain lexical setup. Correction 01 removed that boundary and the unused
seed field and outer seed copy. Prior input and outputs are retained. A new
public-driver import attempt failed before the established `lykn(source)` driver
was used. Existing unused-binding warnings remain recorded. New research logic
was Lykn, with no Python, handwritten JS or fake substrate.

The decisive review concerned binding ownership, not output copying. Escaped
pre-resume writes and the var seed discriminated shared cells from snapshots.
The narrow successful trace remains distinct from untested Source adoption.
