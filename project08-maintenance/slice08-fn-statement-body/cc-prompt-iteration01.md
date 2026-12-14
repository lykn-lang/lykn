# Iteration 01 · Classify the resolved JavaScript body

Continue [the initial #13 assignment](cc-prompt.md) in the same task
worktree and clean base. This correction retains all accepted behavior and
verification obligations. No Python execution is permitted. Authored helper,
orchestration, validator, evidence processing, JSON and command-construction
logic uses Lykn. Use real tools and fixtures. Keep outputs ignored and
retain the explicit-path commit, ownership and external-action limits.

The initial public classifier draft classified a bare `label` call as a
statement before lexical resolution. The following program printed `42` on
pinned public `0ad98903` and `undefined` on that draft:

```lykn
(bind calc (fn (:any label) (label 41)))
(console:log (calc (fn (:any value) (+ value 1))))
```

Use this non-exempt spelling in the shared regression. The earlier `block`
specimen alone bypasses the draft's special handling of explicit blocks.
A checked lexical `block` example already returns `undefined` in the pinned
public backend. Overhaul of checked-function return classification is
outside this slice. Preserve existing checks and value-return behavior,
including genuine consumed one-arm rejection.

Recommended public seam: `packages/lang/expander-core.js` classifier result
path immediately after its ordinary scope walk in
`expandAt(markKernel(kernel), childEnv, kernelUse)`. Only for a surface
`Fn` whose resolved arrow has one body form, reuse
`isExpandedStatement` and `isDirectTransfer` where their contracts apply
and give the resolved statement/control body an explicit kernel block.
Keep an already explicit block and a regular value result intact. At this
stage a lexical call head has its binding tag, and a raw source arrow did
not enter via the surface classifier. Preserve JS ESTree block metadata and
sync changed embedded JS sources. A behavior-equivalent implementation
within the same source roles is allowed if the real fixtures prove it.

The explicit-return and async regression remain in scope. Use `:any` in
the async case to reproduce the vulnerable sole-body path on both
backends. The separate checked Boolean case still covers normal and
stripped native assertions. Retain the native spec from the initial packet
and prefer a direct conditional branch in the Rust emitter.
