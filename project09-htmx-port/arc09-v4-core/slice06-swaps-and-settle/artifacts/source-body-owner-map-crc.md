# S06 source-body owner-map CRC

Read-only reconciliation of `/private/tmp/s06-source-body-owner-map-draft.md` against all eight full test bodies at pinned upstream `b3ad39a947fe6ee48dd5e9958959e24964dac430` under `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/upstream/test/tests`.

## Source identities and census

Direct file hashes and lexical declaration IDs/counts matched the draft:

| Source | SHA-256 | Declarations |
| --- | --- | ---: |
| `attributes/hx-preserve.js` | `b33cc132d1c83126be3c9805e79d3b3b7a035cb5dd214e9cb004cf3cbdbd771c` | 4 |
| `attributes/hx-select.js` | `0a8fef3cc63d592817a326df06011300138d7ebacda8cc6cdb607cd439793a31` | 6 |
| `attributes/hx-swap.js` | `49143a484f440e1ab7a865ccae50c685b93d56c67bcbef911c778927e9832f6c` | 19 |
| `end2end/strip.js` | `45e68a8495c8b757df671a9252f9515f608c912161333048fa51b86e4ed5d50f` | 19 |
| `unit/__makeFragment.js` | `ba1ebc126f0eabe480b06c4872b6b33927dfb5ffc5ea32d363e8b412a36e27ba` | 13 |
| `unit/__normalizeSwapStyle.js` | `fc9ecc3716bf93fa66d43887bc49b91375bffc7e03ddd72216ce124f82a83ada` | 15 |
| `unit/__parseSwapSpec.js` | `80249c26ae53c2406629a0b6aeb37d0362e70330089dff84ee9383466db8cfde` | 16 |
| `unit/swap.js` | `c2c66de4c05cf5b392588ee0ca4215206824f7aa66f1921ca5371c27a5eb1482` | 102 |

The resulting 194 lexical declarations reconcile to 147 S06-primary, 45 S07-primary, one S08-primary, and one S03-primary. Forward IDs, reverse counts, and the draft’s separately named cross-owner assertions reconcile. No correction to the draft map is indicated.

## Body-level checks and limits

All eight full bodies were read. The ordinary strip/select/text and one-wrapper-level cases remain S06-owned; OOB, partial, and SVG strip cases remain S07-owned. The source map correctly treats helper/parser coverage separately from runtime ownership and does not turn declarations into execution claims.

This review did not run the upstream suite or any mocked suite. Mocked Fetch/prototype substitutions, skipped cases, the mocked 204 response-body construction, the always-true callback assertion, and the nonempty-task/falsy-delay RF04 boundary remain qualified as in the draft. This census is not native behavior evidence and does not close S06 rows or RFs.
