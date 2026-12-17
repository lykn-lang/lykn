# S01 iteration01 — separate acquisition from the compiler evaluator lock

2026-12-17. Binding numbered follow-up to initial44716b85, which remains
unchanged. Real refinement1/5. Preserve original source6b53630b/Book3175d64
and every started cc01 output/log; no retroactive correction or failed-test claim.

## Finding and required intake

Early CDC read-only review found the generated README and Book30 say macro
acquisition and compilation use the compiler's separate frozen lock. That is
stronger than the implementation. Read the complete changed paragraphs/context
in those two candidate files and these actual source definitions before editing:
packages/lang/macro-imports-deno.js resolveRegistryMacroSource (including the
deno info argument list and separate metadata/source fetches), plus
crates/lykn-cli/src/test_compiler.rs::TestCompiler::new/compile_file.

The test evaluator explicitly receives --config, --lock and
--frozen-lockfile=true. Registry acquisition's nested deno info and separate
fetches do not receive those explicit flags. Actual consumed0.5.2 bytes prove
identity, not that all acquisition is governed by that lock. Do not infer the
opposite universal claim about ambient config/locks either.

Append a concise source-cited readback here via artifacts/cc-evidence.md, with
actual current clean source6b53630be82c33a62bfa01905211da8541cacca7 and
Book3175d64dfa818a4ef81c5a9c4335625ec92cabe7 HEAD/status/index observations.
The existing make check may finish; no new gates or edits before CDC reviews and
COMMITS this checkpoint and communicates release. No repeated whole manifest.

## Correction and retained scope

Only correct the affected wording in SOURCE
crates/lykn-cli/bundled/plugin-create/packages/plugin-create/templates/README.md
and BOOK src/part6/chapter30/4-lykn-cli.md. Clearly distinguish the compiler
test evaluator's own frozen config/lock, the provider's real runtime lock and
separate macro acquisition/resolution/cache/dependency access. Keep the honest
warm runtime replay limit. Inspect all five initial prose paths for consistency;
do not manufacture edits in the other three if their wording is already correct.
No source runtime/program/config/pin/permission change. Same selected roles,
exclusive product ownership, no planning Git, all original acceptance rows.

## Fresh corrected-pair proof

Commit only the two actual changed prose paths with both required trailers.
Because README bytes are embedded, rebuild the fresh candidate own-bin and
require its newly created provider README to contain the corrected lesson.
Do not call an old bin or cc01 lock wording the corrected candidate.

Use new literal SOURCE and BOOK evidence directories target/p12-a04/s01/cc02,
fixture parent /private/tmp/lykn-p12-a04-s01-cc02, with exact absence including
symlinks before creation. New cc02/xdg-cache starts EMPTY. Copy only existing
cc01/deno-cache/npm and remote into the new cc02/deno-cache if present; disclose
registry warmth. Never copy materialization/macros. Initial strict literal
PATH/no npm-node/gh--jq/Lykn-only helper policy applies unchanged.

After the corrected pair is committed, execute the initial required source
gates serially against it: make check (includes docs), exact existing core
provider integration, make test-publishing, bin/lykn dist five own packages,
committed citation gate and both visible conditional npm receipts UNRUN.
Use distinct cc02 log names; cc01 check remains evidence only at its actual pin.
Preserve every failure/warning/count. The normal source gate is not waived.

With the fresh corrected host, actual
`lykn plugin create test-plugin --path /private/tmp/lykn-p12-a04-s01-cc02`, then
from the new provider build/test/dist, all four names4passed/0failed, corrected
generated README, unchanged pins/programs, actual consumed macro identities,
current extracted compiler/config/lock comparisons and warm runtime
`lykn test -- --cached-only --frozen`4/4/provider-lock cmp0. Snapshot actual
generated harness before any later test command clears it.

From SOURCE with the unchanged strict PATH/new cc02 XDG/DENO_DIR, execute
`bin/lykn test --docs /private/tmp/lykn-p12-a03-book/src/part6/chapter29/7-running-tests.md --docs /private/tmp/lykn-p12-a03-book/src/part6/chapter30/4-lykn-cli.md --fence lisp`
to new target/p12-a04/s01/cc02/book-fences01.log; immediately snapshot actual
SOURCE/target/lykn/test/doctest to new BOOK/target/p12-a04/s01/cc02/book-doctest01.
Require actual nonzero selection per file, no hidden runtime evaluation.

BOOK tools and current normal formats/context/hrefs still required. Before any
normal renderer, STOP READY for OTHERactor FOUR separate immediate !-e/!-L
checks on these EXACT fresh output/log paths:
/private/tmp/lykn-p12-a03-book/target/p12-a04/s01/cc02/book01
/private/tmp/lykn-p12-a03-book/target/p12-a04/s01/cc02/render01.log
No own-check substitution or prior-history waiver. Only after actual release:

```sh
PATH='/private/tmp/lykn-p12-a01-tools/bin:/private/tmp/lykn-p12-a03-source/bin:/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime:/Users/oubiwann/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin' make build-mdbook PUBLISH_CONTENT=target/p12-a04/s01/cc02/book01 > target/p12-a04/s01/cc02/render01.log 2>&1
```

Known narrow network/loopback tool escalation remains authorized. Inspect actual
corrected full HTML/EPUB text/code/CRC/navigation/hrefs. All initial stable yield,
independent review/delivery/planning endpoint obligations remain unchanged.
