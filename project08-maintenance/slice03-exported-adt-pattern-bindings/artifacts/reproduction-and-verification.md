# Issue #9 reproduction and verification

2026-12-13. The release baseline is
`9e67f9800a15e6747977ea5ba83a0ae389d8a4cf`,
tree `02dbbc8b81df1291dbe0128b75015da072754c43`.
Rust 1.97.0 and Deno 2.9.6 were used. The native release executable
frozen by CDC has SHA-256
`0653dde302e7efbcd5fe2928b76d2b83f614ddff14f321d0cbffa408624f0da0`.
The older native executable was built from
`641618012a3fe7b9f3d097431be9963ff621d2e6` and has SHA-256
`451f912d07331a3ac26c1de5088a85d9b6edf3c533e666bff5be35c1a0b0f7b6`.

## Original issue witness

```lykn
(export (type T (E :string a :number b)))
(func f :args (:any x) :body (match x ((E a b) (+ b 1))))
(console:log (f (E "x" 41)))
```

The unexported control replaces the first line with
`(type T (E :string a :number b))`. Each compiler emitted actual
JavaScript which was then run with the real Deno runtime. In the
public path, a Lykn driver compiled by the native CLI invoked the
actual exported `lykn(source)` API, then Deno executed the returned
module. The historical public compiler was obtained by archiving
`packages/lang` at the immutable historical revision.

| Source and route | Exported | Unexported |
| --- | --- | --- |
| 64161801 native CLI | Exit 1, `ReferenceError: b is not defined` | Exit 0, stdout `42` |
| 64161801 public ESM | Exit 0, stdout `42` | Exit 0, stdout `42` |
| 9e67f980 native CLI | Exit 0, stdout `42` | Exit 0, stdout `42` |
| 9e67f980 public ESM | Exit 0, stdout `42` | Exit 0, stdout `42` |
| 9e67f980 compiler staged by `lykn dist` | Exit 0, stdout `42` | Exit 0, stdout `42` |
| 9e67f980 staged browser compiler | Exit 0, stdout `42` | Exit 0, stdout `42` |
| 9e67f980 minified browser IIFE | Exit 0, stdout `42` | Exit 0, stdout `42` |
| 9e67f980 materialized public ESM | Exit 0, stdout `42` | Exit 0, stdout `42` |

The delivered Deno workspace contained copies of actual staged `lang`
and `browser` packages, with the normal `astring` compiler dependency.
The browser IIFE was built by `lykn build --browser` and its actual
global compiler API was invoked in Deno. esbuild reported the existing
`astring` package export-condition warning and produced the bundle.
SHA-256 of that minified artifact is
`92c2c6cfb6df3fb54c7ee7aa6543dcc3ed78a3a6f778bedd93b1b1a4e0cc7e37`.

The cold native compile ran a copied CLI from a separate working
directory with a fresh `XDG_CACHE_HOME`. A real local macro triggered
embedded compiler materialization. Its output and the issue result each
printed `42`; the resulting embedded compiler's public entry point
independently compiled and ran both original forms. Its materialized
expander matched the checked-in embedded bytes.

The native direct type registration landed before this slice in
`ead939c3`. Native `analysis::local_types::direct_type` at the release
pin obtains the declaration from `SurfaceForm::Export` before storing
local constructor metadata. The candidate protects the resulting
behavior without changing compiler implementation or payload files.

## Discriminating regression

Local candidate `1a1cb0520ea81b7576bc9bd1604023aba33d951a`,
tree `a34da68a649cd8f98d397211d2bce86194e293d9`. The only difference
between the authored fixtures is the first-line export wrapper. They
preserve the issue's unannotated direct-return match and add a guarded
match with renamed locals, reverse-installed getters, and a negative
guard control. The expected output from both is

```text
[42,["getter-text",29],["a","b"],"guard-fallback"]
```

CDC extracted the exact committed pair and ran it on the historical
native binary. The exported fixture failed at the original missing
`b` binding, and the unexported fixture printed the complete expected
line. This establishes that the new test would have detected the
reported regression. Scratch files and terminal receipts are rooted at
`/private/tmp/lykn-issue9.BunfoN83`.

## Exact candidate delivery and full gate

The candidate passes the scoped native pair and recursive control,
the public semantic-role suite, the exported native preparation test,
and the existing per-call metadata/isolation and nested/zero-field
controls. The standalone Deno public semantic tests passed
15 tests and 45 steps. The independent reviewer reproduced the live
original pair and these affected controls.

CDC rebuilt and staged actual packages from the exact candidate,
copied the staged artifacts into a fresh consumer, and compiled both
committed fixtures through the shipped `@lykn/lang` and browser module
APIs. The actual minified IIFE compiled the same pair through its
global API. Each emitted module printed the full expected line.
A copied candidate CLI with fresh `XDG_CACHE_HOME` ran the production
macro trigger, materialized its embedded payload and compiled both
fixtures with the same runtime result after the trigger's own `42`.
The compiler API imported from that cold materialized payload produced
the same exact result. Raw receipts are in the scratch
`candidate-pair/` directory. The candidate executable and browser
bundle hashes match the frozen release CLI and baseline bundle above.

The first `make check` run stopped in the existing
`generated_name_hygiene` test on the stale-binary preflight. A test-only
change moved a watched source file's mtime forward, while Cargo reused
unchanged release compiler bytes. CDC ran
`cargo clean --release -p lykn-cli` in the disposable verification
checkout, then reran ordinary `make check` at the exact candidate.
The fresh-build gate passed every phase and all 482 documentation
examples. The first run remains at `/private/tmp/lykn-9-make-check.log`.
The passing transcript is `/private/tmp/lykn-9-make-check-fresh.log`,
SHA-256 `0665f48b2418921c3620fc02063853732e4d8daadb15a33c70131812108b44cf`.

## Release integration and CI, 2026-12-13

GitHub advanced `release/0.6.x` to
`72c7e3e5140e9f0043c27ae02f8fcca3bb2a1830` with native lexical field
ownership changes before integration. The reviewed regression patch
`1a1cb052` replayed unchanged by `git range-diff` as
[`0ad98903`](https://github.com/lykn-lang/lykn/commit/0ad9890341de5350f9da662a52d8a9bd0f91ac70).
The release checkout fast-forwarded to the upstream tip and then to that
exact regression commit, tree `72c09e5992bfd121b9f856c7dc89045617dd3b8a`.

The exact integrated head passed `make check` across the Rust and Deno
suites and all 482 documentation examples. A fresh native compile and
Deno execution of each committed fixture separately printed
`[42,["getter-text",29],["a","b"],"guard-fallback"]`. Integrated gate
transcript `/private/tmp/lykn-9-integrated-make-check.log`, SHA-256
`7a6051605b5d67148ea7609768c64ad84cc97e844b2469023c766ccdc217ee88`.

GitHub read back `0ad9890341de5350f9da662a52d8a9bd0f91ac70` after
the push. [CI run 49212509957](https://github.com/lykn-lang/lykn/actions/runs/49212509957)
passed all six jobs. GitHub confirmed [issue #9](https://github.com/lykn-lang/lykn/issues/9)
closed as completed after CI.
