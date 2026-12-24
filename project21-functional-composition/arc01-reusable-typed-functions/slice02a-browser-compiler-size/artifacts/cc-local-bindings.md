# S02a local binding installation

## Readback

Read [iteration 05](../cc-prompt-iteration05.md), [plan](../slice-plan.md), [ledger](../ledger.md), [held handoff](../held-handoff.md) and the final [initialization record](../../artifacts/s02a-initialization.md). Earlier [execution history](cc-execution.md) remains intact.

`expander-core.js:4340–4368` installs inferred do and let bindings. `:5312–5348` installs checked do and let bindings. Both use `bindingNamesInPattern` from `binding.js:884`, which returns an array. The inferred do path captures unproved and payload evidence before invalidation. The inferred let path excludes explicit `:any` from finite evidence. The checked let path resolves callable aliases before checking the initializer. Installation must clear finite evidence for every shadowed site, including destructuring.

## Measurements and checks

| Checkpoint | Raw / min / gzip | Result |
| --- | --- | --- |
| Held input | 842975 / 389075 / 114751 | 63 over cap |
| Shared installer with finite boolean | 842717 / 388954 / 114726 | Exit 2, 38 over cap, 25 bytes saved |
| Finite guard inside installer | 842370 / 388728 / 114686 | Lead measurement, 2 under cap, 40 bytes saved |

The first checkpoint used expander SHA `25ad66f8ad71569c758376154749cceb636becd75c87740978d13ce382172669`. Its 62 focused metadata tests passed. The lead then clarified that the identical finite guard belongs in the installer, with a null initializer for inferred `:any` let bindings. The updated source SHA is `f75a59612b4e2a501b5f7dcd529e3556b98246e2cb80b1ba4f1f77723a2a4b86`.

Both checkpoints passed explicit embedded refresh and full `packages/lang` tree comparison. The first passed staged build. The final checkpoint was frozen before staging or functional tests. The lead measured the final pinned gate and began full verification. The unchanged astring browser-condition warning applies. The final size is two bytes below the unchanged 114688-byte cap.

The final installer receives the already inferred fact and initializer, computes finite evidence once, and returns the same binding sites for the inferred do bookkeeping. The callers retain annotation, alias, payload and effect policies. The separate three-site literal predicate experiment was unnecessary after the lead's measurement and was not performed.

The earlier native and Public/browser differences remain carried evidence for S02b, including the do-array shadow case reported by the lead. No native semantics or other modules changed. Final focused checks, matching native payload, 444 comparisons and full gates belong to the lead and independent review. No S02b work or promotion is claimed.

## Isolated final validation

The clarification to move the finite guards into the installer arrived before the first lead size measurement. The `25ad66f8…` checkpoint remains an intermediate receipt. The lead and independent CDC measured the final `f75a5961…` source.

An export under `target/p21-cc/s02a/local-bindings/export` was created from the read-only HEAD archive, current binary diff and untracked lesson. All 11 changed paths compared byte for byte with the frozen source. The complete compiler mirror comparison passed. The unchanged pinned gate, run with the source Git directory and the export as its work tree, exited 0 at 842385/388728/114686 raw/min/gzip. The raw count differs by 15 from the source measurement. The minified and gzip counts agree.

The archived `target/p21-lead/corrected/bin/lykn` at SHA `0e01614f1977b5b32e239e8c823c16a5088cb15ebb24c5535268d6516b68b035` staged only the export. `diff -qr packages/lang target/lykn/build/lang` found only the expected unstaged `deno.json` and `deno.lock`. All staged compiler files matched the final source. Ambient Deno 2.9.6 ran the 22 named suites with 212 passed, 28 steps and zero failed. No shared staging or binary was changed.

The lead's installed CLI at SHA `134c636409d976385609a366a8d92feab620b19a878ac0923cfbc1fd50e444a8` compiled the macro-hygiene fixture using a fresh absolute XDG cache and the normal Deno cache. The complete extracted compiler tree matched the export after execution. The generated program ran successfully with the expected trace. No Cargo build or materialized M6 run was performed in this isolated check. The lead owns those gates and the 444-record replay.
