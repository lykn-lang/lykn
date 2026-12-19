# Independent companion producer design recommendation

Sol 6.1 High CDC, read-only preflight against accepted immutable source
`ee3ee6e42f984605b121e0e45bed2694ef76b463`. Reviewed the draft
`named-option-design.md`, existing build/dist/package ownership and payload
selection, current root workspace, and actual source/example/doc gates.
No mutable task-source build, source/Git edit, dependency installation or
network operation was performed. No reviewer source/build lease is retained.

## Recommendation

Choose a **bounded opt-in Lykn-authored producer workflow**, shared by
`lib/fs` and independently authored macro companions. Use existing
`lykn build` and `lykn dist` in fresh generated workspaces under `target/`,
plus the explicit provenance-verified native esbuild 0.25.5 executable to
make each companion a self-contained script. Defer general compiler build
metadata/native-bundler integration until multiple real producers expose a
stable need. It is not necessary to make the first fs package usable.

This must be a supported, documented producer command, not a sequence of
manual edits. Author all orchestration/config construction in Lykn. Treat
generated JS solely as compiler/bundler output; retain raw tool exits and
the input/compiler/tool provenance. Existing companion loading via
`new Function` needs a standalone script: retaining unresolved ESM imports
in the compiled companion is not a package solution.

## Smallest maintainable shape

1. Keep authored sources under actual package roots `lib/named-options/`
   and `lib/fs/`, not an invented `src/` convention. The helper exposes
   ordinary checked functions; schema ADTs can stay private behind those
   functions. This is a producer's compile-time dependency, not an implicit
   application runtime import or a new compiler macro interpreter.
2. The producer receives explicit compiler and esbuild paths. Verify the
   accepted compiler input and esbuild version **and executable digest/
   platform/provenance**, not just PATH lookup or `--version`. Fail clearly
   if absent/wrong. Never download an executable or fall back to npm/Deno
   bundling. A source/tool provenance record is enough; it does not require
   a new general compiler configuration field.
3. Materialize one fresh compilation workspace from a closed inventory of
   current source inputs, preserving module-relative structure. Invoke
   `lykn build`; bundle its generated companion with explicitly resolved
   current-run helper outputs. Leave free `macroEnv` registration references
   available to the loader. Do not bake author absolute paths into output.
4. Materialize a separate fresh **dist-input workspace** containing the
   admitted macro entry, generated standalone companion, package metadata
   and intended source/licence/readme payload. Invoke `lykn dist` there.
   Let dist generate its metadata/stub/package manifest; never patch files
   inside the final `target/lykn/dist` tree. Separating dist input from
   compilation output makes source/generated ownership explicit and avoids
   depending on incremental artifacts or colliding companion stems.
5. Expose one documented generated package location only after all producer
   checks succeed. Invalidate the active current-output path/readiness at
   the start of a new attempt; a failed rebuild must not silently leave an
   older successful package consumable as current. Older evidence may remain
   in separately identified run directories. No registry publication is
   authorized by this workflow.

Source-local consumers should resolve the staged entry through an explicit
local package mapping/link and run the producer first. Installed/relocated
consumers should resolve the package's existing `lykn.macroEntry` and sibling
companion. Do not point a tracked source entry at nonexistent source-adjacent
generated JS, or claim direct raw `lib/fs/mod.lykn` loading works without its
required generated companion. No generated code belongs beside tracked
authored sources.

## Existing contracts that constrain the workflow

At the reviewed source, `build_project` compiles `.lykn` and copies `.js`;
it does not bundle companions. `compile_lykn_sources` has incremental mtime
handling but still prepares/codegens current sources; this does not establish
a new helper/bundler freshness contract. Package enumeration excludes nested
`target`, `.git` and `node_modules` directories, and checks nested workspace
ownership. An isolated workspace whose own root lives under repository
`target/` is workable; relying on a nested target being copied as package
source is not.

`stage_macro_module` clears its dist directory, copies current package source,
and conditionally copies eligible built JS **only where a destination file
does not already exist**. It does not compile missing companions, require a
build directory, or prove a copied compiled artifact is fresh. It generates
the runtime VERSION stub and `macroEntry` metadata. Current-output payload
admission excludes arbitrary stale build files, but is not a substitute for
producer freshness. Therefore do not drop a bundle into a shared build dir
and assume ordinary dist will replace/check it correctly.

The root workspace currently contains five existing packages. Adding the new
producer-dependent packages to that default workspace or prerequisite chain
would risk making native esbuild a compiler-wide requirement. Keep production
proof opt-in with an explicit tool path. Default checks can still lint/check
the Lykn producer without invoking the native tool.

Documentation gates recursively extract Markdown/HTML fences, not every
standalone `.lykn` file. Selected source examples also have explicit runtime
tests, and default lint scans examples. A new fs example must therefore have
an actual producer/consumer opt-in execution gate; its mere presence under
`examples/surface` or a skipped contextual fence is not proof. Do not hide an
esbuild prerequisite inside the default documentation/canonical gate.

## Required discriminating proof

- Fresh empty-target production; actual native/public consumers of the
  relocated staged fs package, with only its declared shipped files and
  existing cached compiler inputs. Execute the read/write host behavior.
- A second independently authored macro package imports the same helper
  implementation through the supported producer API. No copied parser,
  handwritten companion or application runtime helper import.
- Helper-only change affects both new bundles; rename/delete a source or
  export removes obsolete payload. Preserve source-order/once/effects and
  complete expansion-time option rejection independently of packaging.
- Seed stale build/bundle/dist artifacts, then fail compilation, bundling
  and staging in turn. Every failure exits nonzero and leaves no active
  stale package presented as current. Never execute empty generated output
  as evidence of successful compilation.
- Missing/wrong esbuild, wrong compiler pin, unsafe relative paths, source
  symlink escape, source/output collision and unresolved helper edges fail
  before active delivery. Repeated clean runs have equivalent payload and
  exact tool/input provenance; do not use timestamp build stamps as proof.
- Inspect generated scripts for unresolved imports, author paths and unwanted
  runtime payload; verify free registration names and module-owned closure
  behavior. Run actual staged-package resolution rather than metadata-only
  assertions. Check no-library output/tool requirements remain unchanged.

The real architectural conflict is claiming transparent ordinary
`lykn build`/`dist` integration while also promising no compiler change and
no default native-tool requirement. A clearly opt-in producer resolves that
conflict. General optional compiler metadata may be a later improvement,
but needs its own stable cross-package contract, dependency/freshness rules,
tool-discovery policy, API/documentation and independent delivery gates.
