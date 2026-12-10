# Arc02 packaged-provider contract v1

2026-12-09, CDC. Binding engineering detail within the Operator-endorsed
package direction; implementation acceptance remains in child/arc ledgers.
Source lineage is codex/cli-plugins-packages from accepted Arc01dacb; current
accepted publisher input is S01bcffe4ce, with S02 implementation pending. This file
owns shared choices; deeper private recipes are written near S02/S03 assignment.
[S02 readiness](s02-design-review.md) preserves the bounded fresh design review
and actual native helper/package.json controls, with their limits.

## Publisher descriptor and staged payload — S01 binding

An ordinary runtime/tooling package declares optional `lykn.plugin`:

```json
{
  "name": "@lykn/plugin-fixture",
  "version": "0.1.0",
  "exports": {".": "./mod.lykn", "./cli": "./cli.lykn"},
  "lykn": {
    "kind": "tooling",
    "plugin": {
      "version": 1,
      "entrypoints": ["./cli"],
      "assets": ["templates/greeting.txt"]
    }
  }
}
```

`entrypoints` is a nonempty duplicate-free array of public export KEYS, `.` or
clean `./...` keys. `assets` is a duplicate-free array of explicit package-root
relative regular files; an empty array is valid. Reject unknown descriptor
fields/versions, absent/nonstring keys, missing export targets/assets, absolute
or escaping/dot/backslash/control-character paths and symlink escapes. No
globs, directory sweeps, permission/build-hook fields or executable metadata.
Macro-module packages cannot advertise runtime plugins. One source of truth:
version and package identity derive from package config; consumer registration
will not repeat a version.

Build copies declared assets into the package's build root so normal local
source development works. Dist copies compiled live .js graph plus assets,
preserves lykn metadata and public export keys, and normalizes .lykn/.lyk
export targets to their actual .js outputs. Existing staged .js export templates
remain valid. Deleted source/build leftovers cannot satisfy a declared live
export or leak stale executable payload. Unselected library exports remain
ordinary package exports; they do not become commands.

Dist generates reserved `lykn-plugin.json` in the staged package (never
handwritten in target). For the example, its exact shape is:

```json
{
  "version": 1,
  "package": "@lykn/plugin-fixture",
  "packageVersion": "0.1.0",
  "entrypoints": {"./cli": "./cli.js"},
  "assets": ["templates/greeting.txt"]
}
```

The identity/version/map derive from current package config/normalized exports.
Reserve that filename against asset/output collision. Preserve static source
`lykn.plugin` in staged deno.json too. Descriptor is a regular published JSON
file discoverable through the JSR manifest; it need not be a JS export or be
evaluated. Author/publisher lock and compiler macros are not shipped execution
inputs for the consumer. Runtime/tooling staging emits compiled .js, not .lykn.

Workspace identity comes from actual package name/version/exports, not alias
text or `@lykn/` concatenation. Generate JSR-resolvable import metadata from
the raw committed provider project.json workspace imports and actual workspace
identities. Normalize workspace .lykn targets to staged JS; public export key
can differ from filename. Reject actual cross-package private/unpublishable
edges, preserve external jsr:/npm: mappings, and never stage local dev overlays
or source/build filesystem paths as published dependency targets. Existing
@lykn packages and npm core behavior remain regression controls; npm plugin
exports/assets parity remains explicitly deferred, not implied by a package.json.

The source philosophy's decided question6 is binding: dependency authoring is
workspace-owned in project.json. Per-package deno.json imports are NOT a second
JSR/source dependency authority and cannot override or fill missing root entries.
The generated staged deno.json imports map is derived output from that root
authority, not a new authoring location. Existing PackageConfig.imports and old
npm dependency extraction may remain for compatibility metadata only; do not
promote them into source-run/JSR resolution. Root-vs-package and dev-overlay
poison controls must show matching local and staged resolution. Per-package-only
runtime aliases remain unresolved as locally and cannot pass JSR validation.

This corrects CDC's initial 'package entries win' design error identified by
root source review before affected S01 wiring. Original issued prompt is
preserved; S01 iteration01 carries the exact author correction. No philosophy
change or new npm parity decision is implied.

Staging errors are named/path-scoped Result errors. No new promise of atomic
whole-workspace dist rollback: a failed dist is a failed operation and must
not be reported as publishable success. Validate metadata before using it,
only write a package completion stamp after its payload succeeds, and propagate
failures through the existing CLI. S02's consumer lock transaction is stronger.

## Consumer registration and static catalogue — S02 binding

```json
{
  "imports": {"@lykn/plugin-fixture": "jsr:@lykn/plugin-fixture@0.1.0"},
  "lykn": {"plugins": {"version": 1, "commands": [{
    "name": "fixture-tool", "summary": "Run the package fixture",
    "provider": {"kind": "package", "dependency": "@lykn/plugin-fixture",
      "entrypoint": "./cli", "runtimeArgs": []}
  }]}}
}
```

`dependency` selects a committed project.json imports KEY whose value is one
exact root jsr:@scope/package@semver pin, not a range/path/URL or second version.
The selected public key must be admitted by the published static descriptor
and version exports, with a compiled .js target. Package name may differ from
the consumer alias. No npm package adapter parity in v1; reject that provider
selection clearly while existing npm dependency/core commands stay usable.

Discover/list/root-help read only committed consumer registrations/pins, never
provider files, override state, lock/cache, registry, executable code or builds.
Preserve Arc01 actual core census/escape/duplicate/error isolation. Provider
summary/name stay consumer metadata, so downstream dependencies never activate
commands and no descriptor code executes to build a catalogue.

## Preparation, ownership and transaction — S02 binding

Public `lykn plugin prepare [NAME...] [--frozen] [--offline]` prepares selected
package commands (no names means all valid package registrations). Online
preparation is the explicit acquisition/update point; invocation never silently
downloads or updates a committed lock. `--offline` implies frozen resolution
and no network; it requires matching pins/lock and sufficient prepared cache.
`--frozen` may acquire missing bytes online only for the exact locked graph/
integrities, without changing committed bytes. Missing/stale state yields a
named error2 with a prepare hint, not an unpinned fallback.
Default explicit preparation may update its selected graph and uses explicit
frozen=false for that host preparation tool. This does not authorize runtime
weakening: packaged invocation always remains frozen/cached-only.

Resolve the complete selected set before acquisition: reject unknown, disabled
or non-package names and collapse repeated names. Explicit valid names remain
usable alongside unrelated invalid registrations, as in Arc01. For implicit
all-package selection, catalogue diagnostics abort before any acquisition or
lock mutation and suggest selecting valid names explicitly; an empty package
selection is error2. Once selected, preparation is one transaction across that
set, never a sequence of partially committed per-command successes.

One committed consumer file `lykn.plugins.lock.json` has version1 and a
`packages` object keyed by the exact consumer dependency alias. Each record has
exact `specifier`, `integrity` (`sha256-` plus64lowercase hex digits for raw
JSR version metadata), sorted unique prepared public `entrypoints`, and its
opaque `denoLock` JSON object or null. No other v1 root/record fields. The Deno
graph is per alias inside the one transactional file: preparing one command
cannot prune or refresh another alias's graph. For an unchanged pin, prepare
the union of its previously prepared and newly selected public keys in one
native entrypoint installation; a changed pin starts with the newly selected
keys. Unselected alias records stay untouched. Frozen/offline selection requires
its existing matching record and already prepared keys, never adds a new key.

It covers the selected CLI graph, not merely `.`. Package integrity is a native
consumer-lock record, not a second version or publisher lock. Nested locks
remain Deno-owned transitive resolution data; do not reconstruct their
algorithm or private cache layout. No absolute checkout/cache paths are committed.
Do not mutate consumer deno.lock/project.json, provider source/config/lock or
publisher locks during tool preparation. Source library imports are not an
execution authority or automatic registration mechanism.

An empty purely local graph may cause Deno to emit no lock file: represent that
native absence as denoLock:null rather than inventing a Deno schema/version.
For invocation/preflight use a fresh owned runtime-input directory: write an
object lock there, or leave its explicit lock path absent for null. Never reuse
a stale runtime lock. Native pinned controls confirm frozen/cached-only local
execution succeeds with no lock emitted, while a cached dependency-bearing
graph with that missing lock fails1 as out of date without writing it. This
does not waive the required consumer tool-lock/package record/integrity.

Recommended native mechanism: existing Deno entrypoint installation/cache
facilities with explicit generated lock/no-config and no local npm
install directory, plus native Rust validation/materialization and a tiny trusted
Lykn-authored fetch-only helper when online. Native help confirms `deno install --entrypoint`
supports `--cached-only`; `deno cache` does not expose that flag. Do not invent
flags or inspect private Deno cache directory layouts. Native Deno lock owns
transitive resolution; no authored JS/eval helper or new semver resolver.
The helper's precise native compilation/invocation recipe is resolved before
S02 handoff, not left to CC to redesign after editing.

Readiness refinement before S02 assignment: hashes/file/manifest validation
belong in native Rust using sha2 0.10.9 (already in baseline Cargo.lock; adding
it as a small direct CLI dependency is S02 scope, not S01). Offline invocation/
verification must not execute a project-writable cached verifier program or
bootstrap the compiler. If online fetch uses Lykn, embed its no-import/no-macro
source in the binary, compile from that trusted in-memory source with existing
`compile::compile_source`, and pipe generated program bytes directly to Deno
stdin. Do not execute helper JS loaded from target/cache. Fetch process has
only jsr.io network access, no filesystem/env/run grants; native Rust owns the
response bytes, checksums and destination paths. No online helper runs offline.
Production fetch accepts a host-selected finite AbortSignal timeout (normal
request30seconds), checks HTTP status, catches/logs terminal rejection and
exits nonzero; Rust adds the selected command/pin/file context. Native host
process deadlines/output bounds/reaping remain required in the S02 recipe;
no timeout is imposed on the provider's ordinary foreground execution.
Actual compile_source_inner uses native reader/resolver/classifier/analysis/
emitter/codegen; expander::expand returns before spawning Deno when no macro/
import-macros directives exist. This is owning-source support, not a completed
implementation proof. S02 tests must witness cold-cache offline independence
and helper/cache tampering boundaries before acceptance.

Actual pinned Deno2.9.6 flag check during preparation: `install --entrypoint
--no-save` fails1 because the flags conflict. Corrected `install --entrypoint
--no-config --node-modules-dir=none --lock=<owned-file> jsr:@std/path@1.1.4`
succeeds0 into an owned new DENO_DIR/lock, downloading exactly two JSR packages
(@std/path1.1.4 and its locked @std/internal1.0.14), zero npm. The same invocation
with --frozen-lockfile --cached-only succeeds0 without network-enabled tool
access. A separate owned cached-only CI=true invocation also creates its named
lock and succeeds0; no forced frozen=false flag is needed on this toolchain.
No source/project config was written. These are native interface checks, not
plugin/publication/full-gate evidence. Original rejected combination remains
an author-readiness observation rather than an instruction for S02 to repeat.

Stage preparation in owned ignored `target/lykn/plugins/` directories. Derive
stable cache identity from exact package+version+manifest digest. Record/verify
the raw `<version>_meta.json` SHA256 in the same consumer tool-lock, then
each fetched package file against the manifest checksum/size before exposing
it. Public JSR protocol serves version metadata, normalized exports and file
manifests; no package-management API/credentials or provider code evaluation.
The existing pinned @std/assert1.0.19 raw metadata hashes exactly to the
eaada96e… integrity recorded in the source deno.lock (native control verified).

Materialize package files with preserved relative structure into the owned
prepared package root, and prepare the Deno graph from the selected LOCAL
compiled entry using those actual published specifiers. The native root
manifest digest binds that copy; the nested Deno lock binds transitive imports.
Do not run remote URLs then pretend import.meta.url is
a filesystem path. This makes declared own-package assets work with ordinary
`new URL(relative, import:meta:url)` and explicit consumer read grants. The
native Deno graph caches dependencies using their actual published specifiers.
No arbitrary transitive-package data-file virtualization promise is added.

Only after all descriptor/code/assets/selected graph/lock checks succeed,
publish the immutable validated cache generation by rename, then atomically
replace the single committed lock. That final lock rename is the sole commit
point. A lock must never select an absent or incomplete generation. Retain old
complete generations: failure before lock rename leaves the previous lock and
its usable generation intact; a newly published unselected generation is safe
unused cache, not committed preparation. Reuse an existing generation only
after native verification, never overwrite a usable generation in place.
Use an exclusive preparation guard for cooperating Lykn writers,
and recheck relevant input pins/prior lock immediately before replacement;
an observed conflict fails without overwriting it. Manual external edits must
not race that commit; no filesystem compare-and-swap across arbitrary editors
is promised. On precommit failure,
previous committed lock and previously complete generation remain usable;
partial staging is never selected. Offline preparation/invocation never fetch:
missing/corrupt bytes fail closed. Frozen online preparation may acquire missing
bytes only at locked integrity; a present corrupt generation fails2 with its
named path rather than overwriting it or silently selecting other bytes.
Keep raw manifest/host runtime inputs separate from the package-file subtree;
verify its exact file inventory as well as listed checksums, rejecting symlinks
or extra unverified files. A cached 'verified' stamp cannot authorize bytes.
Repeated preparation preserves existing transitive lock choices and does not
refresh them merely because online access is available; a changed root pin/new
entrypoint is an explicit preparation input. An entrypoint absent from the
prepared-key record requires prepare even if the root package is already cached.
An unchanged resulting lock is not rewritten, preserving its original bytes;
frozen/offline preparation never commits a lock change at all.

Commit-outcome refinement from an actual CDC filesystem control at2cddb17e:
preopen fallible parent-directory resources before the sole lock rename.
Failure there is precommit and must preserve previous lock bytes. Rename itself
installs the new verified state; any remaining parent fsync failure afterward
is committed-but-durability-unconfirmed, not an uncommitted preparation failure.
Represent that phase explicitly and report nonzero2 with an unmistakable
committed-state diagnostic naming the installed tool-lock and unconfirmed
durability. Do not silently ignore it, claim unchanged bytes, or roll back:
after the commit point another reader can already observe/use the new state,
so a compensating rename would create another transition and could overwrite
subsequent work. This preserves atomic verified selection, without claiming
power-loss durability after a failed sync. No blanket 'all failed prepares
leave the lock unchanged' applies across that commit point.

Invocation validates selected alias/pin/export/descriptor and prepared integrity,
extracts the consumer-owned Deno lock into ignored runtime inputs, then runs
compiled local JS with frozen/cached-only resolution, its explicit tool lock
and --no-config; no publisher permission sets/tasks/workspace overlays activate.
Runtime args remain consumer-owned Arc01-normalized flags, exact native argv,
consumer cwd/original cwd, actual current_exe LYKN, five-field v1 context,
inherited I/O/environment and numeric exit behavior. Package preparation,
preflight and execution explicitly select one host-owned DENO_DIR under the
consumer's ignored target/lykn/plugins tree; this documented package-specific
exception prevents ambient DENO_DIR from selecting a different graph cache.
The same package processes (including the online fetch helper) also set
DENO_NO_PACKAGE_JSON=1 to disable automatic package.json resolution. Other
inherited environment and Arc01 local adapters retain their contracts.
No implicit asset read,
env/net/-A grant or publisher macro/source recompilation. Spawn/wait/nonnumeric
remain named1; configuration/preparation errors2; numeric child status preserved.

Before provider execution, use the native entrypoint graph preparation command
with cached-only/frozen/no-config and the owned lock/cache to validate that the
statically discoverable selected graph is actually available. It performs no
provider evaluation and
cannot acquire missing modules. A missing/corrupt graph is a named preparation
error2 with the command/prepare hint, rather than a misleading provider status.
Tool spawn/wait infrastructure failures remain named1. Provider permission
failures after execution starts are the actual child's numeric status, not
rewritten as configuration errors. No compiler or online fetch helper runs on
this invocation path. Runtime provider network I/O remains solely subject to
explicit consumer grants; cached-only concerns module acquisition.
Computed dynamic imports are resolved only when evaluated; preflight cannot
promise to enumerate them. A missing computed import after provider execution
starts remains the actual child's numeric failure, while frozen/cached-only
still prevents acquisition. Do not prohibit that existing language feature or
claim a complete dynamic graph was prepared merely because preflight passed.

Package-specific conflict rule: Arc01's shared RunRuntime accepts frozen=false
for ordinary local runs, but package registration runtimeArgs must reject that
weakening statically (indexed/named configuration error2, no preparation).
Redundant frozen=true/cached-only settings normalize to the single host-owned
strict setting; never forward contradictory duplicates or depend on ordering.
This does not change Arc01 local-provider policy. A literal --frozen=false
in the provider command TAIL is ordinary exact argv after the script, not a
host flag, and must still be forwarded. S02 tests prove both cases plus unchanged
lock bytes/no network acquisition on the rejected or frozen invocation path.

Before final publication approval, S02 extends the still-unpublished fixture
with diagnostic command modes for native argv, the five context fields, actual
LYKN/current executable, consumer cwd and numeric child exit. Its CLI-only
external dependency remains distinct from the pure default library export, so
warming only `.` cannot satisfy the offline selected-graph oracle. This is S02
example/test scope, not an extra S01 acceptance condition. Final payload review
and publication authority follow those changes; a published version cannot be
treated as an editable fixture.

Local native protocol/integrity/process tests may use owned fixture bytes, but
must identify that population honestly. No public-registry body silently returns
or becomes ignored while its wrapper is reported as a successful witness. The
actual public JSR artifact and separate consumer sequence are an explicit S02/
arc gate, pending until separately authorized creation/publication and actual
receipts. Local full-gate success before publication does not close that row.

## Reversible local override — S03 binding

Public `lykn plugin link NAME PROVIDER_PROJECT [--runtime-arg=ARG...]` and
`lykn plugin unlink NAME` own `lykn.plugins.local.json` with this strict shape:

```json
{
  "version": 1,
  "commands": {
    "fixture-tool": {
      "project": "/absolute/local/provider",
      "runtimeArgs": ["--no-prompt", "--allow-read=/absolute/local/provider/target/lykn/build/plugin-fixture/templates"]
    }
  }
}
```

Resolve caller-relative project input from original cwd and store its canonical
absolute root (valid UTF-8 required by v1 JSON, no lossy conversion). Record keys
are exact registered command names. V1 has no plugin-command aliases; an imports
dependency alias is a pin key, not another spelling of NAME. Core aliases remain
reserved. Preserve unrelated records, atomically update, reject malformed existing
state/unknown fields rather than discard them. Existing core `lykn link` and
project.local.json remain separate and usable. S03 is not assigned until S02
acceptance; this is its near-assignment public contract refinement.

Optional runtimeArgs is an explicit consumer-owned replacement, never a merge
or provider permission request. Omission uses committed registration arguments;
an explicit array (including empty) replaces them. Re-linking without the option
clears a previous local replacement. Validate the entire file's structural
schema; parse selected stored arguments before honoring them and replacement
arguments before link writes through the accepted runtime parser/strict policy.
Unlink can remove a structurally valid record whose arguments/provider have
become unusable, without executing or preparing that provider.
Unknown/weakening flags fail2 before mutation or provider execution. Relative
grants retain consumer-root cwd meaning. Link never infers a grant from the
provider path; local asset denial and explicit narrow success are required.

Select an applicable override before remote cache/lock/preflight requirements.
Override applies only to an explicitly registered package command, must select
the same package identity and admitted export, and validates the local source
descriptor against code/assets before execution. Reuse accepted Arc01 source
provider preparation with provider-owned config/imports/overlay/lock; do not
compile consumer or grant provider requests. Keep the local provider's accepted
environment/config policy; do not apply remote package no-config/DENO_DIR policy
to this source branch. Local version need not duplicate
the committed remote version; matching identity/export/descriptor+code is the
contract. Broken/missing/incompatible override fails named2 without remote
fallback. Selected source build failure preserves its real failure behavior.
Unlink restores the exact committed pin/lock/cache behavior without mutation
to them; no network surprise. A source edit changes the selected output/assets
on next invocation. Unlink removes both local selection and runtime replacement;
it may remove an exact orphaned stored command after its registration is removed.
Static list/help stays unchanged and metadata-only, without local-state/Git probes.

Unlink is idempotent: a valid NAME with no record succeeds0 without provider work
or state mutation; a malformed NAME fails2. Removing the last record atomically
writes the valid empty commands object rather than requiring deletion of the
file. Empty/nonselected state does not trigger a Git probe on remote invocation.
Link requires a valid selected package registration; unlink may clean an orphan
record without requiring a currently valid registration or provider.

Before link/unlink mutation or honoring a selected override, reject a tracked
local-state file in a detected Git worktree. Detect normal Git context with
non-following ancestor .git metadata and explicit GIT_DIR/GIT_WORK_TREE/
GIT_COMMON_DIR/GIT_INDEX_FILE settings (presence, without logging their values);
any .git entry (including dangling symlink) or metadata error is detected/
indeterminate, not absence. Such context requires successful native read-only
Git worktree/tracked/ignore checks; unavailable/unreadable classification fails
named2 without mutation or remote fallback. No custom index parser or tool
installation. With no indicators, support ordinary non-Git projects without a
Git process; maintain prepared root ignore policy, without claiming verified
Git status. This is bounded to normal worktree layouts/explicit Git environment,
not arbitrary externally configured worktree discovery.
Unsafe/indeterminate Git verification is this local-state configuration error2;
the accepted package-fetch/build spawn/wait status policies remain unchanged.
Selected override use also requires effective ignoring. Unlink only needs safe
untracked status, so it can remove an override after its ignore rule was lost;
it does not recreate or require that rule as a prerequisite to safe removal.

Link validates registration/arguments/provider metadata/existing state first,
then tracked status before either file mutation. Atomically preserve/append an
anchored /lykn.plugins.local.json rule in the consumer root .gitignore, preserving
existing bytes and separating a missing final newline. Reject symlink/nonregular
ignore files. Ensure the anchored rule is last (idempotently if already last),
then verify effective ignoring in a detected worktree before atomically replacing
override state. Preserve ignore policy on unlink. A failure after ignore update
may leave only that safe rule; no two-file atomicity or reversal of user ignore
policy is promised. Cooperative writer guards/input rechecks prevent Lykn writers
from losing unrelated entries; no arbitrary-editor compare-and-swap claim.

Existing local-state files must be regular non-symlink files before parsing or
mutation; malformed/nonregular state fails2 without silently discarding entries.
For each atomic file replacement, exclusively acquire its temporary file before
arming cleanup and preopen fallible parent resources before the rename. The
local-state rename commits that selection. A later directory-sync failure is
nonzero2 with an unmistakable COMMITTED/local-state-path/durability-unconfirmed
diagnostic: the new selection is active, with no unsafe rollback. A failure of
ignore-file maintenance before state replacement leaves local selection
unchanged and may leave the documented safe ignore rule. Do not describe either
case as a transaction spanning both files or promise every nonzero result kept
all bytes unchanged. These are S03 transaction details; accepted S02 tool-lock
behavior is preserved.

## Evidence and external gates

JSR official [registry API](https://jsr.io/docs/api) defines raw immutable
version metadata/checksummed files. [Publishing](https://jsr.io/docs/publishing-packages)
normalizes dependency specifiers and supports local browser/device approval.
These primary references support protocol/design, not actual package rights
or successful publication. Actual public package+consumer and exact-candidate
Linux witnesses remain mandatory and separately authorized. Staged/loopback
protocol tests are useful negative controls, not renamed registry evidence.
