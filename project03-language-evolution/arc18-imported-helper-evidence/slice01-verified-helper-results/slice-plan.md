---
project: project03-language-evolution
arc: arc18-imported-helper-evidence
slice: slice01-verified-helper-results
status: complete
version: "1.0"
planned-release: null
---

# From a checked definition to a checked call

Follow the [assignment](../arc-plan.md), [ledger](ledger.md) and
[implementation brief](cc-prompt.md). Start with a helper returning
a previously built Receipt<T>. Distinguish a proof attached to a
resolved function from a callable interface. Keep the proof private
to an exact verified closure. Admit only bodies for which all normal
exits can be proved and parameters for which calls can be checked.
Fail closed for unsupported typed producers. Keep ordinary JS interop
available through the ordinary route. No implicit trust from emitted
declarations or removable checks. Keep existing language syntax.

Use the smallest supported grammar that demonstrates both outcomes,
a nontrivial branch and a parametric call. Independent tests cover
changed code, erased checks, wrong calls, owner changes and ambient
shadowing. S02 retains the integrated lesson and release checks.

See the [Public corrections](cc-prompt-iteration01.md), [native graph
context](cc-prompt-iteration02.md), [scope and projection](cc-prompt-iteration03.md)
and [evidence index](closing-report.md).
