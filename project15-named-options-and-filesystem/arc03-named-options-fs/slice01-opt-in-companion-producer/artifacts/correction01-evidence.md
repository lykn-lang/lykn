# Producer correction01 evidence

Luna 6 High CC prepared the correction against source commit
`6dc9b1f1f004ee56877bb9ac706f113aca2b7799`, tree
`aa08cf2b5a7a98771c755d6da47dfdd890d24ade`. The source commit is pending
root's freeze. Independent Sol review remains required. No source or Git
mutation was made while recording this packet.

## Frozen source and receipts

The [20-path source inventory](correction01/p15-producer-correction01-source-sha256.txt)
was checked before and after the gates. Its SHA-256 is
`c4c453ba9d182d75b43546ca98d3a615015b22840013f2ed956f1e846c3d1bb2`.
The source worktree is `lang/.worktrees/named-options-fs-producer`.
All product, test and documentation files remained frozen during the gates.
`git diff --check` passed.

| Receipt | SHA-256 |
| --- | --- |
| [Canonical check](correction01/p15-producer-correction01-make-check.log) | `42789790c7da9d9c2f470c43a2ceb098a88f12c0cbe0f9e2d26a0a35c609ea95` |
| [Cold ordinary build](correction01/p15-producer-correction01-cold-build.log) | `c6f174fe0079e0268e271781ff39a6c4ec995ce064ab26776632cbeb5659887b` |
| [Cold harness](correction01/p15-producer-correction01-cold-harness.log) | `48ab52b1f248377b50b350430a76c1d4d881f5b615eac8f4034381917db55ece` |
| [Cold fixture proof](correction01/cold-fixture-proof.tar.gz) | `293eca228ef5ea774fba7546349221fc31604d7000ba2239a5895bf42e4d747f` |
| [Earlier fixture attempts](correction01/p15-producer-correction01-fixture-attempts.tar.gz) | `6538c0bc9a19f04aaaaebb8941b1f103a57ecf7551be1f9f9ad3e8ae0c2c2bdc` |

`CARGO_NET_OFFLINE=true DENO_NO_UPDATE_CHECK=1 make check` exited 0.
The Lykn suite passed 1809 tests across 117 steps, and documentation
passed 491 tests. Rust, formatting, lint and the remaining canonical gates
also passed. The cold pinned ordinary build and subsequent harness both
exited 0. The cold workspace is
`target/companion producer tests/59703386-a5a6-4d37-b973-0e0623ee44a6`.
It contains 5 successful productions, 3 relocated native/public compile
and runtime pairs, and 23 rejected negative controls with no current
delivery. The 5 productions cover initial, repeat after an unrelated
sibling edit, helper-only change, source removal, and manifest mutation.
The relocated results are `41 42`, `41 42`, and `42 41`.

The manifest race retains the original bytes as `input-manifest.json`,
checks their digest against `manifestSha256` and the selected path against
`manifest`, and confirms the later changed manifest has a different hash.
Each shipped macro LICENSE contains the root, its own, and the shared
helper's supplied notices. The generated package metadata admits LICENSE
and macros.js. The producer obtains bundled helper identities from the
metafile, retains legal comments at EOF, and supplies per-package notices
in the distinct dist-input workspace. It never patches completed dist.
The explicit manifest declares Apache-2.0, matching the existing dist
contract. The documented scope is one cooperating producer per output
location. No general concurrency or licensing determination is claimed.

## Earlier attempts

The earlier archive retains the fixture workspaces and their available
command/producer receipts. These are separate from the final cold proof.

- `67c9f8e3-6076-4c8b-9ffa-62e8a3b1122b` reached production but the
  sandbox denied the native consumer subprocess with `Operation not permitted`.
- `b8e3f0d7-f680-4693-bae4-400e2d76939b` ran outside that sandbox.
  The compile negative hit the new canonical-entry validation before
  the intended compiler failure. The corrected control corrupts
  `macros.lykn` instead.
- `afe6ea2c-d3b2-40fd-b3f9-5d5fcd8eecfc` passed the earlier focused
  proof before additional path controls and receipt naming were finalized.
- `c2bcc0d6-42aa-435f-ba93-3e022388231f` failed while resetting a
  fixture after a symlink control. The corrected reset unlinks the
  destination before copying.

The original tool-session terminal output for those exploratory failures
was not separately redirected. The archive preserves the actual generated
receipts and workspaces, not reconstructed terminal logs. The initial
candidate and independent review remain in the existing slice artifacts.

## Replay

The pinned compiler is Lykn 0.6.0, source
`ee3ee6e42f984605b121e0e45bed2694ef76b463`, SHA-256
`761c052898fcdb17b79a45283e760dee093acbe6dc7713b2c89dcc3ed168947b`.
Native esbuild 0.25.5 is from source
`ea453bf687c8e5cf3c5f11aae372c5ca33be0c98`, SHA-256
`b26c07a69bc734c1661ee3180bc2a8b71ee860826a866393e94c519cda46fe1f`.
The host was darwin/arm64. Source identities are supplied provenance.
With the approved local paths in `COMPILER` and `ESBUILD`, run from the
source checkout.

```sh
"$COMPILER" fmt --check lib/companion-producer/produce.lykn tools/companion-producer-test.lykn
"$COMPILER" build
"$COMPILER" run --no-prompt --cached-only --allow-read --allow-write --allow-run \
  tools/companion-producer-test.lykn -- \
  "$COMPILER" "$COMPILER_SHA256" "$ESBUILD" "$ESBUILD_SHA256"
CARGO_NET_OFFLINE=true DENO_NO_UPDATE_CHECK=1 make check
```

The final source inventory includes the original slice files as well as
the correction. The source commit/tree identity will be recorded by root
after the freeze. Acceptance remains with the independent reviewer.
