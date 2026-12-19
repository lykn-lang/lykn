# Composed read validation

Exact clean source `52172fdf65165026982496114717f4fe12dfa73d`,
tree `e99c644b0a186e6317ea9a23a0e813108a7af1a4` on
`codex/named-options-fs-compose`. No source edits during validation.

The release CLI was copied to `/private/tmp/p15-compose-52172-bin/lykn`,
SHA-256 `336897eadf4849f7526fbb071da47eb53ae7056c98f5c7188f9a188a76b3b911`.
Native esbuild 0.25.5 SHA-256 is
`b26c07a69bc734c1661ee3180bc2a8b71ee860826a866393e94c519cda46fe1f`,
approved source `ea453bf687c8e5cf3c5f11aae372c5ca33be0c98`, host
darwin/aarch64. All three harnesses received the actual composed source ID.
Public compiler packages were built by the canonical gate.

- [Full canonical](p15-compose-canonical.log) passed, 1818 tests across
  121 steps and 491 documentation tests. [Cited paths](p15-compose-cited.log)
  passed for 66 documents and 601 historical census citations.
- [Harnesses](p15-compose-harnesses.log) passed for producer, schema and
  read. Read covers three fixtures across native checked, stripped and
  public paths, eight option negatives per compiler and browser refusal.
  Both frozen sync-callable cases failed with the required lexical await
  diagnostic and no emitted output, on checked/stripped native and public.
  Host tests cover all four read calls, once-only path evaluation, lexical
  Deno receiver and error identity, missing files and denied permissions.
  The source example printed `Hello from Lykn.` with its bounded read grant.
- [Cold retry](p15-compose-cold-retry.log) compiled and ran outside the
  checkout with only the relocated fs package. The emitted read program
  was 49 bytes and the independent no-library program 17 bytes, printing
  `Hello from cold package.` and `42` respectively. The package occupied
  56 KiB on disk according to du. No runtime parser import appears in the
  emitted read program. The [initial cold attempt](p15-compose-cold.log)
  lacked project.json; the retry supplied a minimal local configuration.
- [Cold proof](compose-cold-proof.tar.gz) preserves the actual harness
  workspaces, receipts and relocated package and cold source/output.
  [Receipt hashes](compose-receipts-sha256.txt) cover the raw logs and archive.

Existing unused-binding warnings remain in the harness log. Independent
review and RF disposition remain pending.
