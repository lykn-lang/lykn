# CRC command-history clarification

This is a distinct clarification; it does not rewrite the immutable CRC reports or the incident/disposition addendum.

## Actual commands and working directories

- First independent `lykn build`: explicit cwd `/private/tmp/lykn-p09-v4-s02-iteration07-crc.20261216/final-union/source-workspace`; DENO_DIR `/private/tmp/lykn-p09-v4-s02-iteration07-crc.20261216/final-union/deno-cache`; argv was the pinned absolute `.../compiler-c12e0da/debug/lykn build`. Tool result exit 0. This first invocation had no stream files.
- First independent `lykn dist`: same explicit cwd and DENO_DIR; argv was pinned absolute compiler `lykn dist`. Tool result exit 0. This first invocation had no stream files.
- Separate-capture `lykn build` rerun: same explicit CRC cwd/DENO_DIR; exact argv plus `> .../final-union/records/build.stdout 2> .../final-union/records/build.stderr`, actual underlying exit saved to `build.exit`; exit 0. `build.stdout` is empty and `build.stderr` contains two `@fixture/...` package completion lines.
- One `lykn dist` command omitted `workdir`; its default cwd was the attached `lang` checkout. It used the CRC DENO_DIR and pinned absolute compiler `lykn dist`, with stdout/stderr/exit redirected only to files in the CRC scratch records directory. It exited 0; stdout empty, stderr named `@lykn/lang`, `@lykn/browser`, and `@lykn/testing`. The exact command is in `final-disposition-addendum.md`.
- Separate-capture correct-cwd `lykn dist` rerun: explicit CRC source workspace cwd and CRC DENO_DIR; exact argv plus redirects to CRC `dist.stdout`/`dist.stderr` and actual exit in `dist.exit`; exit 0. `dist.stdout` is empty and `dist.stderr` has the two `@fixture/...` package completion lines.

No CRC build invocation omitted its workdir. CRC did not create or redirect to `candidate-build.stdout`, `candidate-build.stderr`, `candidate-dist.stdout`, or `candidate-dist.stderr`. The earlier state and byte provenance of the attached checkout's ignored `target/lykn/dist` are unknown: CRC did not inventory or hash it before the accidental command and did not inspect, clean, restore or otherwise touch it after. The command may have created or overwritten generated artifacts; CRC cannot distinguish those outcomes. No tracked/source change was authored by CRC.
