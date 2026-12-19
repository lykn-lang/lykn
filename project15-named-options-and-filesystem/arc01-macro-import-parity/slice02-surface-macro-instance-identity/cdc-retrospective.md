# S02 retrospective

The independent original/reverse and callback-map controls distinguish
correct module ownership from merely preserving an exported function
object. Native subprocess-scoped identity and public module-owned
registration maps now keep two same-spelled names separate even when
a callback accesses its own helper after importing only the callback.
Same-directory counter, multiple-directive, imported/local helper,
cache and recovery controls proved the actual distinction. Existing
testing and macro import consumers passed on the exact candidate.

The initial public harness hit stale generated output and an incorrect
caller reset; the later owned-cache setup initially omitted esbuild.
The reported run of an empty redirected output exited zero and was
never accepted as evidence. Independent review identified the missing
raw receipt and CC recovered the original two tool records verbatim
from its session, including compile exit 1 and empty-run exit 0.
Retain per-step exits separately and archive the failure immediately.
This was recoverable substrate/recordkeeping work, independent of the
accepted source result.

The Rust CompiledMacro implementation is now typed. Its public
struct field replacement is an actual source compatibility impact
for any external Rust caller and must be included in Arc04's API
audit. No surface-macros user syntax change or general macro
interpreter capability is inferred. The original explicit export/
alias, private visibility, existing legacy lane and browser filesystem
boundary have been replayed on the current source. The public
persistent cache and native per-expansion cache retain distinct
documented policies. The verified module identity supplies Arc02
macro-produced await and Arc03 generated companion work without
requiring global evaluator redesign.
