# S04 — correct the validation executable location

Same approved Luna/high CC, retained intake. This changes validation setup only,
not a prose/product correction: S04 executed content corrections remain1/5.
Bookc29c39c05633f19b710d1a1cb312f217e6299a8d/tree9510c59625530834c21d5706a606db625a4985a0
is unchanged. No new slice, source/manifest edits, builds, annotations or skips.

Diagnosis approved by root: copied executable loses repo-local compiler/config
ancestry. main.rs827–849/1001 and doctest.rs258–291/403–406/639–642 use the invoked
binary's checkout when the nonproject caller has no config. Actual same-book-cwd
four-block control: copiedfe89 fails1, byte-identical checkoutfe89 passes4/0;
raw `/private/tmp/arc06-bdoc-location.WaQRxs/{copied,checkout}.raw`. Ordinary
project tests already pass with the copied binary because their config exists.
Preserve that old failure as our validation setup mistake, not a product defect.

Use ONLY this exact CHECKOUT-RESIDENT executable for corrected docs gates:
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang/bin/lykn`
SHA256fe89dc11219a454619fa9fdef815b5ccdc17777e9b0b0dfa1235dad87557ea8e.
Source HEAD36279014 is FROZEN, including its build/bin outputs: nobody may edit,
rebuild or replace them. After short changed-input readback CDC transfers
exclusive BOOK DOCTEST OUTPUT lease; no source/index/content mutation permission.
Root preview is stopped. Hash executable before and after both commands.

From the actual authoritative BOOK cwd, run once each, stdout/stderr to named
owned raw files with actual native exit and populations:

1. exact executable `test --docs src/part6/chapter30/4-lykn-cli.md --fence lisp`;
2. exact executable `test --docs src --fence lisp`.

Record actual DENO_DIR/XDG choice without claiming coldness; no context/cwd,
binary-version or config substitution. Native commands/simple filesystem only;
new authored Lykn helper logic must be Lykn, never Python/Node/JS-eval/Ruby/shell.
No redundant native build, reader render, archive/export format or whole intake.
If a fence fails, return concrete raw failure before any proposed source/prose
fix, skip or annotation change. Existing c29 content, reader, formats and native
tool-check attribution remain valid and unchanged.

Return hashes/book+source clean identities, both actual results/raw paths and
sessions/lease. No new commit is needed for unchanged product/book files. Sole
reviewer assesses corrected gates, may run affected chapter if needed, and does
not automatically duplicate whole-book execution. Green author output is still
proposed-done; canonical nine-row closure/retro/coordination follows acceptance.

Root operational addendum2026-12-13, same issued assignment/count: NO Python
execution is permitted, including no temporary parity exception. Prevention:
pin executable identity AND location-dependent resources; protect checkout
outputs with an exclusive lease instead of relocating a companion-discovering
tool. No product/install redesign follows from this setup finding.
