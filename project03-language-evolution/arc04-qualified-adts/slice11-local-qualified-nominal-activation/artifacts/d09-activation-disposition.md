# Disposition of the Slice 11 default activation probe

The [treatment receipt](d09-activation-probe.md) records a scratch change to
the actual native analysis and canonical Public compiler. It shows that
annotation-only owners can reject a plain tagged value under default private
activation. It also reproduces a loss of real flat exports, a newly visible
namespace-valued alias export, and 26 failing tests in the real JS/Lykn
suite. Some failures identify owned fixture migrations. Others concern
the strict module/kernel boundary, admission of previously erased type
names, or preservation of legacy public and diagnostic behavior. The
existing failed-compilation isolation witnesses passed when reached.

CDC verified that the scratch canonical Public activation change was not
copied to the embedded mirror. This experiment establishes native analysis,
the canonical Public and browser cases reported, and the measured budget.
It does not establish treatment behavior for a fresh materialized copy of
the embedded Public compiler. The accepted D06 candidate still has exact
canonical/embedded parity.

The direct legacy case export is live JavaScript API. Native and Public
need exact export provenance to distinguish it from an ordinary function
of the same spelling. A namespace exported through an alias needs its own
S12 disposition. The existing strict kernel escape probe also needs to
distinguish qualified semantic checking inside the escape from runtime
visibility of a declaration made outside it. Keep all three cases in
the final activation evidence.

Using the real documented Deno 2.7.7 meter, earlier private checkpoints
measured 79,730 gzip bytes after qualified-call checking, 81,195 after
construction, 82,770 after qualified matching, and 84,362 after named
annotation guards. The scratch default-activation treatment measured
84,303 bytes. The release cap is 81,920 bytes. The live release's browser
compiler passed at 79,132 bytes. The subsequent two upstream staging
commits did not change browser compiler packages, lockfile, or meter.

The migration that can be verified using qualified cases against the
accepted private compiler continues. Default activation and final LQ-05
remain open for the public and kernel boundary decisions and a genuine
budget pass. The S12 JS/TS ABI, wider module ownership contract, and S13
trusted initialization work remain with their existing owners.
