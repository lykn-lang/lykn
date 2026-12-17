# Corrected emitted-generation check

During iteration, the first focused Deno check of the generated entry module
failed with a syntax error at the emitted `errors: if (...)` field. This was
caused by a conditional expression nested in an assoc field in the Lykn fixture
source. The source was corrected to use the supported `cleanup-errors:concat`
expression, then formatted and rebuilt. The final captured
`deno-check-release.{stdout,stderr,exit}` records exit 0 for the changed
generated server, observer, stimulus, classic and negative modules. This
iteration failure is disclosed as corrected; the final immutable candidate is
the version represented by `source-output-manifest.sha256`.
