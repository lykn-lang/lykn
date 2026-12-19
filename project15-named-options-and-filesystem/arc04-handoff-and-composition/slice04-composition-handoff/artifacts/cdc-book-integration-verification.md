# Independent Book integration CDC verification

ACCEPT the integrated Book leg, 2026-12-19, reviewer context `/root/p15_book_integration_cdc` (independent of integration executor). No source, Git refs, or publication changes performed by reviewer.

Book main is clean at exact accepted `33abd0697ae2aba797a30240b2accbb018ab1ee6`, tree `d633af445d756a89134210fcd94f3851e5279fc0`. Fetched origin/main baseline `56ccd982b6496b936205dbc4351da780d147253c` is an ancestor. Final identity/status receipts retained. Validation used a fresh tracked Git archive, not mutable checkout outputs.

Integrated release source independently supplied by release CDC is `746202caef35ea18e27a3a20d7bff6b9fd4a3076`, tree `1ea5e5d37acf1850eea0f635d53ab8d52c078952`. Fresh copied integrated compiler SHA256 `5ae76aebb3c903d8bef7273d5be41614a35d36c72222e4a93aa29fa7efe38851`, measured before execution. This differs from historical accepted compiler `336897ea...`; no claim of binary identity is made. Current real tests use the newly measured integrated binary exclusively.

## Fresh reproduction

- `make test-build` from exact Book archive: fmt and clippy pass; 15 tests pass, zero fail.
- `mdbook build -d /private/tmp/p15-book-integration-cdc/render`: initial configured EPUB failed Creative Commons badge DNS under sandbox. Exact unchanged command under approved network escalation passes actual configured EPUB and HTML. Three affected HTML files and three actual EPUB chapter payloads inspected and retained under `excerpts/`; teaching/cross-links survive. No PDF gate was assigned.
- Actual filesystem producer, from fresh integrated source archive, succeeds with exact integrated compiler/source pins, approved esbuild hash `b26c07a69bc734c1661ee3180bc2a8b71ee860826a866393e94c519cda46fe1f`, source `ea453bf687c8e5cf3c5f11aae372c5ca33be0c98`, Deno platform `darwin/aarch64`, and `fs-workspace.json`. See producer.log.
- `../lykn test --docs /private/tmp/p15-book-integration-cdc/book/src --fence lisp` from owned source scratch: **185 generated files, 484 executable blocks, 29 contextual skips, 484 passed, zero failed**. Scratch `project.json` maps the actual source lang/browser/testing packages with lock disabled; tracked original preserved in `project.original.json`. This is execution context configuration, not a Book source edit.
- All four contextual filesystem/JSON literal listings extracted verbatim from exact Book archive and compiled through native and actual public compiler routes (8 fresh outputs). Both JSON listings compare exactly equal to accepted source examples. Initial native sandbox subprocess failure retained; unchanged retry under approved escalation succeeds.
- Reused independently accepted Lykn observer freshly compiled with integrated compiler: 4 native/public sync/async routes prove full recursive tree/own-key preservation, input unchanged, return path, 20 failure cases preserving destination and original cause/path context. Two oracle negative controls reject dropped keys and unchanged n.
- Actual integrated CLI JSON positive and denied-read/denied-write controls pass for both sync/async; NotCapable and unchanged sentinels observed. Native/public/CLI exact binary copy and exclusive-existing refusal preserve bytes; literal read alias outputs agree across native/public/CLI.

Observer and public driver are Lykn source. No Python, handwritten JavaScript harness, Node/npm execution or dependency acquisition. Generated JavaScript is compiler output. Commands, initial failures, successful output, harness source, emitted applications and physical witnesses retained; `additional-execution.log` explicitly labels tool-output transcription versus redirected raw logs.

## Retained prior acceptance

Existing exact Book filesystem acceptance at `cdc-filesystem-verification.md` remains applicable: Book tree unchanged, and `git diff --exit-code 77db2b42e51b0acbcc1eafeb650a7155a8baf489 746202caef35ea18e27a3a20d7bff6b9fd4a3076 -- packages lib examples/surface/increment-json-sync.lykn examples/surface/increment-json-async.lykn` passes with no delta. Prior detailed design/lesson census and upstream 66/66 source matrix remain prior independent evidence, not fresh-run denominators. New whole-book, package production, literal execution and render evidence above establish current integration rather than copying the old verdict.

## Execution commands and setup

Created fresh `book.tar` with `git -C /Users/oubiwann/lab/cnbb/lykn archive 33abd0697ae2aba797a30240b2accbb018ab1ee6`; `source.tar` likewise from integrated release exact SHA. Both archive hashes retained. Tool-launch setup initially specified not-yet-created working directory; no process ran. Corrected launch created scratch directories from existing workspace, then extracted immutable archives.

Producer command (source scratch cwd):

```sh
/private/tmp/p15-book-integration-cdc/lykn run --no-prompt --cached-only --allow-read --allow-write --allow-run lib/companion-producer/produce.lykn -- /private/tmp/p15-book-integration-cdc/source fs /private/tmp/p15-book-integration-cdc/lykn 5ae76aebb3c903d8bef7273d5be41614a35d36c72222e4a93aa29fa7efe38851 746202caef35ea18e27a3a20d7bff6b9fd4a3076 /Users/oubiwann/lab/lykn/lang/.worktrees/native-esbuild-controls/target/lykn/tools/esbuild-0.25.5/bin/esbuild b26c07a69bc734c1661ee3180bc2a8b71ee860826a866393e94c519cda46fe1f ea453bf687c8e5cf3c5f11aae372c5ca33be0c98 darwin/aarch64 fs-workspace.json
```

No blocking finding. Book main publication remains root/operator authority. This accepts Book integration validation, not final project closure or unobserved hosted CI.
