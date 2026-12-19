# Computed binding key witnesses

The first eight source files are the exact independent S01 review witnesses
from candidate 05aeddae, retained in the review packet. The six await
counterexamples must reject in check and checked/stripped/kernel/lax compile.
The bound callable and numeric macro witnesses must execute and print 41.
The catch witness remains a separately unsupported emission case. Its
acceptance is not extended by this correction.

The CLI tests also exercise macro-produced keys, nested defaults, static
`await` keys, ordered bindings, and async-body keys. Source-derived diagnostics
and preservation of pre-existing output are checked before execution.
