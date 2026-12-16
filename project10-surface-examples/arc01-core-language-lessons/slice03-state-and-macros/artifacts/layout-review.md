# State and macros layout review

Candidate `80fe82097e211a8db8aefca6ca54f0c012f8cb84` on
`codex/project10-surface-examples` in the managed
`lykn-project10-surface-examples/lang` worktree. These four sources are
the hand-authored layout proposal. The seven earlier goldens retain
their exact bytes.

| Source in examples/surface/ | Layout for review | Runtime witness |
| --- | --- | --- |
| `closure-objects.lykn` | Group simple method slots compactly. Give longer closure bodies their own indentation. | Original Carp has zero children. The returned parent has one, and the child has the supplied ID. |
| `account-transitions.lykn` | Give each action its own method block. Align the result fields and break the withdrawal guard at the predicates. | Immutable cents snapshots, applied interest, a deposit, a withdrawal and an overdraft rejection. |
| `short-circuit-macro.lykn` | Keep the macro head and parameter list together. Preserve backtick, comma and comma-at syntax. Put each call operand/body form on a readable line. | Exactly five effects in order, with both the second operand and body absent when the first operand is false. |
| `goal-planning.lykn` | Indent the nested success and failure branches and keep each operation's precondition, add and delete fields together. | Already satisfied, an ordered three-action plan, a missing prerequisite, and a genuine two-goal cycle. |

The proposed spelling in the macro example is:

```lykn
(macro when-and (first second (rest body))
  `(if (and ,first ,second) (block ,@body)))
```

The current formatter splits the macro head and rewrites the punctuation
into `quasiquote`, `unquote` and `unquote-splicing` forms. Across the
batch it also removes source comments and often separates keyword/value
pairs that the authored source groups. All four previews were read-only.
The syntax decision for this review is whether the shorthand and existing
hand grouping should be the golden references. Width policy and formatter
changes still belong to #10.

The current compiler emits unused-binding advisories on some values used
through member access and on the helper invoked by the macro. The
teaching files keep the direct forms and the verified behavior.

## Approved golden source

The Operator accepted the four layouts on 2026-12-13 and asked to continue.
The source is frozen for #10 on `codex/project10-surface-examples` at
`80fe82097e211a8db8aefca6ca54f0c012f8cb84`. Acceptance uses the existing
independently reviewed bytes.

| Source path | SHA-256 |
| --- | --- |
| `examples/surface/closure-objects.lykn` | `56653d563feda8f3952e8f9137eb62dc396b96fde245ce13c148ebb07525d56e` |
| `examples/surface/account-transitions.lykn` | `66048b618a7b2be094d6e6655fb70d220bdeda0ea45d6a693dd19e6bb98bb92d` |
| `examples/surface/short-circuit-macro.lykn` | `5186e9fc249c672879edf406dc5e5927f81ffb06811d5517aee5746b88e305e1` |
| `examples/surface/goal-planning.lykn` | `d55b98c15cfe3a4db09b2454dbc931b29193cf8ec019150fcb59273321d7b73a` |

The eleven approved core files are present at this revision.
