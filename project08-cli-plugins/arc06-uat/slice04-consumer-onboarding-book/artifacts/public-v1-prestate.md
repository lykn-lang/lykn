# Public v1 consumer prestate

2026-12-13, immediately before the first public package add. This is a generated
ordinary consumer, not a hand-authored manifest. Pinned CLI: `/private/tmp/lykn-arc06-book.fbMEeV/lykn`, SHA256
`fe89dc11219a454619fa9fdef815b5ccdc17777e9b0b0dfa1235dad87557ea8e`, version
`lykn 0.6.0`.

- Consumer path/cwd: `/private/tmp/arc06-s04-uat/public/public-consumer`.
- Public install cache environment: `DENO_DIR=/private/tmp/arc06-s04-public-deno`,
  `XDG_CACHE_HOME=/private/tmp/arc06-s04-public-xdg`.
- Both cache directories existed and were empty after project scaffolding and
  the public `--dry-run` preview (the recorded `find ... -mindepth 1` commands
  returned no paths).
- The generated root `project.json` existed and had imports for the ordinary
  project workspace and standard `@lykn/lang`, `@lykn/testing`, and `astring`
  dependencies; it had no `lykn.plugins` catalogue.
- `lykn.plugins.lock.json` was absent. The consumer had no `target/` directory,
  hence no package generation or prepared cache.
- The dry-run command was:
  `lykn plugin add jsr:@lykn/plugin-fixture@0.1.0 --dependency plugin-fixture --as fixture-tool --dry-run`.
  It showed `./cli`, command alias `fixture-tool`, the fixture asset and its
  bounded asset read permission, and stated that it wrote no persistent cache,
  tool lock, or manifest. Output is preserved at
  `/private/tmp/arc06-s04-public-dry-run.raw`.

The next command is the first actual add using the same two owned cache paths.
