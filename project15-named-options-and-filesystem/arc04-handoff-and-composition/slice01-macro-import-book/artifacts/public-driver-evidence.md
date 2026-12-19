# Public observer correction

The original handwritten public-check.mjs was an authoring-condition
failure. Its unchanged bytes are preserved as public-check-original.txt.
The original protocol logs remain untouched.

The replacement public-driver.lykn was compiled by the same pinned
native CLI into scratch public-driver.js, then executed with Deno
--cached-only against the immutable ee3ee6e4 public compiler archive
and its existing astring mapping. No handwritten JS is used for the
replacement. The first driver output had an extra newline from the
compiler's emitted text. Trimming that text matched the original
observer byte-for-byte. Both executions, compilation and diff exit 0.
See public-driver-receipt.log for hashes and output, including the
private-name rejection. No Book text changed for this correction.
