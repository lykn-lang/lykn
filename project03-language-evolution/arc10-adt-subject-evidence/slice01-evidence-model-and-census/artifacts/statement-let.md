# D-2612-QLTM · A complete match can silently choose the wrong arm

2026-12-19. Reproduced against Lykn lang release/0.6.x
`746202caef35ea18e27a3a20d7bff6b9fd4a3076`. This predates Arc10.
The independent reviewer found an unbound payload in a shadowing probe.
The arbiter removed shadowing and replaced arm bodies with distinct constants.
The reviewer separately reproduced the silent result. No candidate compiler
or test observer was used to establish this defect.

## Smallest decisive comparison

[Run this input](controls/active-choice.lykn). A statement-position surface
`let` selects Beta. Both cases appear exactly once. There is no guard.

```lisp
(type Choice (Alpha :number value) (Beta :number value))
(bind first (Choice:Alpha 17))
(let (picked (Choice:Beta 29))
  (console:log (match picked
    ((Choice:Alpha a) "alpha")
    ((Choice:Beta b) "beta"))))
```

The first binding is deliberately unused. It keeps the namespace active
outside the statement. Native compilation warns about that binding. The
generated code constructs Beta, then tests only that the target is a
non-null object after evaluating Choice. Both arms have the same effective
condition. The first wins. This is observable even with a complete match.

| Input | Native checked and stripped | Strict Public |
| --- | --- | --- |
| [Complete, constant arms](controls/active-choice.lykn) | alpha, exit 0 | beta, exit 0 |
| [Alpha then wildcard](controls/active-fallback.lykn) | alpha, exit 0 | fallback, exit 0 |
| [Only scoped use, complete](controls/scoped-choice.lykn) | ReferenceError, Choice undefined | beta |
| [Only scoped use, wildcard](controls/scoped-fallback.lykn) | ReferenceError, Choice undefined | fallback |
| [Complete with payload](controls/let-emission-keepalive-complete.lykn) | ReferenceError, n undefined | 29 |
| [Fallback with payload](controls/let-emission-fallback.lykn) | ReferenceError, n undefined | 99 |
| [Shadowing, genuinely partial](controls/shadow-value.lykn) | ReferenceError, n undefined | unmatched-pattern error |
| [Expression let](controls/let-emission-expression.lykn) and [block](controls/let-emission-block.lykn) | 29 | 29 |
| [Sequential namespace alias inside statement let](controls/local-alias-choice.lykn) | ReferenceError, Choice undefined | beta |
| [Function result let](controls/returned-choice.lykn) | beta | beta |

All these observations concern successfully compiled inputs. Without the
outer binding the native output declares legacy functions, then refers to
an undeclared Choice. With it, the native output lacks qualified
owner/tag comparisons and payload capture inside the statement. These are
symptoms. Whether they share an implementation cause requires a source trace.

The release's `analysis/lexical_owners.rs` gives a concrete place to start.
`observe_form` handles top-level bindings via `observe_top_level_bindings`
and delegates other non-function statements to `observe_surface_children`.
The latter has no `SurfaceForm::Let` branch and ends in a catch-all.
Expression let has a separate raw traversal. The match-subject walker
does visit surface let. Check the owner, pattern and lowering locators
together before selecting a repair. Top-level grouped bind has its own
explicit handling and passed the complete control.

## Replay and exit conditions

Use the real release CLI from a locked build. From the controls directory
set `INPUT` to a row and `OUT` to an empty temporary directory. Use Deno
2.9.6. Repeat for both native emissions and compare stdout as well as exit.

```sh
lykn check "$INPUT"
lykn compile "$INPUT" -o "$OUT/checked.js"
deno run --no-config "$OUT/checked.js"
lykn compile --strip-assertions "$INPUT" -o "$OUT/stripped.js"
deno run --no-config "$OUT/stripped.js"
```

For strict Public use the same release's built `packages/lang/mod.js`
with the release `project.json`, default `lykn(source)`, then execute the
unedited result. The strict Public control is a cross-check. Expected
values come directly from the selected constructor and the pattern.

Before S02 validate namespace activation with and without an outside use,
both arm orders, payloads, wildcard, shadowing, scope exit and expression
and block controls. Preserve the existing fallback throw for accepted
partial inputs. Changing which incomplete programs are rejected cannot
repair a complete program that dispatches incorrectly. Keep this repair
and its migration delta separate from the planned coverage change.
