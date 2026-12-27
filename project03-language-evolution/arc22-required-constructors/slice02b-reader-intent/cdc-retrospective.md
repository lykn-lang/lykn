# S02b · CDC retrospective

Local acceptance is at `4f0a55e1f3d2f6d82e574de0711fcd5adcd9cee1` after
independent correction02 review. See [verification](cdc-verification.md) and
[reader-evidence.tar.gz](artifacts/reader-evidence.tar.gz). Lead owns Git and
ledger closure; CC remained the implementer and CDC the independent reviewer.
No release, arc closure or S04 acceptance follows from this checkpoint.

The design decision that mattered most was making origin belong to a list
container. An extracted synthetic `array` head must be reusable in a fresh
syntax list without making that new list a literal. The role matrix also
prevented the general repair from turning into a ban on array/object names or
on genuine destructuring/value syntax. Explicit paired programs proved that
distinction better than isolated parser tests could.

The repair necessarily reached beyond the ADT clause that exposed it. Quote
prefixes generate lists too; cond/match arms, let groups, class members,
property pairs and import groups can also silently invent names. Lead's
pre-fix examples established those roles before implementation. Preserving
macro transport, printers, equality and Rust's public variant API required
deliberate review alongside the guards. Much of the60-file diff is mechanical
adaptation; that volume did not remove the need to inspect the smaller semantic
boundaries individually.

One important review failure remained in the first frozen candidate. A writer
guard and a lax classifier guard looked convincing in isolation but did not
protect authoritative import paths. Generic expansion could erase container
origin, and early module preparation could consume it first. CDC's remaining-role
inventory and lead's independent release observations found the admissions.
Candidate1 stayed rejected and its patch/output was preserved. Correction02
guarded source and early decoders, with actual providers exporting the synthetic
names so unrelated missing-export errors could not stand in for the intended
rejection. One frozen-review correction was used; earlier iteration01 was an
approved scope refinement during initial implementation, not a failed-review
retry.

The native no-macro/check-only path was another useful lesson: an emission-time
guard cannot establish check behavior when nested classification is deferred.
The resolved role walk now reaches those selected executable contexts while
skipping quoted data and lexical calls. Inline exports and object properties
needed their actual semantic roles, not a broad child traversal. Effective
function clauses retained last-group-wins behavior; a duplicate early scanner
would have changed that language rule.

Baseline comparisons kept adjacent defects from growing the slice. Literal
string macro templates, invalid standalone quote output and native object keys
that resemble forms were already problematic. Their inputs and failures remain
recorded; the accepted tests instead use supported path arguments, actual macro
data/expansion and verified ordinary property pairs. No scalar-string or quote
runtime feature was slipped into the reader repair.

The main process improvement for the next slice is to keep the original role
inventory as a final source-boundary checklist, including early consumers,
before proposing a freeze. Fast focused tests were valuable during convergence,
but a passing core matrix did not imply all grouping roles were protected.
Independent real-value runtimes and negative diagnostics should remain paired.
Research fixture mistakes and setup failures were kept separate from product
failures and retained rather than erased from the evidence packet.

Build ownership stayed serial under the available disk budget. The dedicated
Cargo cache and debug-free profiles let CDC replay native binaries while the
lead built release, then independently check the complete workspace without
using another checkout's artifacts. Temporary research/editing helpers are
Lykn-only and unshipped. S03 now starts from the accepted reader checkpoint;
its corpus refresh must preserve intentional negative controls and target
diagnostics, and S04 still owns teaching, Book and guide-only proof.
