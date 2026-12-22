# S06 package-stage CRC addendum

Preserves `/private/tmp/s06-iteration01-package-stage-crc.md` unchanged.

Clarification on attempts: the real dist recipe had an initial EPERM exit 1 and an identical narrowly escalated retry with exit 0; the successful `/usr/bin/make check` also performed its own build. “No duplicate build/dist/Make” in the CRC means no additional repeat was run after those recorded attempts to repair or replace the evidence. It does not omit the initial failure, retry, or Make's build. The shared build-tree overlap remains disclosed.
