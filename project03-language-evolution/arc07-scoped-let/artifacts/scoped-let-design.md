# Scoped `let` for surface Lykn

## Decision and provenance

The Operator reopened the grouped-local-binding decision on 2026-12-13
while reviewing Project 10. The selected surface is a standalone
`let` with a flat, sequential binding list, existing Lykn destructuring,
and an explicit lexical body. Use one sequential form. Preserve the
existing declaration meanings of `bind`.

[The original dogfood finding](../../../project02-language-toolchain-alignment/arc16-book-0.6.0-edition/design/dogfooding-friction-log.md)
identified both repetition and the need for a local body.
[The pre-book decision record](../../../project02-language-toolchain-alignment/arc16-book-0.6.0-edition/slice01-pre-book-decision-gate/closing-report.md)
considered an expression-scoped form. The [0.6.0 implementation record](../../../project02-language-toolchain-alignment/arc16-book-0.6.0-edition/slice04-language-surface-runway/closing-report.md#grouped-bind)
settled declaration grouping and sequential initializers. That history
stands. Parenthesized pairs under the `bind` head would collide with
existing declaration patterns such as `(bind (array first) values)`.
The separate head gives the local body a single grammar and preserves
those declarations.

## Surface contract

```lykn
(let ((object subtotal tax-rate) invoice
      tax (* subtotal tax-rate)
      total (+ subtotal tax))
  total)
```

- A `let` takes one parenthesized binding list followed by a body. The
  untyped entries are alternating targets and initializers. Use the
  existing atom and destructuring grammar for targets, including
  object aliases, array rest, defaults, nested patterns and discards.
  The first operand is syntax inspected by the surface compiler. It
  uses the existing reader’s list grammar. In surface position its
  first member can be any legal name, including `array` or `object`.
- Evaluate each initializer exactly once, left to right. Resolve it in
  the enclosing environment plus all bindings already introduced in
  this list. Introduce the current target's names only after evaluating
  its initializer. Existing pattern default and discard evaluation
  semantics still apply.
- Evaluate the body in that private lexical region. Its final value
  is the normal result in expression position. In statement position
  the body runs for effects. The bound names are visible to closures
  created inside the region and are unavailable to following sibling
  forms. The bindings are immutable. Use `cell` for intentional
  mutation under the existing rules.
- Inner bindings can shadow any outer name the language allows as a
  binding. Apply existing emitted-identifier and strict-name validation,
  DD-60 lexical dispatch precedence, and the ordinary shadowing lint.
  Legal surface form and macro names can be shadowed under the current
  rules. JavaScript-reserved or otherwise prohibited binding identifiers
  remain errors, including when reached through a destructuring target.
  The lint is style feedback for a legal shadow.
- With an outer `x = 41`, `(let (x (+ x 1)) x)` yields `42` and
  the outer `x` still holds `41`. Initializers and bodies use the
  correct binding identity even when two source names would have the
  same JavaScript spelling. Closure capture uses the binding that was
  visible where the closure was created.
- Keep the usual surface control-flow targets in the supported
  positions. A body or initializer must preserve its source
  function or loop target during lowering. At implementation
  readiness, check the existing `do` completion rules, including
  early `return`, loop `break`/`continue`, and async completion.
  Reuse eligible lowering and test its results on both compilers.

### Immutability of surface bindings

Surface `let` has the same immutable binding guarantee as `bind`. Each
name retains its value or object reference for that binding lifetime.
Array and object contents still have JavaScript reference semantics.
Teach `assoc` and related operations for non-destructive updates, and
`cell` with `swap!` or `reset!` for explicitly changing state. A legal
shadow creates a distinct immutable binding. This property belongs in
the surface reference, binding guides, repository skill and book.

### Detailed spelling and diagnostics

Reuse typed entries of the form `:type name value`
with the same typed-name, untyped-destructuring and discard validation as
grouped `bind`. Accept one or more body expressions and diagnose an
incomplete pair, a missing body, or an invalid target at its source
location. An empty binding list still creates a lexical body region.
Its body has ordinary sequence semantics.

Use the existing grouped `bind` duplicate-name diagnostic within one list.
This covers two declarations
in the same binding list, including repeated leaves of destructuring.
Legal shadowing of enclosing bindings keeps its existing meaning. The
same-list diagnostic carries forward the declaration-group policy for
this slice.

## Kernel boundary and lowering constraints

The current `(kernel:let name value)` emits a JavaScript `let`
declaration with a reassignable name scoped to its surrounding JS lexical block.
It introduces a name into that block and follows JavaScript's
initialization rules. Its operands are the declaration target and
initializer. Preserve the escape, its existing patterns and raw kernel
`.lyk` behavior. The language change is dispatch for bare `let` in
surface source. Check explicit kernel forms and existing kernel
operand positions, including loop declarations, on both compilers.

The design was inspected against the Project 10 source worktree and branch
`codex/project10-surface-examples` at
`d80b3d07fe3ffb8e9a79b4e948b4d3d770e7d576`. The native classifier's
kernel-only table, the parallel public JS table, and the existing
`test/forms/kernel-escape_test.lykn` witness establish the baseline.
The real CLI compiled `(kernel:let count 1)` plus
`(kernel:+= count 1)` to `let count = 1; count += 1;` and the
program printed `2`.

At that same pin, the current `do` plus grouped-`bind` shadowing probe
emitted `const subtotal = subtotal + 1` and failed at runtime in the
JavaScript temporal dead zone. A naive desugaring can reproduce that
failure. Use the lexical binding and hygienic emission facilities where
they fit. The acceptance test is the identity and runtime result,
including the unchanged outer value, rather than an exact private
JavaScript name. Compare the selected source base with the current
release before opening implementation and coordinate with
[Arc 05's binding-identity work](../../arc05-binding-semantics-and-hygienic-emission/arc-plan.md).
The observation is scoped to the recorded probe and source pin.

### Built-in hygienic expansion

The Operator approved built-in macro-style lowering on 2026-12-13.
Surface `let` expands to ordinary immutable bindings in nested lexical
regions. It is available to files with no macro definitions or imports.
The compilers can carry a structured surface node through name resolution
and lower it at their always-run surface stage. User macros that produce
a `let` reach the same lowering after macro expansion.

For each pair, expand and evaluate the initializer in the incoming
region with all earlier pairs visible. Save its value in a hygienic
compiler-created temporary, then enter the next lexical region and
bind the target from that value. Evaluate any pattern defaults in
their existing destructuring positions. The remaining pairs and body
are inside the new region. Compiler-created binding, block and
completion operations retain their identity even where a legal local
shadows a Lykn form such as `bind` or `array`. The JavaScript-reserved name
`do` remains unavailable as a lexical binding.

For `(let (x (+ x 1) y (* x 2)) (+ x y))` the expansion has this
logical shape. The temporary names are schematic.

```text
evaluate x-init = outer x + 1
enter local region
  bind x to x-init
  evaluate y-init = local x * 2
  enter local region
    bind y to y-init
    evaluate local x + y
```

The final expression yields the result in value position. Use the
existing scoped completion machinery for statement, returned and
consumed positions so source transfers target the correct function
or loop. Reuse existing type checks and preserve exactly-once
initializer behavior, including discards. Different physical shapes
are acceptable when they implement these lexical boundaries and the
same evaluation order. Keep the explicit kernel declaration route.


## Teaching policy

| Situation | Default guidance |
| --- | --- |
| One name that belongs to the surrounding scope | Use `bind`. A single temporary needed only inside an expression can use a single-entry `let`. |
| Several related temporary values or a locally destructured input | Use `let`. Keep the computations and the value they produce together. |
| Derived values used only to initialize an exported or shared name | Use a surrounding `bind` for that name and put the derived temporaries in its `let` initializer. |
| Related bindings genuinely needed by separate definitions, exports or module startup | Use module-scope `bind` declarations. Treat a run of related module-scope binds as a near-antipattern. Add a short group-level comment explaining why the wider scope is needed, such as shared use by distinct functions or deliberate module initialization. Independent module declarations need no routine comment merely because they appear in the same file. |
| Mutable state, conditional binding or interleaved work | Keep the existing `cell`/update operations, `if-let`/`when-let` and explicit sequencing where those forms express the actual transition, branch or effects. |
| Existing grouped `bind` | Keep its declaration semantics and compatibility. Prefer `let` in new teaching examples when all those names are local to one computation. |

Module scope here means the scope of the current module. Only an
explicit export exposes a binding to importers. The comment guidance
is an editorial rule, and a dedicated lint would be a separate decision.
Explain accidental shadowing as a readability risk and intentional
shadowing as ordinary lexical behavior.

## Audit and book revision

Inventory all tracked source examples and docs, including surface and
kernel examples, Markdown/HTML fences, README entry points and
`skills/lykn/SKILL.md`. Review prose and source forms. A broad initial
search at the inspection pin surfaced 46 candidate files across
`examples/`, `docs/`, `README.md` and the repo skill. A text hit
is a candidate for review. Actual runs of adjacent bindings have to
be examined in context for exports, closures, early exits, side
effects, and reuse elsewhere. Preserve historical snippets and controls
that deliberately teach declaration, kernel, mutation or compatibility
behavior. Record a concrete reason with retained module-scope cases.

Audit the full Lykn Book source in the separate
`~/lab/cnbb/lykn` repository. Inspection pin
`6fefa869081dfebccfd63add862684916b04ce5a` surfaced 71 candidate
files under `src/` with the same initial search. Rewrite Chapter 4's
binding narrative, its `SUMMARY.md` entries, and affected cross-references.
In particular, replace the framing of **bind: One Form to Rule Them All**
and **Why Not let and var?** with a progression from one surrounding
declaration to a local computation, lexical and module scope,
shadowing, and mutation. Use running examples to illustrate the
outer-name initializer case and a module-level exception. Reconcile
the first-program, surface/kernel, destructuring, conditional binding,
and subsequent examples that refer back to the chapter. A book build
verifies navigation. The book doctest gate with a compiler that
implements `let` verifies the snippets. Keep both outcomes visible.

Project 10 and formatter issue #10 use accepted byte-pinned layouts.
Any exemplar chosen for migration needs a coordinated layout decision
and handoff of its replacement pin. The audit alone leaves those
accepted pins available for comparison.

### Book sidebar at the first introduction of surface let

Use two executable examples with the same name. Surface `let` binds it
immutably inside a body, and `kernel:let` declares a reassignable
JavaScript variable in the surrounding JS block. Show the two
different scopes and how a `cell` expresses intentional mutation
within ordinary surface code. Establish that binding immutability
does not freeze object properties.

Close the sidebar with the design decision in reader-facing terms.
Overloading `bind` for scoped binding would have made its existing
destructuring declarations ambiguous. We chose Lisp's long-standing
name `let` and accepted the spelling collision with JavaScript's
`let` in the kernel. The `kernel:` prefix identifies the JavaScript
declaration in surface code.
