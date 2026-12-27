# Source review 1 · Who chooses the error type?

Duncan adopted this principle for Lykn library design on 2026-12-27.

> Parameterise over the things that belong to the caller. Make concrete
> the things that belong to the domain.

The application owns the retry count, its permitted range and the
meaning of an invalid setting. Keep both RetryError and ConfigError
concrete. A reusable configuration reader owns field paths and leaves
the reason in InvalidValue to its caller. One caller uses a numeric
code, another a message. Within a single chain the error type stays
fixed. No new type constraints or compiler changes were requested.

Local revisions after the [initial handback](project11-handoff.md):

- Language task codex/p21-a02-composition in lang/.worktrees/p21-a02-composition
  at 2ee2cd78. The application in applied-constructor-callback.lykn uses
  concrete local result types, a direct constructor and a value thread.
  The reusable example in applied-result-composition.lykn uses a bounds
  checker as the caller. Both are in examples/surface. Guide 06 and the
  repository skill carry the distinction.
- Book task codex/p21-a02-book in .worktrees/p21-a02-book at c2677f5.
  Chapter 13, 5b, shows both settings and a complete library pipeline.
  The original independent verification applies to the prior texts.

## Next question · checked constructor callbacks

Keep D-2612-TCRF and D-2612-LBDG in the [compiler intake](../../../../project03-language-evolution/arc21-lexical-composition/slice04-acceptance-and-teaching/artifacts/compiler-intake.md)
open. The concrete example's broad :function guard admits both
InvalidRetries and MissingField. With MissingField, a zero input
succeeds. With twelve, checked execution rejects the object in the
string path. Stripped execution constructs a malformed MissingField.
The exact callback annotation in the test rejects even the good
example before it can check the call. Native reports missing argument
evidence in the body. Public and browser reject the parameter syntax.
This does not yet demonstrate usable exact constructor checking.
No decision on inference, checked callbacks or general approval of
these slices is recorded.

## Lead replay

[Packet](adapter-review.tar.gz) SHA-256
`b25656ecf0e784f48a8304863d29ec9212fb9dd01855a3838157e6285613d6d2`.
Use design-book-final and design-source for the final examples,
design-review02 for mismatched reason and ordinary payload refusals,
and design-question for the three callback trials. Inputs, outputs,
observations, draft formatting failure and final gate logs are retained.
Use the [observer protocol](typed-boundaries.md) with these group names.

Compiler 87359a59 executed all six independent Book fences and six
source examples on native, stripped, Public and browser routes.
The compiler-project Book gate passed 559/559. HTML, EPUB and ZIP
checks passed. Language documentation passed 504/504, Guide 06 42/42
and the staged skill 13/13 in its own directory. Both changed Lykn
files passed formatting after formatting the drafts. The committed
citation check passed. These are focused teaching checks. The full
compiler suite, standalone Book gate and hosted CI were not repeated
for these local documentation changes.
