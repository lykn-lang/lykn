# Named-option Book lesson evidence

The Book candidate is `181c5c00b4c4742d9bd3e7ce71611ad0dccc2332`,
tree `2fb60c04a8e0caf13bc86c496b30a5f345367928`. The task began at
`755ac9f7ef2983b043fd3525d7660831d4e7256e`, tree
`066414effe5bc59fbf48524ac0b15ce9a62fac80`. The accepted
producer/schema source is `5af89fb9c8992387bec22dce57b3f70981d519ea`,
tree `8494919c565857d0aecac9c05b8d0f04c1605399`. The immutable
Arc01 compiler is `ee3ee6e4`, SHA-256
`761c052898fcdb17b79a45283e760dee093acbe6dc7713b2c89dcc3ed168947b`.
The native esbuild 0.25.5 pin is
`b26c07a69bc734c1661ee3180bc2a8b71ee860826a866393e94c519cda46fe1f`
from source `ea453bf687c8e5cf3c5f11aae372c5ca33be0c98`.
Root freezes the Book candidate. Independent Sol review remains pending.

## Claim and fence disposition

| Location | Disposition |
| --- | --- |
| Chapter 7, parameters | Existing four executable fences retained. The added paragraph distinguishes an ordinary runtime object argument from a macro's own compile-time syntax. |
| Chapter 15, parameter destructuring and edge cases | Reviewed typed fields, defaults and nested patterns. These remain ordinary function parameter rules. No change. |
| Chapter 30, CLI and package structure | Reviewed staging, metadata and export behavior. The lesson uses the opt-in producer and does not claim publication or alter the ordinary build. No change. |
| Chapter 33, macros | Existing expansion, explicit export and alias claims retained. Added a separate staged example using the accepted helper's required expression, finite choice and default. One existing executable fence remains. Two existing contextual skips and three new contextual skips account for all five skips. |
| New JSON and shell fences | The two JSON files and the source files were extracted from the literal chapter. The producer command was run with the pinned tools in scratch. The consumer uses the staged macro and its alias. |

The example uses `required`, `choice` and `parse-options` as
ordinary helper imports in the companion. It emits the caller expression
and the selected spelling. The default is `text`; explicit `bytes`
is also accepted. No filesystem operation or await behavior is taught.

## Results

The [literal proof](receipts/literal-proof.tar.gz) contains extracted
inputs, the Lykn-authored observer and its compiled output, staged
packages, and both emitted consumers. Native and public runs each printed
`[42,"text"]` and `[7,"bytes"]`. Four negative cases on each backend
rejected dynamic format, duplicate value, unknown key and missing value.
The native callback reported 0:0; public errors named the macro.

The complete repeated-`--docs` fence gate passed 5 blocks with 5 skips.
`make test-build` passed 15 tests. The configured mdBook HTML and EPUB
build exited 0. The [HTML](receipts/html-macros.html) and
[EPUB](receipts/epub-macros.html) chapter extracts contain the new
lesson. The corresponding parameter extracts contain the distinction.
See [source hashes](source-sha256.txt) and [receipt hashes](receipts-sha256.txt).

## Attempts

Raw logs retain the initial extraction failure outside a Lykn workspace,
the rejected `darwin/arm64` platform spelling corrected to
`darwin/aarch64`, the observer's relative import and missing import-map
failures, and the first two fence invocations. The first fence invocation
used the Book directory without a Lykn project. The second omitted the
scratch package link. The next invocation tested only the first document.
The final gate repeats `--docs` for both chapters.

The public compiler was copied from the prior Arc01 Book proof workspace.
Its existing import map and lock were reused in scratch. No compiler
source or producer source was edited. The source and rendered examples
were checked in the dedicated Book checkout. No publication was performed.
