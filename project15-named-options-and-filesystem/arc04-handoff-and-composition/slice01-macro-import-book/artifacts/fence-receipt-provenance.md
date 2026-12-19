# Fence receipt provenance

The successful original redirected command output is already preserved in
fences-retry2.log. fences-final.log is a failed earlier attempt with missing
astring mapping and remains unchanged. The original tool result for the
successful retry had chunk ID 8b2a81, exit code 0, and ended
`ok | 20 passed | 0 failed (432ms)`. The tool invocation ran from
/private/tmp/p15-book-lesson with the pinned CLI and:

    cp deno.json project.json
    /private/tmp/p15-arc01-book-bin/lykn test \
      --docs /Users/oubiwann/lab/lykn/.worktrees/book-named-options-fs/src/part3/chapter16 \
      --docs /Users/oubiwann/lab/lykn/.worktrees/book-named-options-fs/src/part7/chapter33 \
      --fence lisp --out-dir /private/tmp/p15-book-lesson/test-out \
      > fences-retry2.log 2>&1

The original log reports 8 generated files, 20 blocks (3 skipped), and
20 passed, 0 failed. This note identifies the original output file and tool
result. No historical log has been recreated or changed.

architecture-proposed.patch is a proposed change only, prepared against
Book 53f5adf. In accepted source ee3ee6e4, crates/lykn-cli/src/compile.rs
check_strict and compile_source_inner share prepare_source, which reads,
expands with configured imports, resolves, validates, classifies and analyzes.
No Book checkout or Git mutation was made.
