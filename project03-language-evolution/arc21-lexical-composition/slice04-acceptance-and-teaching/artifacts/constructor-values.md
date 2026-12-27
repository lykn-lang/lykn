# Source review 2 · Constructors as functions

On 2026-12-27 Duncan adopted this general Lykn design principle.

> Every constructor with fields is a first-class function whose signature
> is derived from its ADT declaration.

The field types in declaration order determine the argument types. The
result is the declaring owner with its applicable type arguments. Use
that evidence for checked callbacks, stored references and direct calls.
For example, the application's InvalidRetries takes one RetryError and
returns ConfigError. MissingField takes a string instead. InvalidType
takes two strings. Only InvalidRetries fits the retry adapter.

The rule applies independently of spelling or the presence of runtime
assertions. An incompatible checked argument should fail before emission.
This is a design decision. [D-2612-TCRF and the related proof work](compiler-intake.md)
remain open. The rule does not decide how to infer an ambiguous generic
instance, or whether a zero-field case should be callable.

## Zero-field cases under discussion

The [probe packet](constructor-values.tar.gz) records the current
behaviour on the compiler at release/0.6.x 87359a59, using the matching
binary from lang/.worktrees/p21-a02-composition on codex/p21-a02-composition
at 2ee2cd78. The [adapter review](../../../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/adapter-review.md)
identifies the previous decision. Use the existing
[observer protocol](../../../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/typed-boundaries.md)
with the zero-review group.

Native checked and stripped, Public and browser each ran three programs
and refused the fourth during compilation. Option:Some 0 retains zero.
Two references to Option:None typed at number and string share identity
within the evaluated declaration. Calling the singleton is invalid.
An explicit typed function of no arguments can return it. The concrete
Label control observes a function for Text and an object for Missing.

Keep the distinction between a value and a computation returning it
visible in review. No new zero-field decision or compiler change here.
Packet SHA-256
`5d1751649a64e0cfe84c17375ceb0c38d76b690392abdf42e76537d1e4d85de0`.
