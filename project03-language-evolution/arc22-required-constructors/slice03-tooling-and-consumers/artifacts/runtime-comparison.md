# S03 · Library and example comparison

Compare ac262de08cb94b4ef7b2e6f73af3fcf9d012e21a with
97cf6271a36ffea30482fdaf080bd8a2ef2de11a in separate source archives.
The release example baseline also uses the built release checkout.
The debug CLI used for the exact S03 replay has SHA-256
`deb7cf135b43faa8f1a077383b5737771acf4923ebc0f4850cd14a6020d613ef`.
The release CLI has SHA-256
`dee54ec7d1e0b1cf067fc2f9f9e672bd385ef9e21e28f93362b3588c70795269`.

## Examples

Build the source packages from project.json with the corresponding
CLI. Compile a22-s03-lead/examples.lykn to examples.js. In each root
invoke the observer with the path of the output and absolute CLI path.
For example, with observer, report and compiler paths already set, run

```sh
deno run --no-config --allow-run="$compiler" --allow-write="$report" "$observer" "$report" "$compiler"
```

Compare release-examples.json and s03-examples.json. All eight programs
returned zero and the output records match byte for byte. This includes
data-types, geometry-and-units, guessing-game, open-receipt, result-pipeline,
saved-composition, showcase and threading. The existing unused binding
warning on extracted in saved-composition is preserved. The imported
receipt example was updated and executed during S02.

## Real private Role consumer

Use the full Git archive in each case. The initial partial archive failed
because it omitted LICENSE. The passing commands followed the Local staging
section of docs/guides/19-filesystem-macros.md on each revision. The local
esbuild 0.25.5 executable was verified at SHA-256
`b26c07a69bc734c1661ee3180bc2a8b71ee860826a866393e94c519cda46fe1f`
from ea453bf687c8e5cf3c5f11aae372c5ca33be0c98 for darwin/aarch64. No new
package manager dependency was introduced.

Both producers staged named-options and fs. The read example printed
Hello from Lykn. Using only path-scoped permissions, both sync and async
JSON incrementers wrote the same JSON and retained the nested keep field.
Both revisions rejected the string n asynchronously with the finite
numeric diagnostic, exited 1 and left no destination file. Compare
fs-baseline-proof and s03-proof. The earlier first-candidate observations
used the S02b release binary and a copy of the updated examples and Role.
They are separate from the final replay.

## Diff inspection

The file inventory was checked against the final 70 paths. The Lykn
observer check.lykn compares byte sequences against an archive at 4f0a55e1
and allows only opening a :constructors group and closing it at the
corresponding depth. This provides a mechanical check, not a grammar proof.
The first intermediate audits omitted project.json and deno.lock from the
reference archive while an integration test had temporarily changed those
paths. Those changes are absent from the candidate. In wave8.log, 51
files matched by insertion alone. The other 19 needed review, including
line wrapping, fixture assertions and occurrence positions, the Rust API
example, the diagnostic repair and its tests, and the JS test imports.
No generated converter ships. See [independent review](../cdc-verification.md)
for role-specific evidence.
