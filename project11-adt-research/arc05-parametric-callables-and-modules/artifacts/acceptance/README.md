# Arc05 integration evidence

The [assignment](../../cc-prompt.md) uses the current 0.6 graph. Use a
fresh scratch directory for each packet. Verify the archive with
`shasum -a 256 -c SHA256SUMS` and unpack with `tar -xzf`. The archives
contain generated JS, compiler observations, build logs, source inputs,
failed attempts and Lykn drivers. They omit build caches, binaries,
Git objects and duplicated package trees. Treat the sources and
captured data as separate from any fresh replay outputs.

## Promoted pair

[Original trial](promoted.tar.gz) · compiler `438fdc2a`, Book `d805d824`.
Unpack at target/accept-adt in a disposable checkout of that compiler.
See cc/report.md and cdc/report.md in the packet for commands, boundaries,
and staged consumer details. Regenerate prerequisites with the
[Arc20 procedure](../../../../project03-language-evolution/arc20-immutable-adt-default/promotion.md).
The independent 60 module and 50 composition observations are separate
from 12 partly overlapping open-subject controls. Keep the failing PG-07
result in the record. The ordinary JS producer is intentionally outside
the verified module graph.

The lead/census files count matching source lines. Use the actual
example, Book and guide gates to check behavior. In lead/, compose.lykn
takes the generic declarations from the runnable Result pipeline and
joins them to body.lykn with a real fs import. The first applied callable
attempt was outside the admitted body rules. An I/O retry, an unproved
property reread, an invalid try initializer and a later unproved expression
are retained. The first working string-only specimen was followed by a
numeric one. The final version captures the field once, checks its type,
then rejects non-finite values inside the Result pipeline.

Recompile reader.lykn with `lykn compile reader.lykn -o reader.js` and
again with `--strip-assertions -o reader-stripped.js`. The fs companion
must be staged at target/fs/current. To replay the already emitted
programs directly, run this in the extracted lead directory.

```sh
deno run --no-config --cached-only --allow-run=deno verify-reader.js > replay.json
cmp replay.json final-reader.json
```

Each mode reads 41 and zero, rejects a string, overflow, null, an array
and malformed JSON, and reports a missing file separately. The small
example groups several errors together. It exercises a local Result and
synchronous filesystem access only. It does not deliver the optional
packages, async composition, error taxonomy or propagation syntax.

## Correction pair

[Correction packet](correction.tar.gz) · compiler `c69dbae3` on
codex/p03-pg07-fallback and Book `34fc767` on codex/p03-pg07-book.
Recreate target/pg07 under a separate source checkout. The archived
public/parity/report.md includes the archive commands for the two
package snapshots. Rebuild the independent binary and run the commands
in cdc/report.md. The correction changes no package version or producer
profile. Rebuild all current products. Do not mix the two sets of
producer outputs.

- lead/check-01.log stopped at formatting. The next run passed after
  formatting. Public's earlier forms-only run lacked the native build
  required by its Rust controls. Use the final combined run for those
  checks. Public/report.md describes the **first** correction.
- The early browser measurement exceeded the cap. The size directory
  records experiments, including alternatives we discarded. Only the
  tracked source at the candidate pin and the repository's pinned
  comparison in lead/size-03.log determine the gate.
- lead/checked contains distinct imported statement controls. A combined
  warning stream initially led to the wrong attribution. Per-command
  logs show two warnings on the prior verified case and one on the
  candidate verified case. The candidate open case has none. Run
  `deno run --no-config --allow-run repeat.js /absolute/path/to/lykn`
  in that directory. Supply additional absolute compiler paths to
  include them in the replay. The retained run checks three binaries
  twenty times on each of two sources.
- Run `make check`, `make test-publishing`, `bin/lykn dist` and
  `make bundle-size-check` (Deno 2.7.7 for the last command). Run
  `bin/lykn check examples/surface/*.lykn` and follow the two staged
  manifests in examples/surface/imported-receipts/README.md. Follow
  docs/guides/19-filesystem-macros.md to stage the companion before
  checking the reader. Copy the seven JSON inputs and the Lykn drivers
  to target/pg07/lead for the same replay as above.
- Run `make test-build` and `mdbook build` at the Book checkout,
  `unzip -tq book/epub/Lykn.epub` and inspect the rendered lesson in
  both editions. Use the candidate CLI for `lykn test --docs` on the
  Book src directory with `--fence lisp`. Keep these local checks
  distinct from the earlier hosted deployment.
