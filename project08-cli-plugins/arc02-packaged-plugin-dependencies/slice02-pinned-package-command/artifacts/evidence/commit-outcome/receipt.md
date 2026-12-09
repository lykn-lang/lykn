# CDC atomic commit outcome control

2026-12-09, CDC gpt-6.1-sol/high. Clean2cddb17e release binary was frozen/cmp0
after its passing canonical gate. SHA256:
55f70b0d5a08ccd8e35aa661b4bfce8300970884685621e5266ee273e3798671.
Correspondence is supported by the completed build/clean source and copied
artifact, not an embedded Git identifier. Source/index remained CDC-owned;
no source repair or competing gate.

Owned private permission-consumer copied the labelled local payload described
in the earlier receipts; it is not an actual public registry artifact. Added
a second exact alias in its private project.json, preserving the original
tool-lock snapshot. Native chmod300 made only that owned root writable/
traversable but unreadable. Actual plugin prepare other-fixture-tool exited2;
its original redirected [diagnostic](post-rename-permission.log) says cannot
sync the consumer root, Permission denied. The login shell additionally printed
two Homebrew startup readability errors outside the product redirection; those
are incidental tool results, not reconstructed product diagnostics.

Permissions restored with chmod700 immediately afterward. Native cmp returned1:
[before](lock-before.json) SHA256562bf70f25fca08dec562e4e1a523d9fd6e6194738d50ea5ee65a391fee1e4a3;
[after](lock-after.json) SHA2560f68d1624b241cea94bc7501d1a4f981191368e41f11681bcb6b971cbe0fb40f.
The new alias record is installed. Actual other-fixture-tool exit17 then
returned17; its [original captured output](post-error-active-command.log) is
empty, as expected for that mode. The exit status is the original tool result,
not encoded in the empty stdout/stderr file. No replay solely for capture.

Thus the nonzero prepare result follows committed new state; it is not a
precommit rollback. Fresh source review independently located rename followed
by fallible parent open/sync, without tests or filesystem control. The shared
contract now requires parent preopen and an explicit nonzero committed/
durability-unconfirmed outcome for any remaining post-rename failure.
Correction03/5 implements/tests that refinement; no acceptance or public
write authority is inferred. This is a local filesystem control, not a
power-loss simulation or a complete storage-durability proof.
