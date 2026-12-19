# Independent Book S02 CDC verification

**BA-02 and BA-03 ACCEPT** at Book commit
`181c5c00b4c4742d9bd3e7ce71611ad0dccc2332`, tree
`2fb60c04a8e0caf13bc86c496b30a5f345367928`, dedicated
`/Users/oubiwann/lab/lykn/.worktrees/book-named-options-fs`.
Independent assigned Sol 6.1 High review, 2026-12-19. No blocking finding.
No Book/source/Git mutation, release, deployment or publication was performed.
Book tracked status was clean and exact HEAD/tree unchanged before and after
the independent checks. Compared with previously accepted `755ac9f7`, exactly
two lesson files change, adding 85 lines. Both declared source hashes and all
CC receipt hashes match.

## Claims and fence disposition

| Lesson/claim | Independent disposition |
| --- | --- |
| Chapter7 parameters addition | Correctly distinguishes the ordinary runtime object/destructured argument from a macro library's own compile-time syntax. Existing four executable fences unchanged and pass. No universal keyword-argument feature claimed. |
| Chapter15 parameter destructuring and edge cases | Reviewed related typed fields/default/nested-pattern teaching in context; these remain ordinary function rules. No change necessary for this bounded addition. |
| Chapter30 CLI/project structure | Reviewed related workspace, package metadata and build/dist teaching. New lesson explicitly uses the optional standalone producer and copies accepted source; it does not claim helper publication or ordinary build integration. |
| Chapter33 generic helper/schema | Actual `required`, `choice`, `parse-options` names and relative import match accepted source. Required raw expression plus finite literal choices/default are consumer data. No fs/await policy is introduced. |
| Chapter33 companion/producer/consumer | Exact two JSON and three Lykn tutorial files independently extracted from literal chapter. Explicit manifest selects helper and shape-probe; producer emits standalone companion, consumer imports it with alias `inspect`. Native/public output and six rejection controls per backend pass. |
| Chapter33 raw identity/order/no-runtime-helper | Supported by the reviewed accepted generic helper and emitted literal program; this one-expression tutorial does not purport to test multi-expression evaluation order. |
| Five contextual skipped fences | Two pre-existing `measure`/`main` files remain covered by accepted S01 paired proof. Three new skips are companion declaration, companion implementation and staged consumer; all three executed together here. Skip counts are not represented as isolated-fence passes. |

## Independent execution

Scratch `/private/tmp/p15-book-schema-cdc` contains a newly authored Lykn
extractor/observer (`review.lykn`) and an independent `git archive` of public
`packages/lang` at immutable Arc01
`ee3ee6e42f984605b121e0e45bed2694ef76b463`. Existing cached astring mapping and
lock are reused; no dependency acquisition or handwritten JavaScript helper.
Helper and LICENSE were archived from accepted producer/schema source
`5af89fb9c8992387bec22dce57b3f70981d519ea`, tree
`8494919c565857d0aecac9c05b8d0f04c1605399`.

Native compiler `/private/tmp/p15-arc01-book-bin/lykn` SHA-256
`761c052898fcdb17b79a45283e760dee093acbe6dc7713b2c89dcc3ed168947b`.
Native esbuild 0.25.5 at
`/Users/oubiwann/lab/lykn/lang/.worktrees/native-esbuild-controls/target/lykn/tools/esbuild-0.25.5/bin/esbuild`,
SHA-256 `b26c07a69bc734c1661ee3180bc2a8b71ee860826a866393e94c519cda46fe1f`,
source provenance `ea453bf687c8e5cf3c5f11aae372c5ca33be0c98`.
Both binary hashes checked independently. Platform argument `darwin/aarch64`.

The chapter's actual accepted producer command runs successfully with the
scratch workspace, exact tool identities and explicit permissions. Compilation
of literal `consumer.lykn` succeeds. Both native and public generated programs
are exactly the two ordinary console calls (plus final newline):

```javascript
console.log(JSON.stringify([40 + 2, "text"]));
console.log(JSON.stringify([7, "bytes"]));
```

Both real runtimes exit 0 and print `[42,"text"]` followed by `[7,"bytes"]`.
No helper import or parser runtime payload appears. Six independently authored
controls on **each** backend reject dynamic `(get settings 0)` format,
duplicate value, unknown key, missing value, shifted keyword expression and
odd pair count. All six native outputs remain absent; all six public expansions
throw before emission. Diagnostics identify `preview` and the relevant option
or pair error. Existing native callback 0:0/public missing precise-span limits
remain disclosed; no better locator is claimed.

The producer was invoked read-only from its accepted source path with outputs
under scratch, avoiding its mutable build. Its helper hash remains
`3fd555bec5194ff38550c024d194aa02f86a116a08c5a83b4073d280b8401280`
and producer hash
`4e0e31485881ba77e2f7271bdbcf7e0eb39e2d0ca33bd1b858b72bfe733ddf99`.
Concurrent untracked future-fs task files became visible in that checkout;
they are outside the explicit manifest and this review and were not mutated.

## Book validation and delivery

- Pinned `lykn test --docs <chapter7/6-parameters.md> --docs <chapter33/3-macros.md> --fence lisp -- --no-prompt --cached-only`, from owned immutable compiler scratch: exit 0, two generated test files, **5 executable blocks passed, 0 failed, 5 contextual skips**.
- `CARGO_NET_OFFLINE=true make test-build` in exact Book checkout: exit 0; formatter and Clippy pass, **15 Book-tool tests pass**, 0 failures and 0 doc-tests.
- Actual configured `CARGO_NET_OFFLINE=true mdbook build -d /private/tmp/p15-book-schema-cdc-render`: final exit 0, real HTML and EPUB. Tools: mdbook 0.5.3, mdbook-epub 0.5.2, mdbook-mermaid 0.17.1. Both affected HTML lessons and actual EPUB chapter entries were inspected: helper/companion/manifest/producer examples, two results, static rejection and runtime-object distinction survive rendering. HTML and EPUB extracts and rendered output hashes are retained. No PDF or whole-Book fence claim.
- `git diff --check HEAD^ HEAD`: exit 0. Book source hashes match and final source status remains clean.

## Attempts, receipts and retrospective

Initial extraction command used the producer cwd instead of scratch and found
no script; next attempt exposed the observer's relative-import relocation.
Final observer uses absolute immutable package imports. Both failed receipts
remain, followed by successful extraction and observation. Initial configured
render failed when sandbox DNS blocked the existing Creative Commons image;
identical authorized retry with image network access succeeded. No rendering
configuration or dependency was changed. Existing unused-binding warnings are
retained. These setup failures do not diagnose the tutorial or parser.

All independent raw logs are `artifacts/cdc-*`; the compact
`cdc-literal-proof.tar.gz` retains literal tutorial files, Lykn observer,
immutable public compiler snapshot/config/lock, real producer outputs and
receipt, emitted programs, negative inputs/diagnostics, runtime receipts and
affected HTML/EPUB extracts. `cdc-render-sha256.txt` records actual rendered
outputs; `cdc-receipts-sha256.txt` inventories the independent packet. Existing
CC attempts remain unchanged.

Retrospective: treating the three contextual fences as a single staged program
is essential: isolated fence success cannot prove companion/helper delivery.
This review executes that real boundary and its negative controls alongside the
normal chapter/tool/render gates. The accepted lessons stay within generic
named options; BA-01 lexical await and future filesystem teaching remain owned
by S03. Book read/build/runtime lease released to root after these checks.
