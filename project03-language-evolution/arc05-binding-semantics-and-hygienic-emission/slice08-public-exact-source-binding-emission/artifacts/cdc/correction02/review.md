# S08 correction 02 independent writer-origin review

Separate Sol 6.2 High CDC in Autonomous Mode independently verified clean source `3d48ab52f9261772918b95a6f01b7aaa281c8eab`, tree `ebc79de6368c7ace67b3b011c48917e766273d15`, parent `5d3f0de1126bc09a4050736b9aa7014393a47bc3`, on `codex/qualified-adt-core`. Planning source is `122ccd4337951ce01f361d5dfc70f23198b7b2fd`, correction 02. The 12 named changes and both co-author trailers match the assignment. The canonical compiler, writer origin projection, state and registry files match their tracked embedded copies and staged build files. See `logs/pin-scope-mirrors.log`.

**Verdict: pass the private writer-origin feasibility checkpoint.** All three holds reproduce at the preceding pin and clear at the exact candidate. The old binding resolver stays held and dormant. All seven final PI rows remain open.

## Public namespaces

The independent Lykn harness imported all six declared `jsr:@lykn/lang` subpaths using Deno's local workspace resolution at each pin. Accepted S11 and candidate namespace inventories are equal byte-for-byte. The held pin's compiler subpath includes `hasOwnWriterHead`, `ownWriterHeads` and `projectWriterOrigins`. The candidate compiler subpath returns S11's exact five names, and the root returns its exact six names. The three new module filenames each receive Deno's `Unknown export` rejection when imported as a package subpath. See `logs/*-jsr-namespaces.log` and `logs/private-jsr-*.log`.

## Re-export and local export

The real re-export path `[1,2,1,1]` records `data` in the candidate and `value` at the hold. The actual local export path `[2,1,1,1]` records `value` at both pins. The emitted module consumer reads remote and local values `41 8` on both. Compiler dispatch consumes the same operands and writes the same JavaScript. See `fixtures/reexport-origin.lyk` and the paired writer and consumer logs.

## Default identifier cardinality

The valid `function value(undefined = 41)` produces two identical binding origins at the held pin and one candidate record at source path `[0,2,0,1]`, ESTree path `[body,0,params,0,left]`. One real body read remains a value origin. Deno prints `41` at both pins. The prior replay and current focused tests preserve further distinctions between genuine shared atoms, deliberate ICU repetition across distinct AST slots, and copied identifiers in synthetic async result paths.

## Ordinary writer and identity preservation

Each of 31 raw fixtures compares normal candidate JavaScript, normal held parent JavaScript and opt-in JavaScript. Each per-form normal candidate ESTree also matches its held parent and opt-in counterpart. The retained held snapshot independently matches S11 on those checks. Projection repeats are stable and the caller input survives. Twenty-eight fixtures execute at both pins and the three intentional baseline syntax failures retain their statuses. Two strict S11 Source inputs and their fragment compilations match the held parent byte-for-byte and its candidate emitted programs produce `[ 7 ]` and `8`.

The candidate keeps origins on copied async declarations, value references and branch positions. Compiler-generated `undefined` and unbox identifiers remain without ordinary origins. Scoped identity controls reject branded expanded invocations, unfinished host references and completion atoms, preserving each brand. A same-spelling ordinary atom is traceable. An active legacy backend invocation remains unconsumed by the trial clone and compiles normally on the actual requested route afterward.

## Delivery gates

| Check | Independent result |
| --- | --- |
| Focused origin and held-projection Deno tests | 33 passed |
| Existing focused S11 and public product cases | 61 passed and six steps |
| Scoped Deno lint and check | Seven-file lint and check both exit 0 |
| Full `make check` | Exit 0 with 1,625 corpus cases, 73 steps, 482 docs, Rust workspace tests, Clippy and formatting |
| Targeted cold M6 | One Rust test, 84 Deno cases and six steps, 18 canonical/embedded/materialized byte comparison receipts |
| `make check-cited-paths` | Exit 0, 64 documents and 601 historical citations |
| `make bundle-size-check` | 51,519 gzip bytes under 81,920, fixed baseline 27,630, existing astring/esbuild condition warning |

The independent full and targeted runs used scratch-owned Deno, XDG, temporary and npm directories, with copies of the established Deno npm and remote dependencies. Targeted M6 starts with the existing test's asserted cold embedded compiler materialization. It now includes the three internal files. All sessions are terminal. No source, planning, integration or release action was taken.

## Replay details

Recreate the `s11/` and `held/` trees from `git archive` with their `project.json`, `deno.lock` and `packages` at the accepted S11 and held parent pins. Retained Lykn source harnesses compile with `target/release/lykn compile FILE.lykn -o FILE.mjs`. Launchers use `deno run --cached-only --no-prompt --deny-net --config project.json` and shell permission flags in their respective scratch scope. Repoint the absolute scratch paths in each launcher as needed. The two exploratory `deno info --cached-only` attempts failed because that subcommand rejects the flag. The adopted `deno run` probes enforce the cached-only boundary and resolve the equivalent package paths. The first package-negative launcher used reserved binding name `private`; renaming that local to `private-module` produced the actual Deno negative receipts. All authored harness logic is Lykn. No Python execution or handwritten JavaScript helper ran.
