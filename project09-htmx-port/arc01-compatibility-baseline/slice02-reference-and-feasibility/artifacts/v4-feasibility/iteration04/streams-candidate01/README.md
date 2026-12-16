# Rejected iteration04 stream freeze

The original 54-entry manifest is
2ffe99c50913da72977b7f9b0828a7394ff4c13924b1444f4305b6e9d3e36239.
No stream server/browser ran. The consolidated independent report is retained
verbatim, SHA-256 1d2a23ca3278a348a9666efca65dacba3e0031da3e5c8087199e7a61d8609ed3.
HF-01 Sentinel C is blocked; accepted HF-02 native candidate03 is separate.

This packet retains all 12 exact surface/config inputs and original manifest;
generated build/dist outputs stay in the original owned target paths.
source-inputs.sha256 paths are relative to source-workspace. The original
manifest mixes workspace-relative and external absolute paths and verifies
from its original source-workspace cwd. Its entries all matched independently.
CDC first ran it from the parent root, giving 49 missing relative paths, then
corrected cwd and verified all 54 exit 0; that was a CDC path mistake, not byte
mutation. The CC final's undated root was also a transport typo; the real root
is /private/tmp/lykn-p09-v4-s02-streams.iteration04.20261216.

The CC reported successful source fmt/check/lint/build/dist and Deno server/
observer/classic checks after cleaning stale owned outputs. Those command
claims are attestation; the independent review was static and final full
workspace reproduction remains due. Browser-origin ESM checking remains a
real served-route task, no fake mirror or generated edit. Current dotted HCON
is valid: CDC's stale brace-JSON claim was retracted and is no candidate defect.
Further correction is isolated under iteration05, preserving these first bytes.
