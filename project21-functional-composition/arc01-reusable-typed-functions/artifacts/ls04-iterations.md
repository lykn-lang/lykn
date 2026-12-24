# LS-04 local signature checks before the size refactor

[Release baseline](ls04-baseline.md) · [Scope](../slice02b-local-stored-signatures/cc-prompt-ls04.md) · [Iteration packet](ls04-iterations.tar.gz)

The lead used exported 4d6dcb27 trees with the retained uncommitted patches,
fresh offline Cargo release builds, private XDG caches and matching staged
packages. Each execution observes native check plus both native compile modes,
Public and browser. The lead wrote the fixtures and runners in Lykn, separately
from CC tests and CDC probes. Packet SHA-256
`9c25c5f8fa4ec9bb6a80f2ef98b5621c0fdb185fda38ac191ebe0f704b9a6d14`
covers 2,574 tar entries including the earlier 548 comparisons.

## Why expand the original matrix?

Consider a binding with a known polymorphic initializer.

```lisp
(func (identity A) :args (:A value) :returns :A :body value)
(func compute :args () :body
  (let ((:function (:number) :number) step identity k 42)
    (step k)))
(console:log (compute))
```

The call should print 42. Reversing the order of these two independent
bindings must preserve it. Replacing k in the call with "tea" should fail on
the input type. A local (bind identity 2) should reject the initializer.
Repeat that grid with grouped bind as well as let. These 48 layout checks
supplement 40 identity checks for specialization, erasure, aliases and finite
captures. Four of the 40 guard a reserved parameter name. The original 376
include 24 structural quote controls. Across 464 there are 216 executable
successes, 224 expected rejections including those four reserved-name checks,
and 24 structural observations. There is no runtime claim for the last 24.

| Capture | Disagreements | Disposition |
| --- | ---: | --- |
| lexical, release | 322/464 | 256 original, 26 identity and 40 layout |
| ls-draft | 26/416 | 16 original and 10 identity. Layout had yet to be added. |
| ls-second | 16/464 | Original 376 passed. Four identity and twelve layout failures, all native. |

The first draft missed native closure parameter shadowing and grouped and
scoped slots. Both backends missed generic let specialization. Public and
browser also retained a finite witness through an explicit :any. The second
draft failed for both positions in let and the first position of grouped
bind. The generic reference received the wrong binding role. The lead and
CDC rejected the later fc890a39 allowance for BindingDef as a use. Its
superseded patch is included for diagnosis only. A definition never dispatches
under crates/lykn-lang/src/ast/sexpr.rs. Repair the slot mapping in the
binding and resolver paths and preserve the generic-shadow negative.

The second draft's pinned DD-37 exited 2 at 843,202 raw, 389,119 minified
and 114,941 gzip. The earlier partial draft and shared slot experiments are
also retained. No estimate from one of these inputs licenses a larger cap.

## Replay

In a fresh extracted directory run `deno run --no-config --allow-read=ls-second local-full.js ls-second`.
Expect exit 1 and the first ten lines of ls-second-full-score.log. Use
lexical for the release, or local-expanded.js and ls-draft for the earlier
416. The generated helper warnings about unused prefix, slot and total
conflict with their emitted reads. Generated files and score failures verify
those paths ran.

For the earlier 548 use `deno run --no-config --allow-read=lexical,ls-second compare-candidate.js lexical ls-second "$D/lexical" "$D/ls-second" baseline`
where D is /Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks/target/p21-lead.
Only the recorded root in runtime stacks is normalized. After extraction the
lead reproduced both the ten score lines and the full comparison log.
The earlier compare-ls04.js flagged do-erased on Public and browser. Both
now reject the erased offset consistently with native. The new comparator
requires exactly those two changed keys alongside the 16 named probe changes.
Known-result continues to fail on the checked routes. Its generated temporary
name varies across the multi-compile run. The independent fresh-process
comparison belongs with the CDC evidence. Ordinary return and skipped
module expression work stays separate from local acceptance.
