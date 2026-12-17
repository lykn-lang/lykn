# D03 direct-call baseline and normal entry points

Source compiler `c8a04caa935fd204d65bfac46937c9c304b0217c`,
`codex/s11-local-qualified-adt` in the assigned managed `0.6.x`
worktree. Deno 2.9.6. All examples use the actual Lykn compiler,
real emitted artifacts, and a Lykn-authored [process replay driver](witnesses/d03-public-replay.lykn).

On D01, native check, checked compilation, stripped compilation,
public Source, and the browser compiler admitted each of these:

| Witness | Actual baseline | D03 contract |
| --- | --- | --- |
| [Zero call](witnesses/d03-zero-call.lykn) | Compiles | Report the invalid call of `Label:Absent` through its alias. |
| [Short call](witnesses/d03-short-call.lykn) | Compiles | A one-argument call to two-field `Pair:Both` fails. |
| [Long call](witnesses/d03-long-call.lykn) | Compiles | A two-argument call to one-field `Label:Text` fails in strict Source. |
| [Macro alias miss](witnesses/d03-call-invalid.lykn) | Compiles | Only the occurrence under `Author` misses `Text-case`. |
| [Escaped call](witnesses/d03-escaped-call.lykn) | Compiles | Keep top-level and nested explicit escape descendants out of Source diagnostics. |
| [Spread call](witnesses/d03-spread-call.lykn) | Compiles | A known fielded case with spread remains outside fixed-arity enforcement. |
| [Ordinary call](witnesses/d03-ordinary-call.lykn) | Compiles and prints `42 42 42 42` in all four emitting routes | Preserve shadowed, chained, computed, and detached calls. |
| [Admitted owned cases](witnesses/d03-call-valid.lykn) | Compiles, including forward owner and builtin-spelled qualifier | Keep emitted output byte-identical. Runtime namespace belongs to later activation. |

Native `lykn compile --no-strict` accepted the long-call witness.
In a single Deno process per primary public entrypoint, the replay
driver compiled the macro-free ordinary control, then the strict
long-call input, then the first control again, and finally the lax
long-call input. Both public and browser wrote `strict accepted` and
`lax accepted true`; the repeated emitted code matched the separate
baseline compilation bytes.

An initial driver run used the macro alias inputs, both defining
`d03-construct`. The second compilation failed with
`duplicate macro definition: 'd03-construct'`, and recompiling the
first source failed with that same error. Each input compiles
successfully in a fresh process. Both public entrypoints reproduce
this baseline macro environment behavior before D03, independently
of owner resolution. The targeted owner recovery control uses
macro-free source. The two competing macro occurrences remain
tested in one real source expansion.

## Real compiled workspace routes

Two one-package temporary workspaces used root `project.json`
`{"workspace":["./packages/call-fixture"]}` and member `deno.json`
`{"name":"@fixtures/call-fixture","version":"0.0.1","exports":"./mod.lykn"}`.
The member's `mod.lykn` was an exact copy of either the ordinary
control or the long-call input. The actual `lykn build` and
`lykn dist` both accepted both on D01. The ordinary built and
staged `mod.js` ran in Deno, each printing `42 42 42 42`.
Staging remained local. Fresh output directories will distinguish
newly accepted output from cached pre-D03 artifacts.
