# S08 nested native owner capture: CC evidence

## Source pin

- Branch: `codex/adt-native-nested-forms`
- Commit: `54de31b4bd6442c6fbba70f7d0f21a395893e0d9`
- Tree: `cb8e712f1aef68f7d54f89aaa320d8c47e508b0a`
- Parent/base: `ba2c6d8d6760b7caae99bdbf82f8a04bbb8ec7f7`
- Commit scope: `crates/lykn-lang/src/analysis/lexical_owners.rs` and `crates/lykn-lang/src/lexical_regions.rs`.
- Source/build lease was returned clean at this pin; this evidence packet was assembled in scratch afterward.

## Implementation scope

Extended the private lexical owner observer across actual executable nested regions and existing classified forms. The new coverage uses existing resolver, classifier, binding projection, lexical region, and semantic role helpers. It follows selected source paths for calls and operators, conditionals, loops, switch, try/catch/finally, raw callables/defaults, class members including static/async wrappers, async payloads, and selected default-export payloads. It keeps the existing lexical shadowing and per-role scope boundaries. Tests assert fact capture and shadow/restoration at those paths.

It does not add nested `Type` syntax or runtime nominal/case behavior, alter diagnostics or protected-host policies, or change runtime emission. Class emission consumes only the first superclass; only that source role is observed. Export names/reexports and ignored extra payloads are structural and excluded. Switch case bodies share the existing switch lexical block. The raw arrow seed is `kernel:=>`; an existing malformed sole-return arrow emission was observed at both pins and left unchanged.

## Focused checks

- `cargo test -p lykn-lang analysis::lexical_owners --lib`: 21 passed.
- `cargo test -p lykn-lang emitter::dts --lib`: 32 passed.
- `cargo test -p lykn-lang resolver:: --lib`: 40 passed.
- `cargo test -p lykn-cli --test native_semantic_preparation --test contract_predicate_lowering`: 6 passed (5 and 1).
- The first focused owner run hit an existing macro-expansion cache permission issue; an owned scratch cache retry then hit a cold npm `astring@1.9.0` DNS miss. The authorized narrow network retry passed 21/21 with caches under scratch.

## Canonical gate

- First `make check` attempt is preserved in `canonical-iteration06.log`; it failed Clippy on three `collapsible_if` lints in the changed observer.
- Those lints were corrected, and the owner focused suite was rerun (21/21).
- The exact standard-workspace `make check` retry passed. Full receipt: `canonical-iteration06-retry01.log`; terminal summary: `All checks passed (build + lint + test)`. Rust suite: 1,277 passed. Documentation run: 482 passed, 0 failed. The cited-path check is recorded in the canonical log where emitted; the result summary reported 64 documents and 601 historical citations.
- The canonical retry used the task-owned cache and the already authorized narrow network for guaranteed cold JSR fixtures. No remote repository operation was performed.

## Exact-base before/after CLI evidence

The immutable before executable was the exact-base composition binary, SHA256 `b6218d9a96ef689553e58cf158f00d8f6f0849e3e84a84b578b6babd7ae4375e`. Candidate CLI copy SHA256: `f73d587afb7468ed823a48b1073ace1f8ff77f6dc6815b04def7e9d971c0ba57`.

Typed and ordinary seed fixtures were run through check, checked/stripped JS compile, checked/stripped kernel JSON, and ordinary checked/stripped executable routes where applicable. Both before and after succeeded. Checked/stripped typed JS and kernel JSON, typed check streams, ordinary generated JS, ordinary streams, and ordinary runtime outputs were compared. Generated artifacts and runtime outputs were byte-identical. The ordinary checked and stripped executions each printed `42` with empty stderr. Typed compile warnings were the same five warnings per route, with order drift only; sorted warning files compare equal. The raw receipts and generated outputs are included in the packet.

Artifact hashes:

- Checked typed JS: `8b49b2bdb9a3d598b139750d96f3687ed866d0f6dcb84f57c6a14bc5b16999ca`
- Stripped typed JS: `1ee1ffd14ae910f12fd1b65c4ba01d515d0e120117ff3ebbb2b185fd4b737f00`
- Checked kernel JSON: `1217a3dbc40f3e0b307a050cc49f979eeaa17e38764dbf9de4f177c60de556d4`
- Stripped kernel JSON: `bd46879c6ffb2578ba48263c78899e028b41f56886a08a142a1ae682308954e2`

The seed typed fixture demonstrates analysis/artifact behavior and is not a runtime assertion of prospective owner aliases. Independent Sol review and release disposition remain separate from this CC report.
