# CDC first-review reproductions

2026-12-09, CDC `/root/cdc_arc01`, gpt-6.1-sol/high. Read-only source review
of60716647/e8e3ab07; no product repair. CC still owns source/index and no
canonical gate was running during these private probes.

The release binary was copied/frozen into an owned mktemp directory before
probing. Native cmp0 confirms its bytes match the then-current release artifact;
SHA256 is78b9f67ae9cb2384213ce6e6b0aed94e2b9bad75ffbf7d6b0e6c8a1bae7bbb4a.
CC had reported the successful e8 release build; the binary does not embed an
independently checked Git commit identifier. Preserve that correspondence limit.

Input is a private copy of the already-labelled local process fixture consumer
from target/lykn/arc02-s02/process-fixtures/.tmpJ1c10t, not a public JSR
provider. Its root generation digest is55f9cbfc19c303c6c5ebd395e3ae86809ef14c6d941f30c0b3a8d30fdeaf518f.
Work root /private/tmp/lykn-arc02-cdc-review.oGQb4Z is retained. No registry
creation/publication, fetch preparation, source writes or competing gate.

1. From consumer/nested, actual fixture-tool inspect exited0 and reported that
   nested directory as cwd, while v1 projectRoot remained consumer and
   invocationCwd remained nested. This confirms R1. The original tool result
   was visible; no raw stdout file was captured for that first invocation and
   no transcript is reconstructed here.
2. Moved the verified files directory to another owned path and installed a
   symlink at generation/files. Actual fixture-tool inspect exited0 and ran the
   same fixture. Original stdout/stderr redirection is [symlink-root.log](symlink-root.log).
   The raw copy is cmp-identical. Even identical current bytes must not turn a
   followed files-root symlink into owned regular package storage.
3. Restored the regular files directory, then moved the entire generation aside.
   Native test ! -e confirmed absence0. Actual fixture-tool inspect exited2;
   [missing-generation.log](missing-generation.log) is the original redirected
   diagnostic, copied with cmp0. Subsequent native ls -ld succeeded0 and showed
   the newly created empty final directory. This confirms R3's invocation side
   effect. That ls result was not separately captured as a raw file.

These are independent actual executions of bounded contrary cases, not a full
gate or a registry witness. No native non-UTF8 runtime-string claim is made;
R1's lossy-tail finding is source inspection pending corrected native-boundary
reproduction. All S02 rows remain open and correction count stays1/5.
