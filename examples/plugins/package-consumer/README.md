# Package-backed command consumer

This ordinary consumer project adds the published
`@lykn/plugin-fixture@0.1.0` CLI from the paired
[`package-provider`](../package-provider/README.md) example. The provider's
`./cli` public export becomes a command through `lykn plugin add`; its pure `.`
library export remains an ordinary package import. The checked-in `project.json`
starts with the exact root import and no active command.

The committed `lykn.plugins.lock.json` records the exact public version's
metadata integrity and prepared graph. It is example/reference state, not a
cold-install witness. The ignored `target/` package and Deno graph cache belongs
to each consumer checkout; a fresh checkout must fetch and verify the public
package before invoking it.

Run from this directory:

```sh
lykn plugin list
lykn plugin add jsr:@lykn/plugin-fixture@0.1.0 \
  --dependency plugin-fixture --as fixture-tool --dry-run
lykn plugin add jsr:@lykn/plugin-fixture@0.1.0 \
  --dependency plugin-fixture --as fixture-tool
lykn fixture-tool Ada
lykn plugin add jsr:@lykn/plugin-fixture@0.1.0 \
  --dependency plugin-fixture --as fixture-offline --offline
lykn fixture-offline Ada
lykn build
```

The installing add reuses the exact `plugin-fixture` root import, verifies public
version metadata and descriptor bytes, prepares the selected CLI graph, commits
the tool lock, and activates the manifest last. Dry-run reads bounded registry
metadata and its descriptor but writes no persistent consumer cache, package
lock or manifest; it does not run graph preflight. Offline add requires the
selected alias's matching committed pin, entrypoint and graph, a verified local
package generation, and cached Deno dependency material. A warm global DENO_DIR,
another alias, or the committed example lock alone is insufficient. Add never
builds the consumer workspace or evaluates provider code.

To try the matching provider's source without changing this package pin or
`lykn.plugins.lock.json`, link the local package and provide its required asset
read scope:

```sh
lykn plugin link fixture-tool ../package-provider \
  --runtime-arg=--allow-read=../package-provider/target/lykn/build/plugin-fixture/templates
lykn fixture-tool Ada
lykn plugin unlink fixture-tool
```

The supplied flag replaces the committed cache-file read and environment
grants for the local run. Relinking without `--runtime-arg` restores the
registration's original permission vector; `unlink` restores the pinned public
provider. Neither operation rewrites the committed tool lock.

In an ordinary non-Git directory, local selection does not invoke Git. When
Git context is detected, an unavailable or failed read-only verification stops
the operation safely. In a detected Git context, a selected state file must be
effectively ignored; the rule need not remain the last `.gitignore` line after
linking, which appends it when writing. An ordinary non-Git selection keeps
the appended-rule policy. `unlink` does not read or modify `.gitignore`, so a
strict, untracked orphan can be removed even if that file is missing, a symlink,
a directory or unreadable. An absent selection is already unlinked.

The ignore rule and selection are separate atomic writes. A failure between
them can leave the harmless ignore rule without a selection. If local-state
replacement reports `COMMITTED` with durability unconfirmed, the new local
selection is active; it is not rolled back. The tool-lock `COMMITTED` outcome
below concerns package preparation and is separate.

If package preparation fails before atomic lock replacement, the prior tool
lock remains selected. If parent-directory sync fails after tool-lock
replacement, `plugin add` returns nonzero `COMMITTED` and does not attempt
manifest activation. A new command remains inactive; an identical registration
that was already active remains active. A manifest directory-sync error after
its rename means the command is active with crash durability unconfirmed; it
does not mean the previous manifest was restored. `plugin prepare` reports its
own committed lock outcome and does not perform manifest activation.

The generated registration grants only `LYKN`, `LYKN_PLUGIN_CONTEXT` and the
exact declared asset file in its verified package generation. It does not grant
directory, network, write, run, FFI or system access by default. Local link
replaces this runtime-argument vector; the example above supplies a scoped local
asset permission explicitly. The generated cache-file grant is stored relative
to the consumer root under `target/lykn/plugins/packages/.../files/...`, so a
copied manifest and tool lock can be prepared in another consumer root with
spaces or Unicode and read that consumer's own verified asset. The consumer's
Deno config and `package.json` do not grant permissions or alter the prepared
package import map. The provider CLI preserves native arguments, current
consumer working directory, inherited stdin/stdout/stderr and numeric exit
status.

For the provider's local source authoring and staging workflow, see its README.
The local dry-run validates staged files; the consumer's package lock comes
from the actual published package metadata.
