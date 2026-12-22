# Local v2 consumer prestate

2026-12-13, immediately before the first successful local provider add. Pinned
CLI: `/private/tmp/lykn-arc06-book.fbMEeV/lykn`, SHA256
`fe89dc11219a454619fa9fdef815b5ccdc17777e9b0b0dfa1235dad87557ea8e`, version
`lykn 0.6.0`.

- Provider: `/private/tmp/arc06-s04-uat/local/test-plugin`; created by
  `lykn plugin create test-plugin --path ..` from the consumer, then edited in
  its generated source to add `GREETING_STYLE` behavior and the matching v2
  metadata request. `lykn build`, `lykn test` (after build) and `lykn dist`
  completed; the descriptor is v2 and carries that request.
- Consumer path/cwd: `/private/tmp/arc06-s04-uat/local/local-consumer`, created
  separately by `lykn new`.
- Consumer install cache environment:
  `DENO_DIR=/private/tmp/arc06-s04-local-consumer-deno`,
  `XDG_CACHE_HOME=/private/tmp/arc06-s04-local-consumer-xdg`.
- Both cache directories existed and were empty after the missing-consent
  preview. The consumer had no `target/` directory or
  `lykn.plugins.lock.json`; its generated project manifest had no plugin
  registration.
- The preview command was `lykn plugin add ../test-plugin --dry-run` from the
  consumer. It exited 2 and displayed `--grant=env=GREETING_STYLE` as missing
  explicit declaration consent. Raw output:
  `/private/tmp/arc06-s04-local-add-missing-consent.raw`.

The next command is the first successful add, using the exact consent token and
the same two empty consumer-install cache paths.
