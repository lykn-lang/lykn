# D16, prove one native iterator callback primitive

Continue as selected Luna 6 High comparison CC with Sol 6.1 High review.
D15's G1 names capture without storage/binding dataflow. I1/I2 lack evidence
to rank protocol replacement. Neither is accepted. Preserve that report and
correct its route summary and decision list. Receiver/arguments, arity/rest
and generator kind/prototype are already required, not new Operator questions.

Use D15's unused witness budget for one question. Can a native destructuring
assignment deliver an element to a compiler-owned setter that performs nested
getter/default work before next2/close, while the host still owns iteration
and abrupt-completion closing?

Source stays `70db112d` in the assigned contract-predicate-lowering worktree.
Own only `/private/tmp/lykn-s10-candidate-comparison/target/` for this witness.
Preserve D15's original source-target report. Read this brief, current
plan/ledger and relevant assignment writers. Retain valid reads. No tracked
edits, commits, mechanism activation, push, integration or S11.

Actual writers route assignment `(array ...)` through pattern emission.
Public compilePatternCore and native emit_pattern fall back to expression
emission for list-shaped member targets. Use `(get capture :selected)`, not
a colon-shaped binding atom. This construction sketch is untested.

```lisp
(Object:define-property capture "selected"
  (obj :set (fn (:any element)
    (bind parent element:child)
    (kernel:const (object (default leaf (leaf-default))) parent)
    (set! capture:parent parent)
    (set! capture:leaf leaf))))
(kernel:= (array (get capture :selected) (get capture :sibling)) source)
;; Check captured values afterward with a real ordinary typed function.
```

Use the existing root iterator witness's valid, wrong-parent, getter-throw,
close-throw and simultaneous-throw inputs. Compare original native binding
prefix with capture assignment, retaining real getters/defaults and thrown
identities. Any typed guard belongs after close, never inside the setter.
Use no adapter and do not manually drive iteration. Run actual native/public
compilation and runtime with scoped permissions.

This proves only a host callback primitive. It does not establish initialization
of real source bindings, TDZ, live default closures, name inference, hoists or
generator capture. Identify these remaining seams explicitly. Do not call the
sketch a production encoding or select a new admission boundary.

Return the one Lykn fixture, exact commands/exits and short verdict without
expanding the experiment budget. Generator design remains unresolved until
owned storage and binding dataflow are worked. All new helper, orchestration,
JSON and command logic is Lykn. No Python, handwritten JS/Node, Rust research
harness, mocks, dependencies or broader Deno grants.
