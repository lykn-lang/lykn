# S02 correction01 followup01 — package-files root integrity

This written addendum is within correction1/5. Both originally issued
cc-iteration01.md and its canonical byte-identical cc-prompt-iteration01.md
remain unchanged. No candidate reset or additional product iteration.

CDC independently reproduced a related cache-integrity gap in the e8 release
binary (SHA25678b9f67ae9cb2384213ce6e6b0aed94e2b9bad75ffbf7d6b0e6c8a1bae7bbb4a).
It copied the already-labelled local process payload into an owned private
consumer, moved generation/files to another owned directory and replaced
files with a symlink. `fixture-tool inspect` still succeeded0. Native
verify_inventory checks the generation root and descendants but read_dir
follows the initial files-root symlink without checking that root itself.

Extend R3/inventory repair to reject symlink/nonregular generation root,
package-files root and all descendants before graph/provider execution.
Do not limit the guarantee to descendant entries. Add actual directory-root
symlink positives/negatives with normal contained-directory recovery, alongside
the existing descendant/extra/hash controls. No cache verifier may authorize
bytes via a followed package-files root, even when their current hashes match.

CDC also actually reproduced R1 nested cwd and R3 absent-generation poisoning:
the former runs from nested cwd while context projectRoot remains consumer;
the latter exits2 then leaves a newly created empty final generation. These
confirm the already-issued findings, not new requirements. All probes use the
local seeded payload, not a public registry artifact. Original relevant logs
are retained in this slice's artifacts/evidence/first-review directory.

Continue the grouped correction, meaningful focused tests then exact candidate
return/captured canonical gate. Source/index remains CC-owned; CDC does not
self-repair or accept. No external publication/push/CI authority is added.
