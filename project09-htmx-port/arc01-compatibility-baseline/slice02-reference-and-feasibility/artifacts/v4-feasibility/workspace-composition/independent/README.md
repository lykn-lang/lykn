# Independent fresh-copy reproduction

The original CRC review and raw command records are retained unchanged. Its
command-record SHA-256 is ca35c551423bb6f2f641156a20a7a8c42142a86d0ed4a96a1b4e9850430c9b8c.
The source/build/dist manifest covers 115 files; the consumer/control manifest
covers 44, including the real narrow typing discriminator. Both source and
separate generated target archives are retained for reconstruction. CRC used
its independently built exact-source compiler, not the author's executable.

retained-records.sha256 is a CDC direct native hash list for all 123 original
record files plus the exact independent review. CDC archive reconstruction
verified all 115 + 44 file hashes and all 124 retained-record hashes, exit 0; logs
are in cdc-preservation/. This preserves the independent result without
pretending that a copy/hash check reruns compilation. No browser/server ran.

Three successful-IIFE stderr records are losslessly gzip-encoded because their
actual trailing blank lines fail Git whitespace validation. Original logical
file digests and retained-records.sha256 are unchanged. Decompress the .gz
copies in an owned reconstruction root before verifying original file paths;
CDC verified all124 digests after that reconstruction. No raw bytes were edited.
