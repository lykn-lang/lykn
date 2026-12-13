# Author component check — repeated scoped permissions retain defaults

2026-12-12; future S03 design reconnaissance only, not v2 implementation proof.
CDC used the immutable copied6bf3831 host outside the active S02 checkout/lease,
SHA2566a19c62f0fd3377d965b09fac0ea7d627c801e18e89b3a6c575c05cc6e2a654e,
to compile the attached Lykn-only fixture (exit0). No handwritten JS/eval helper.

Exact subsequent native command in owned `/private/tmp/arc06-cdc-04.fFtiFH`:

```sh
env LYKN=fixture-default ARC06_SECRET=fixture-extra DENO_DIR=/private/tmp/arc06-cdc-04.fFtiFH/public-deno deno run --no-config --no-lock --no-prompt --allow-env=LYKN --allow-env=ARC06_SECRET --allow-read=cap-a.txt --allow-read=cap-b.txt cap-union.js
```

Deno2.9.6 aarch64-apple-darwin exits0 and attached cap-union.raw shows BOTH dummy
env values and BOTH owned file contents. This verifies current flag composition
for default-plus-extra env/read scopes; it does not inspect real user secrets,
change global env, grant general filesystem access or prove all permission kinds.
No S02 product source/index/build action was taken. Future v2 provider/default/
grant success-denial and declaration-acknowledgment tests remain mandatory.

Receipt formatting: precommit git diff --check flagged the final blank line in
cap-union.raw; the native console output is retained verbatim, not normalized
into a different receipt. The committed change was then independently checked
with exactly that raw-data path excluded and returned0 for all other changed
docs/helper/data. No full whitespace-pass claim is made for the raw output.
