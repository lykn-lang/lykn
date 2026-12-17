# S02 follow-up01 — correct normal renderer command before implementation

Issued2026-12-17 during phase1 intake. Preserve initial c0b66ab3 complete prompt
unchanged; this numbered sibling supersedes **only its erroneous literal Book
render command**. CDCgpt-6.1-sol/high, CCgpt-6-luna/high/fork-none unchanged.
Pre-edit setup correction, no semantic implementation refinement and no
product/test/render has run. M01–M10 remain open; intake-only until actual CDC
reviewed committed pre-edit release. No new Operator approval/waiver is needed.

## Actual finding and binding correction

CC read full pinned Book Makefile: `build: clean-all build-mdbook build-calibre`.
`PUBLISH_DIR=book` and `PUBLISH_CONTENT=$(PUBLISH_DIR)` own output; `BUILD_DIR`
is unused. Initial `make build BUILD_DIR=...` would remove default output and
invoke Calibre, violating intended unique HTML/EPUB path policy. It must never
execute. No such execution/output loss occurred. Existing S01 actual author/CDC
formats used build-mdbook/PUBLISH_CONTENT correctly; current accepted outputs/
receipts retain their exact original pins.

Book `[output.html]` and `[output.epub]` are enabled. Makefile `build-mdbook`
invokes mdbook build -d $(PUBLISH_CONTENT), using normal config/rendering both
formats without cleaning another output or adding PDF scope. Correct command,
BOOK cwd only:

```
PATH='/private/tmp/lykn-p12-a01-tools/bin:/private/tmp/lykn-p12-a03-source/bin:/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime:/Users/oubiwann/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin' make build-mdbook PUBLISH_CONTENT=target/p12-a03/s02/cc01/book01 > target/p12-a03/s02/cc01/render01.log 2>&1
```

Original Book tool tests, real changed fences from SOURCE cwd, complete commands,
normal HTML/EPUB/CRC/prose/hrefs/nav and actual public delivery gates remain.
No Calibre/PDF gate is substituted for assigned HTML/EPUB promise. Before this
exact render, four separate independent immediate native checks: !-e and !-L
for `/private/tmp/lykn-p12-a03-book/target/p12-a03/s02/cc01/book01` and
`/private/tmp/lykn-p12-a03-book/target/p12-a03/s02/cc01/render01.log`. Each must
actually exit0. Existing path means STOP/select fresh literal paths/repeat
checks; never overwrite old evidence. Retries numbered/preserved. A pre-check
now does not establish absence at later execution.

## Reading, ownership and return

Required-full this follow-up, actual full Makefile/book.toml at pinned a3da36ad,
and affected initial prompt sections5/6. Complete remaining original manifest
before dependent edits; record actual source-cited correction/readback in
existing cc-evidence, no chronology rewrite. Cite actual target/variable and
config output sections; retain invalid BUILD_DIR as authoring defect caught
before execution. Source d91/Booka3da must remain clean for intake checkpoint.
CDC retains product/ref execution until reviewed committed release; CC writes
only authorized intake evidence.

All new helper/script/validator/JSON/command-construction/orchestration logic
must be Lykn. No Python execution, npm/Node executable, Elixir, authored --jq
transformations or dynamic JS command construction. Native direct commands and
raw provider --json output permitted. Restricted native PATH/no inherited suffix,
empty XDG/materialized current bytes, explicit warm Deno cache provenance and
two conditional npm bodies unrun remain binding. Paired source/Book/delivery/
independent review, actual native controls,10rows, max5 follow-ups and
stop-beforeArc04 endpoint unchanged.
