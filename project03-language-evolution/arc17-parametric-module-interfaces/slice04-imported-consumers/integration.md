# Imported consumers · engineering handoff

## What makes the example work

`examples/surface/imported-receipts` defines Receipt<T> and forwards
Receipt as Bill through billing.js. The consumer constructs a Receipt
of strings, assigns it to a Bill of strings, matches Bill:Issued and
prints paid. Emission keeps the actual import binding. Checking follows
the definition, lexical parameter slots and resolved installation.
Changing the application to Bill of numbers fails even under stripped
native emission. Changing the source of the value to another installation
fails with matching arguments. Neither check can be recovered from the
runtime case token alone.

Native `check` and `compile` consume `--resolved-modules modules.json`.
Stage both producers first using `--producer-modules`. Resolution starts
beside the consumer for check and at its actual output for compile.
Compare the rebuilt JavaScript and declarations before using evidence,
including unused imports. Preserve the loader identity, including URL
query and fragment, separately from file reads. A consumer re-exporting
a typed value now retains the immediate alias and its applied arguments
in declarations. See the [declaration correction](ic02-declarations.md).

Public hosts import buildModules and compile from `@lykn/lang/modules`
or `@lykn/browser/modules`. Classic hosts use `lyknModules` from
`dist/lykn-browser-modules.js`. Supply explicit inert units and literal
edges. The host owns loader resolution, installation and byte comparison.
Keep the original product array from the same compiler instance and the
consumer's own module ID and edges. See lead/host.lykn and guide 15.
The synchronous checked API neither reads a filesystem nor runs producers.
It cannot attest what a different loader will execute. Native owns .d.ts
emission and stripped-mode checks. The ordinary routes retain local and v1
support and reject unsupported typed options before execution.

## Integration receipts

| Commit | Change |
| --- | --- |
| 8d99f841 | Guard execution and direct ordinary compilation to the supported entry |
| 8116c0f3 | Retain the exact staged subpath alongside the relocated directory mapping and respect overrides |
| f1736c9b | Opt-in Public and browser compiler, embedded mirror and consumer tests |
| c73f176c | Native adapter, applied declarations, browser builds, tests, guides 05 and 15 and surface example |
| Book 202158e and e95e09c | Chapters 16 and 34, including the second installation exercise |

The actual bundle and the measurement use the same browser expander and
host invocation adapter. The ordinary package delegates through the
exported compiler. The optional entry excludes automatic script handling.
The in-app page ran one ordinary script and the two optional entry forms
returned identical 1,123-byte output. Separate package, workspace, staged
package-name and staged directory probes passed. Each host example ran
the installed code and rejected the wrong type argument. No publication.

| Deno 2.7.7 build | Raw bytes | Minified | Gzip |
| --- | ---: | ---: | ---: |
| Ordinary | 853,004 | 394,349 | 114,624 |
| Module compiler | 911,241 | 426,382 | 124,199 |

Ordinary grew 218 bytes over the promoted producer build and leaves
64 bytes under 114,688. The optional standalone asset costs 9,575 more
gzip bytes than ordinary. A page loading both transfers both assets.
The optional entry has no assigned budget. No hard gate changed.

## Scope

Use direct declarations and explicit named forwarding for producer
evidence. Pattern matching projects the payload type. A general
JavaScript property read such as `paid:value` has no such static guarantee.
As with local values, stripping runtime assertions on an ordinary
primitive binding can remove its check. Opaque calls can also invalidate
facts. Keep arbitrary imported helper guarantees for M2. The v2
interface format does not select a runtime profile. Preserve mutable
and frozen-outer behavior per defining owner. This work adds no library
Result API, propagation syntax or general generic-function export support.
