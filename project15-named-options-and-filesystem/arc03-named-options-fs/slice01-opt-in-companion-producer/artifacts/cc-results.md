# Arc03 S01 producer evidence

## Candidate and ownership

Source candidate `6dc9b1f1f004ee56877bb9ac706f113aca2b7799`,
tree `aa08cf2b5a7a98771c755d6da47dfdd890d24ade`, in
`lang/.worktrees/named-options-fs-producer` on
`codex/named-options-fs-producer`, based on accepted Arc01
`ee3ee6e42f984605b121e0e45bed2694ef76b463`. Root committed the
13 named files. `source-sha256.txt` records their precommit contents.
No compiler source or default workspace configuration changed.

The producer takes a canonical absolute source workspace, a safe output
name, absolute compiler and esbuild paths, both SHA-256 pins, both source
commit IDs and the Deno host platform. It invalidates current delivery
before validating the remaining arguments and inputs. It snapshots regular
closed-inventory package files into a fresh build workspace, copies that
snapshot into a distinct dist input, bundles each compiled companion with
native esbuild, invokes ordinary dist, and renames the completed dist as
one unit. Command receipts, hashes and metafiles remain in the run
directory. It never patches the staged dist or installs a tool.

The supported input is deliberately limited to a workspace containing
`./lib/<name>` members with fixed filenames and empty root imports.
Source roots and files must be regular, and the bundle graph must remain
inside the fresh build. The ordinary runtime export target is validated as
a safe local JS target and the actual dist checks its existence.
The caller supplies independently trusted tool pins and source identities.
The producer verifies the binary hashes, versions and platform; it cannot
independently attest a binary's claimed source commit.

## Tools and replay

* Compiler `/private/tmp/p15-arc01-book-bin/lykn`, version
  `lykn 0.6.0`, SHA-256
  `761c052898fcdb17b79a45283e760dee093acbe6dc7713b2c89dcc3ed168947b`,
  accepted Arc01 source `ee3ee6e42f984605b121e0e45bed2694ef76b463`.
* Native esbuild
  `/Users/oubiwann/lab/lykn/lang/.worktrees/native-esbuild-controls/target/lykn/tools/esbuild-0.25.5/bin/esbuild`,
  version `0.25.5`, SHA-256
  `b26c07a69bc734c1661ee3180bc2a8b71ee860826a866393e94c519cda46fe1f`,
  source commit `ea453bf687c8e5cf3c5f11aae372c5ca33be0c98`.
  The native-esbuild-controls Slice06 results retain the Go source-build
  procedure, authenticated dependencies and platform provenance.
* Host `darwin/aarch64` in Deno's spelling. No new dependency,
  Node/npm tooling or handwritten JS was used.

From the candidate checkout root, run `lykn build` with the pinned
compiler to prepare the existing public compiler, then invoke
`lykn run --no-prompt --cached-only --allow-read --allow-write --allow-run tools/companion-producer-test.lykn -- "$COMPILER" "$COMPILER_SHA256" "$ESBUILD" "$ESBUILD_SHA256"`.
The guide gives the direct producer invocation. The harness writes a new
workspace below `target/companion producer tests/` and does not modify
the authored fixture.

## CP-01 and CP-02

The frozen run is archived in `frozen-harness-run.tar.gz`. It includes
the actual tool command receipts, generated source, emitted JS,
metafiles, packages and runtime receipts. Initial production, identical
repeat, helper-only change and source removal all succeeded (4/4).
The two separate macro companions share the ordinary helper. Both
bundles change after the helper-only edit. The relocated consumer has
only the two macro packages, without the helper or producer. Native and
public compilation and execution pass for initial, repeat and helper
change (6/6 compile/run pairs). Outputs are `41 42`, `41 42`, and
`42 41`. Both emitted scripts are inspected for runtime imports,
macroEnv and helper references. The removed package is absent from the
new delivery.

## CP-03

Nine harness failures pass (9/9). They cover compilation, missing
bundler import, actual dist rejection of a missing export target,
workspace traversal, a symlinked source, an unexpected colliding JS
file, a missing tool, a wrong esbuild digest and a wrong compiler digest.
Each seeds a stale current directory and checks that it is absent after
failure. The compile failure initially broke a macro entry. A separate
scratch control also broke the ordinary helper itself. The corrected
scratch invocation exited 1 with an unterminated-list diagnostic for
`lib/options-probe/mod.lykn` and removed the seeded current directory.
The first scratch invocation ran from the wrong working directory and
failed before entering the producer. Both logs and the actual build
command receipt are retained.

Default workspace members remain unchanged. The producer and native
tool are opt-in. The existing workspace build succeeds without invoking
the producer.

## CP-04

The named Lykn sources passed format, check and lint. The consumer
fixture cannot be checked in place because its relative `current` is
only present in the relocated proof; the harness compiles it there with
both compilers. The guide documents the exact command and a portable
relative import. The initial format-check attempt passed a directory
where the formatter expects files and exited 1. An in-place consumer
check in the sandbox failed during macro evaluation with
`Operation not permitted (os error 1)`. The relocated proof ran with
local subprocess access and succeeded.

The first canonical attempt stopped at the cited-path gate because
new source files were untracked. Root committed the candidate before the
exact-commit rerun. At the clean candidate above,
`CARGO_NET_OFFLINE=true DENO_NO_UPDATE_CHECK=1 make check` exited 0
with local loopback access. The full output is
`p15-producer-make-check-complete.log`. The Lykn suite reported
1809 passed across 117 steps and the documentation suite 491 passed.
Rust tests, clippy, formatting, source lint and cited-path checks passed.
The initial committed log copy was captured during the run and is
retained as a partial receipt. The complete log SHA-256 is
`34c1defbd91af6dec326dce1542afa761d344cd359e2c28d3f49febf51a6da93`.
`git diff --check HEAD^ HEAD` passed and the source worktree remained
clean. The canonical run did not invoke the opt-in native tool.

## Earlier harness attempts

Raw logs are retained separately. The first harness attempt failed in
public expansion on the original nested array consumer. The second
passed initial and repeat but failed after a helper edit that returned a
number instead of a syntax node. The third reached the actual dist
failure but expected the wrong diagnostic wording. The fourth reached
the symlink rejection but expected the pre-format diagnostic spelling.
The frozen run passed after correcting those fixture/oracle issues.
These attempts are historical and do not replace the final proof.

## Composition boundary

The repository root workspace contains existing packages and imports.
The closed producer cannot consume it directly. S02 must supply a small
Lykn source-input adapter that copies the authoritative
`lib/named-options` and `lib/fs` sources and metadata into a fresh
two-member workspace under target, writes its empty-import project
manifest, and invokes this producer. Relative helper imports must survive
the copy. The source-local consumer should resolve the resulting
current package explicitly. The adapter must invalidate any active
delivery before its own failure points. This composition is not yet
implemented or independently accepted.
