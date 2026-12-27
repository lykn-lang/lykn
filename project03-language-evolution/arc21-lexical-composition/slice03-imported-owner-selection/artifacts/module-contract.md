# Evidence for imported composition

[Plan](../slice-plan.md) · [Local contract](../../slice02-local-owner-selection/artifacts/local-contract.md) · [Consumer trial](../../../../project21-functional-composition/arc02-generalised-composition/slice03-imported-composition/artifacts/module-trial.md)

## Author and consumer

```lykn
(type (Option T)
  :constructors ((Some :T value) None)
  :implements ((>>= and-then)))

(func (and-then A B)
  :args ((:Option :A) option (:function (:A) (:Option :B)) next)
  :returns (:Option :B)
  :body
  (match option
    ((Option:Some value) (next value))
    (Option:None Option:None)))

(exports (type Option) and-then)
```

The defining module states the relationship and exports both names.
The consumer opts into the operators and imports the two ordinary
bindings. The implementation can have any valid local alias.

```lykn
(import "@lykn/fp" (>>= >=>))
(import "./option.js" (Option (alias and-then attach)))
```

A checked call on an Option selects the function imported as attach.
A saved composition captures that same binding. Selection depends on
the checked owner of the input or first result. The signature fixes
the payload slot. All other slots must agree. The two stages are
evaluated once in source order. Invocation of the continuation follows
the implementation provided by the library.

## Why source matters

An equally typed implementation could discard every success. Type
checking can establish that it is callable without establishing that
the owner chose it. Use a fresh checked build of the defining source
to establish that second fact. Follow the owner and callable through
named exports to their original module and declaration identities.
Repeated paths to one identity agree. Two installations of identical
source have distinct identities.

Keep this association within the compiler. The existing interface
describes owners and signatures. Supplying an interface, copying a
product or naming a function and-then cannot confer the additional
authority. Verify the actual product and its inputs before selecting
an operation. No registry or runtime package resolution is required.
A user-chosen ordinary import still has normal JavaScript module cost.
Erasing a lexical operator import does not promise to remove an
explicitly imported library or its initialization.

Native consumers use a resolved source manifest. The Public and
browser consumers in this trial use the opt-in modules entry with
issued products. No default browser module loader, new package, wire
format or implicit import is proposed.

## Scope of the checked evidence

Keep the existing profile for a separate helper that imports an owner.
A defining module may contain direct generic functions including a
private helper. Export a type with its type marker and a callable with
its ordinary name. Use the checked generic body and the signature
together. An opaque result, a wrong branch, a missing owner or a
nonmatching fixed argument cannot prove the mapping.

Native hosts may supply several independently built source graphs.
Compare all overlapping units, including source, options and edges.
Even exact output bytes can hide disagreement over the mapping. Require
a reachable graph, retain the detached-module error, and compare actual
native declarations. Public products expose JavaScript and interface
data. They have no declaration field.

An explicit typed input can establish a generic first stage. In the
absence of that annotation, a known unary second stage can establish
what it must produce. For ordinary forward composition that is the
second input itself. For contextual composition, replace the payload
in the second result with the second input and keep the remaining
slots fixed. Use static evidence only. When the first stage is already
proved, use it to specialise the second before demanding additional
evidence. This preserves the generic pair in the consumer protocol.
