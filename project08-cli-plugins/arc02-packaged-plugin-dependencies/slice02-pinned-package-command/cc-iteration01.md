# S02 correction01 — native launch, preparation and public examples

Issued2026-12-09, first candidate correction of at most five. Same approved
CC gpt-6-luna/high and CDC gpt-6.1-sol/high, source/index remains CC-owned.
Review input6071664751da19cfc49657822ed5ff080410db51 plus visibility repair
e8e3ab0765d3772e78d688313e54b8787fca1f8d. Preserve current uncommitted
Clippy/docs cleanup. Original issued prompt/contract/allowlist stay binding;
no external action or publication/registry acceptance is authorized.

The canonical gate remains FAILED:607 release E0603; e8 release/citations
passed then Clippy failed. Both original logs are retained. Focused results
are attested for their actual revisions, not independent final acceptance.
Hold full replay until this grouped correction is implemented/focused green.

## R1 — preserve native launch and consumer-root cwd

Committed package.rs launch_prepared converts tail OsString through
to_string_lossy and uses current_dir(invocation_cwd). Both violate accepted
Arc01/package contracts. Pass native tail directly to Command; run provider
from canonical consumer root while the v1 invocationCwd remains original cwd.
Do not reinterpret provider tail flags. Preserve actual current_exe, I/O,
environment exceptions and numeric status. Native paths/arguments are not shell
code. Add nested-cwd process proof and a Unix non-UTF8 native-argument forwarding
oracle at the actual Command boundary (do not claim Deno strings preserve
arbitrary Unix bytes). Keep existing empty/quoted/Unicode/literal-frozen cases.

## R2 — one immutable generation shared by fresh alias transactions

Two aliases selecting the same absent package/version currently each stage
the same final digest path. Publication renames the first, then errors because
the second final path exists. Existing tests only add the second alias after
a generation already exists, so miss normal first prepare-all.

Deduplicate/share verified staged generations while retaining independent alias
entrypoint unions and Deno graphs. One generation must be published once before
the sole lock commit. Test two fresh same-package aliases in one successful
transaction, not just warm reuse. Also prove a later selected-alias failure/
source or lock conflict leaves an existing prior lock byte-identical and the
previously prepared command actually usable after restoring its original input.
No merely absent-lock rollback or cache-directory existence proxy suffices.

## R3 — failed invocation must not create a corrupt final generation

launch_prepared calls ensure_owned_dir on the final selected generation. When
the cache is absent it creates an empty final directory, then fails reading
metadata. Subsequent prepare cannot stage/rename that missing generation into
the now-present empty path. Invocation must validate existing selected bytes
without creating that generation. Missing invoke fails2 with an actionable
prepare hint and preserves absence; frozen online restoration then succeeds
at locked integrity with identical committed lock bytes. A present corrupt
generation, including missing/dangling metadata, fails closed as corruption,
rather than fetching then failing later on an existing directory.

## R4 — streamed staged acquisition and prompt output-limit failure

Current registry fetch retains body Vec values and build_generation accumulates
all files in a BTreeMap before materialization. read_bounded merely discards
excess bytes while the parent waits for child completion/deadline. This does
not implement the binding streamed staging/limit cleanup recipe.

Keep bounded metadata in memory, but stream each file into its owned new staged
file with native count/hash verification. Avoid whole-package accumulation and
whole-file reads for native file verification. Notify the parent on stdout cap
or reader/write failure so it promptly kills/reaps and joins all workers; do
not wait the ordinary deadline while draining an endless oversized producer.
Keep bounded stderr draining/truncation and nonblocking deadline supervision
of stdin. No provider foreground timeout or descendant-supervision expansion.
Small private native API changes within the existing allowlist are ordinary
implementation detail, not permission to add a backend override or skip checks.

Use meaningful overflow/read-error/deadline controls: cap failure must be
distinguished from deadline, with the owned child reaped and workers joined.
Retain short-file, wrong-size/hash, interrupted acquisition, prior-lock safety
and actual helper transport controls. All authored fixture programs remain
Lykn; native Rust harness is allowed. Do not invent logs for uncaptured trials.

## R5 — bind published relative imports to the verified package root

published_imports reads verified deno.json imports, but copies relative values
unchanged into runtime-inputs/imports.json. They then resolve from that temporary
directory, not the published files root. Preserve actual published specifiers
and static import metadata without activating publisher permissions/tasks/
workspace or consumer config. Rebase any retained relative import targets to
the verified package files root; reject escaping/unsafe local or file-URL
targets and ensure local targets/prefixes are within verified inventory.
Native Deno still owns dependency resolution; no new resolver/cache internals.

Test a compiled Lykn fixture with a verified relative alias/helper, plus an
escaping alias that cannot load an outside marker program. Actual JSR-normalized
registry bytes remain a separate required witness; staged alias fixtures must
not be described as those public bytes. If normalized static imports make a
map unnecessary for an actual public file, do not infer ambient config anyway.

## R6 — teach the committed lock and own-package grants accurately

Root independently identified the consumer .gitignore/README incorrectly
ignoring the tool-lock and granting the entire package cache. Preserve the
pending corrections: generated real lykn.plugins.lock.json is committed only
after actual publication; target/local override state is ignored. The read
grant should be the stable own-package prefix
target/lykn/plugins/packages/lykn/plugin-fixture, without duplicating0.1.0 in
runtimeArgs; the sole version pin remains imports. This is explicit consumer
config, not host-injected permission. Match guide/example/process controls.

Provider README must teach inspect/exit17/echo/watch and precise explicit grants,
with truthful pre-publication status. Normal user/project workflows use Lykn
wrappers. Keep the public payload's fixture identity/version/license unchanged;
no fabricated real lock, registry-body skip or publication claim.

## Return and gates

Repair within the original20-path candidate/allowed source set (config.rs was
also originally allowed if a shared pure boundary needs it). Preserve grouped
origins, original failures and source-inspection versus execution evidence.
No lint suppressions, weaker tests, broad updates or unrelated source changes.
Run substantive focused oracles first, commit exact paths/static LF trailers,
then unchanged canonical make check with one original capture and narrow known
network route. Commit links before committed-HEAD citations. Preserve all
warnings/populations/unrun registry/platform limits. Return exact candidate/
tree/scope/logs, not self-acceptance; all nine rows remain open until CDC.
