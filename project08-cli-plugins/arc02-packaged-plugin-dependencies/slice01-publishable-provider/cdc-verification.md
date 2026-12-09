# S01 CDC verification

## Initial review — returned for correction02

2026-12-09, independent CDC `/root/cdc_arc01`, requested gpt-6.1-sol/high.
Reviewed candidate `3586d7ae89dc00a24d23dcb4622601775940c992` on
codex/cli-plugins-packages, from implementation eba21f65 and narrow Clippy
repair3586d7ae. CC's return is planning6a5731e3/f1ee7a9b. All nine rows
remain open; this is a failed candidate review, not slice acceptance.

Read the actual config/dist/product diff, full new process harness, all new
provider source/config/license/README and changed public guidance, current
publisher contract, plan, ledger, issued iteration01 and CC close/evidence.
Relevant source APIs and native compiler/runtime guide routes were loaded
before the owned Lykn controls. No product repair was made by CDC.

### F1 — `.js` staging templates reject live Lykn inputs

`dist.rs::package_exports` requires the literal declared target to exist in
the source package. In an owned copy of the tracked example, change only
exports from `./mod.lykn`/`./cli.lykn` to `./mod.js`/`./cli.js`, leaving both
live Lykn files. Actual `target/debug/lykn build` exits1:

> error: invalid plugin package @lykn/plugin-fixture at ./packages/plugin-fixture/mod.js: missing export target: No such file or directory (os error 2)

This contradicts the explicit retained `.js` staging-template contract and
S01-02. Accept a live matching .lykn/.lyk input for a .js output template;
never accept merely an old generated build file. Retain real authored JS.

### F2 — inherited text rewriting changes literals and loses bare aliases

The plugin-workspace route still calls the legacy global string rewriter.
In an owned example, add root workspace alias
`sentinel/: ./packages/plugin-fixture/` and append a Lykn console string.
Actual source run0 prints `marker from 'sentinel/nothing.js'`; dist0 and
staged run0 print `marker from '@lykn/sentinel/nothing.js'`. The literal is
not an import. This contradicts S01's explicit literal preservation oracle.

A separate owned copy replaces the CLI's helper import with bare
`tool-library` and adds raw root mapping
`tool-library: ./target/lykn/build/plugin-fixture/mod.js`. Source run0 prints
Hello,Ada; dist0; staged run1 reports `tool-library` not a dependency and not
in the import map. `staged_jsr_imports` only recognizes directory targets and
otherwise emits private @lykn keys even for aliases the legacy rewriter does
not rewrite. This is the same graph-mapping defect, S01-04/05.

Preserve compiled JS bytes in plugin workspaces and derive JSR imports for
the original aliases/exact public targets. Deno's real publication boundary
normalizes these aliases; no new JavaScript parser is needed. Preserve the
legacy no-plugin route and deferred npm parity boundary.

### F3 — candidate-range whitespace

`git diff --check dacb3a79 HEAD` exits2 for the trailing space in the new
greeting.txt. A clean working-tree diff alone did not check committed authored
content. Remove that unused trailing space; the CLI already trims the prefix.

### Independently supported observations and limits

CDC source/index reads confirm clean task3586d7ae and unchanged release82.
Controls used the actual source debug executable, SHA256
`0e2a926b917f91e0f41c7904c359d70023953648b63f4769a41777515c93b5a7`,
never PATH's old Lykn. Owned roots are ignored
`target/lykn/arc02-cdc-s01/{js-template,literal-control,bare-alias-control}`.
Native CLI/data edits only; all authored programs are Lykn, no JS helper.

In the literal-control root CDC also declared a copied binary asset (the
existing /bin/ls bytes, never executed as a fixture program). Actual build0/
dist0 and both native cmp checks0 establish byte identity. Source/build/dist
SHA256 each is `3be943172b502b245545fbfd57706c210fabb9ee058829c5bf00c3f67c8fb474`.
This supplements CC's text/module-relative asset controls without a new
validator. Reassess applicability if correction changes asset copying.

Primary CC repair01 log independently inspected: CLIlib102/main207,
package-dist6, macro14, Arc01 executable4/lifecycle5/project8, permissions16,
scaffold1 and langlib1217, all selected native counts0failed/ignored/filtered;
JS1578/67steps; docs482 with15nonselected blocks and nine files without Lykn
blocks; final All checks passed. Cited paths64/601. These are independently
read primary receipts, not a CDC gate replay. No gate replay on this known
defective candidate was needed. First Clippy failure and fixture-method
failures remain in CC notes; successful canonical log has no warning lines.

DD53's unchanged optional external guard is per-run: current macOS target
render.lykn exists, the successful original log has its passed compile wrapper
and no absence marker. Historical Arc01 Ubuntu lacked that external body;
do not copy that observation into this local run or claim full Mycelium
integration. Arc02 registry/Linux witnesses are still pending.

Intake receipts remain CC attestation; actual source/test review found missed
adjacent positives despite a complete readback. Current source revisions,
scope/trailers and nine-row return are coherent. All rows remain open until
corrected independent review, bubble-up and retrospective finish. No S02
implementation, publication or external action is authorized by this verdict.

## Current review — correction02 repaired, returned for correction03

2026-12-09, same independent CDC. Candidate
`1f2a84f3ad79afbd329124da1f3ba4ed50a3b1f1`, planning returnd4d80a18.
Source/index explicitly returned clean; release82 unchanged. Read the actual
three-path correction diff and current return. Actual source binary SHA256
`71113b72902a8a7dd083b643b19b645684f103fc51f5e3593fd2c6b2bc525914`.

F1/F2/F3 independently reproduced as repaired using the original owned roots:
JS-template build0/dist0/staged0 Hello,Ada; literal staged0 retains the exact
original sentinel text; original bare-file alias staged0; candidate-range
whitespace check0. Asset copy remains unchanged, so the prior native binary
byte proof applies. CC's first correction02 process run6/7 found an altered
missing-source diagnostic, repaired before candidate; final102/7/Clippy/full
gate/citations are preserved in its return, not replayed on known-defective
source. Ordinary helper author input uses canonical .js templates backed by
live Lykn, now covered by the two-member root wrapper dry-run; no generic
nonplugin raw-.lykn export normalization is claimed.

### F4 — equivalent public aliases are incorrectly treated as ambiguous

Current staged_jsr_imports omits a target with more than one public key.
Existing packages/lang/deno.json already exports both `.` and `./mod.js` for
the same mod.js. In a new owned public-alias-control copy, add that valid
alias pattern to the provider and use the root bare public-file alias.
Actual source run0 Hello,Ada, dist0, staged run1: tool-library is absent from
the import map. The staged exports correctly contain both keys; only the
import mapping is missing. The prefix branch has the same exclusion logic.

Equivalent keys for one output do not create competing source files. Select
an existing key deterministically (prefer `.`, otherwise lexical key), while
retaining rejection of genuinely ambiguous live .lykn/.lyk/JS inputs. This
is a correction02 mapper regression, not a new public restriction or SDK.

### F5 — the ordinary documented workflow fails on its generated lock

New owned author-workflow-control copies the canonical tracked example,
initializes its own Git repository and commits exactly its nine source files
with required trailers. No private Git ignore/exclude rule is added.
Actual documented build0, source-run0 Hello,Ada and dist0 then publish-dry-run1:
the unchanged clean-tree gate reports `?? deno.lock` as its only dirty path.
The process harness's private .git/info/exclude hid that generated file and
therefore did not establish the unmodified standalone author recipe.

Source guide12 runtime ID14 says commit the generated lock. CDC committed
only this real generated lock in the owned fixture (no product repair), then
the actual wrapper dry-run0 completed and Git stayed clean. Lock SHA256 is
`6bb14ac81c5df9451d8b751e779c4bbd0efe92352788ed1733cce066191249c6`.
It locks the actual provider graph, not the source repo's or consumer's lock.
The successful wrapper emits the inherited warning that publishing with slow
types is not recommended. This warning is real even though capture inside a
passing integration test hides it from the canonical suite summary. The
wrapper's existing --allow-slow-types is unchanged, not a new bypass.

Add the generated provider lock to the tracked example, commit it in owned
fixture Git setup and remove the private exclusion. Teach normal publisher
lock/clean-tree ownership. This exact example-only path is added to the
correction03 allowlist; no ignored/dirty/force flag or product gate change.

Both new owned roots stay ignored under target/lykn/arc02-cdc-s01; only native
CLI and data/Lykn changes, no helper program. F4 and F5 affect S01-04/05/06/08;
all nine rows remain open until final independent acceptance. The actual dry
run validates payload only, no upload/package creation. No full-gate replay
on this known-defective candidate; correction03 consolidates both findings.

## Guide applicability — terminal await

Bounded no-edit review by the same approved fresh gpt-6.1-sol/high context
examined committed1f2a84f3's actual CLI, exact source03 ID13, Deno12 ID05,
async07 ID10 and host launch/wait/status code; no tests/remote actions or
correction03 WIP acceptance. Source03 ID13 literally is MUST and contains no
explicit terminal-module exception. Its wording is broader than the guides'
own top-level-await examples.

Fresh reviewer and CDC judge no necessary S01 code repair: the CLI directly
awaits its read, leaves no floating work, and a failed module evaluation reaches
the waited numeric child status. Catch-and-exit1 adds no required behavior;
catch-and-log without failing would break it. This is an explicit contextual
applicability judgment under the accepted process boundary, not a claim that
ID13 literally authorizes an exception. The source-guide wording conflict is
routed as D-2612-ASYNCGUIDE in the actual maintenance intake. No broad waiver
or full-Mycelium/guide-corpus claim. Future online RPC helper retains explicit
terminal rejection handling/cancellation because its protocol requires them.
