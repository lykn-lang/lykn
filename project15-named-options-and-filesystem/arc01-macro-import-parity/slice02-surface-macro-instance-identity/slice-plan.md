---
project: project15-named-options-and-filesystem
arc: arc01-macro-import-parity
slice: slice02-surface-macro-instance-identity
status: active
version: "1.1"
depends-on: [slice01-explicit-macro-exports-and-aliases]
---

# Surface macro module instance identity

S01 isolated an existing surface registration collision in its actual
post-repair candidate 26d98639. Two copies of the established
bundled-impl fixture register the exact macro name greet, one expands
to Hello and the other Other. The caller imports qualified/aliased
names from each module. Public emits and executes both correct
results, while native reports that greet is not exported by the
second module. The [S01 packet](../slice01-explicit-macro-exports-and-aliases/artifacts/cc-receipts.tar.gz)
retains the two module Sources, companion fixtures and actual receipts.
This is a distinct module identity issue, not an ordinary alias
spelling issue.

Settle a bounded private module-instance identity contract for existing
surface-macros registration/loading and evaluator dispatch. Each actual
macro module owns its registration map and retains original implementation
identity across caller aliasing and cache reuse. Keep same-module
directives/registration lifecycle coherent. A cached macro module
must reuse the exact previously loaded instance; a distinct module
with the same name or directory may not overwrite the other closure.
Use a typed implementation representation and private evaluator
handle, scoped to the existing Deno subprocess, rather than
embedding collision-prone string prefixes or source names as global
lookup identity. Check the actual public registration semantics and
existing imported/runtime behavior before any changes. Preserve
existing macro evaluator/host permission boundaries and package
delivery. Wider compile-time function composition and the Project14
runtime design have separate owners.

Prepared while S01 reviews the candidate, execution starts only
after exact independent S01 acceptance or correction. Same task
worktree/branch, same Luna 6 High CC and Sol 6.1 High CDC. Record
actual new base before assignment. Existing source and Book docs
should accurately describe portable explicit import behavior;
a private implementation identity change has no new user syntax.

S01 independent acceptance is complete at 26d98639/tree
ca51e681fef18d0ab184e130960696af28ed75a3. This is the current
source base after fresh remote verification. Open [cc-prompt.md](cc-prompt.md)
with the same role configuration and exclusive dedicated source lease.
The original two-module witness is a distinct held obligation.
