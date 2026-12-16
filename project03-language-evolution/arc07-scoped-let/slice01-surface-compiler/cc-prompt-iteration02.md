# Correct the shadowing control names

Read [iteration 01](cc-prompt-iteration01.md) and the updated
[design](../artifacts/scoped-let-design.md#built-in-hygienic-expansion).
The baseline tables in native `binding.rs` and public
`reserved-words.js` include `do` as a prohibited JavaScript identifier.
For the initial native and public candidate, use `bind` and `array`
as legal source form-name shadows. Verify `do` is rejected as a binding
target, including the ordinary reserved-name diagnostic. Generated block
identity still needs protection under legal shadows.

The source pin, file ownership, accepted syntax, original scope and
gates remain in the prior two assignments. The shadowing oracle
correction requires no new implementation path. Use Lykn for authored
research helpers, scripts, orchestration, validation, evidence processing,
JSON and command construction, with the shell limited to direct
invocation and simple filesystem lifecycle. No Python execution,
fake substrate or safety bypass is authorized.
