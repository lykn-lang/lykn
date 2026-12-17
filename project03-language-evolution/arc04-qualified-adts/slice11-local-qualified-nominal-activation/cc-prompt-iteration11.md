# Delivery 11 — Resolve export provenance and verify real consumers

2026-12-17. Project 03, Arc 04, Slice 11. Predecessor
[Delivery 10](cc-prompt-iteration10.md). Operator authorizes Stage 1
of the [proposal](artifacts/default-activation-s12-browser-budget-proposal.md),
then separate B1 and B2 measurements. Legacy-to-v1 producer adoption,
default activation and promotion are held for operator review.
Sol 6.1 High coordinates and independently verifies. Luna 6 High
authors native and Public portions in distinct ownership areas.
No Python authoring or execution. Research helpers use Lykn. Use real
compilers, writer, Deno runtimes, ESM and TypeScript consumers. No mocks.

## Intake and source ownership

Read this assignment, [plan](slice-plan.md), [ledger](ledger.md), source
AGENTS, repo Lykn guidance, applicable Rust or JS/Deno and testing
guidance, the approved proposal, and the
[D09 activation disposition](artifacts/d09-activation-disposition.md).
Read S01 Source forms and Runtime ABI sections from the proposal's
contract link and [D07 preflight](artifacts/d07-independent-preflight.md)
from “Case exports” through safe activation seams. Capture reading
extent and scope readback in scratch receipt. Compiler private branch
`codex/s11-local-qualified-adt` at `85dbb48207edc5215374f502618fc32b85e2df95`
in the existing named private worktree. Native author is sole initial
worktree mutation owner. Public author uses an actual Git archive in
separate scratch and returns a reviewed patch for product application.
No branch rewrites, external actions, Book changes or v1 ABI emission.

## Implement the bounded provenance check

Resolve explicit same-unit Source export targets against the existing
whole-unit binding and owner/case evidence on expanded top-level forms.
Distinguish ordinary root bindings and imports, explicit legacy flat
case bindings and immutable namespace aliases. No textual scan,
spelling intersection, normalized-name guess, or second expander.
A top-level ordinary binding that genuinely supplies a valid exported
name still owns its export even when an unrelated active owner shares
the case spelling. Whole-unit exports can precede their ordinary
declarations. Nested bindings must not supply root exports. Keep source
spellings separate from physical-name collision diagnostics. Inline legacy
type export facts stay tied to their owner.

Native: start with existing lexical scopes and `LocalTypes`, collected
in `analysis/mod.rs::collect_analysis_inputs`. Reuse authentic top-level
root declaration facts and lexical aliases from `analysis/lexical_owners.rs`.
The check must run from `check_strict` and both compile modes, before
materializing JS/DTS; verify ordinary binding collect and opaque raw/lax.
Public: start with actual Pass 2 root forms, binding events, and recorded
legacy owner output in `surface-type-context.js` and `expander-core.js`.
Exclude emitted case declarations from the independent ordinary binding
population using exact output/binding provenance. Keep canonical and
embedded code in byte parity. Avoid exposing new API.

Use the proven case-export fact to catch the existing broken combination:
when genuine strict qualified uses select a private namespace and would
remove the only binding referenced by a legacy named case export, issue
a source diagnostic that identifies the export and owner instead of
emitting invalid ESM. Do not change the D06 activation rule. Preserve
working legacy flat and inline modules and working qualified/private
programs. Do not synthesize v1 bindings, legacy compatibility aliases
or nominal DTS. Trace direct namespace aliases separately and freeze
before/after observables without making a new alias export policy.
Similarly, inventory typed exported returns and initializers that carry
private ADTs as design input. Preserve existing precedence and behavior
for ordinary, raw explicit kernel, whole lax, and fragment routes.

## Real consumer matrix

Replay original valid modules before editing when available: prior
artifacts in `/private/tmp/lykn-s11-migration/cdc/exports-*.lykn` and
`/private/tmp/lykn-s11-execution/root/witnesses/exported-*.lykn`.
Exercise a genuine compiled producer imported by a real ESM consumer,
flat named cases and inline type where each route currently supports
them. Use real macro output, ordinary same-spelled functions and
imported values, a nested-binding negative, exact spellings/normalized
collision control, and alias with and without an activation trigger.
The strict broken combination must fail natively in check and both
assertion modes and on Public/browser whole-source compilation.
Keep direct Public/export compile and actual ESM instantiation separate.
A macro helper must be Lykn unless it is an existing test harness.
Reuse current checks for actual DTS consumers and packaging. Run strict
real Deno TypeScript checks against emitted legacy declarations and note
pre-existing findings honestly. Use the real build/dist pipeline to
determine what reaches a staged legacy ESM consumer. No hand-written
replacement declaration output. Do not expand supported runtime
routes just to make test cells green.

At scoped handoff, record exact paths, validated diagnostics and exports,
baseline failures and residual policy choices. Run focused existing
native, Public and browser tests and real fresh embedded Public checks.
Root will run final composed gate and independently review evidence.
Product commits have explicit path lists and required coauthor trailers.
No change to release/browser meter policy, Book branch, remote refs, or
legacy-to-v1 adoption.
