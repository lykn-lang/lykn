# Independent release replay

See [main observations](replay.json) and [additional results](supplemental.json).
For a fresh replay, copy the [driver](../probe.lykn) and [inputs](../probes)
into scratch. Add the [four inputs](probes) to the same probes directory,
and copy [the second driver](supplemental.lykn) and [reporter](report.lykn).
Use the local release executable and Deno paths.

2026-12-20. CDC reviewer context `/root/pt02_cdc`; requested assignment
Sol 6.1/high. This record reproduces release controls, not generic-type
implementation or final design acceptance. No canonical files changed.

## Substrate and method

- Clean integrated release checkout: `/private/tmp/lykn-arc10-ship.53c52XJP/release`,
  HEAD `c2fdff160fb5e300373de03630dc3b5181bb5b9a`.
- Actual executable: `release/bin/lykn`, SHA-256
  `7464d75baa588913dc1ee91949fbf0566750aa2f45ee7e61b974b782e72585ab`.
  The other release-worktree executable has different bytes; this replay used
  only the integrated make-check executable assigned by the arbiter.
- Deno 2.9.6 from `/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/tools/`;
  `DENO_DIR=/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/gate-deno`.
  Public compiler import uses the integrated release's real `project.json`
  and built `target/lykn/build/lang/mod.js`.
- Copied the supplied 23 fixtures and Lykn runner into this fresh `cdc/` home.
  Ran native check, checked compile/run, stripped compile/run, and strict Public
  compile/run. Ran outputs with real Deno using `--no-config --cached-only`.
  Each route has its own output filename; failed compilation never executes
  a prior output. The runner's `read-count` comes from the Public `read` API;
  native reader acceptance is observed through actual CLI compilation.
- Added four independent fixtures under `probes/`, run separately by
  `supplemental.lykn` into fresh `target/supplemental/` paths.
  Raw command exits, stdout and stderr are in `target/observations.json`
  (23 fixtures) and `target/supplemental/observations.json` (four).
  `report.lykn` is a Lykn-only readable reducer. No mocks, Python or new
  dependencies. Native runner/reducer compilation emitted unused-binding
  warnings; execution completed with exit 0. Individual failures remain recorded.

## List return annotations

Every case below passes native check and all three compilation routes.
`active` means the source separately uses `Option:None`, activating its
qualified owner. `inactive` has no qualified Option use. In all cases,
`Option` is the existing nongeneric declaration with numeric Some payload.

| Fixture | Annotation and returned value | Native checked | Native stripped | Strict Public |
| --- | --- | --- | --- | --- |
| return | list annotation; `Option:None` activates owner through body | returns None | returns None | returns None |
| return-number | `(:Option :number)`, inactive; 42 | returns 42 | returns 42 | TypeError, expected undefined |
| active-list-number | same list annotation, active; 42 | returns 42 | returns 42 | TypeError, expected undefined |
| foreign-tag | list annotation, inactive; `Other:Wrong` | returns Wrong | returns Wrong | returns Wrong |
| active-list | list annotation, active; `Other:Wrong` | returns Wrong | returns Wrong | returns Wrong |
| inactive-list-unbranded | list annotation, inactive; `{tag:Some,value:wrong}` | accepts object | accepts object | accepts object |
| active-list-unbranded | list annotation, active; same unbranded object | accepts object | accepts object | accepts object |
| return-named | `:Option`, inactive; 42 | TypeError | returns 42 | TypeError |
| foreign-named | `:Option`, inactive; `Other:Wrong` | returns Wrong | returns Wrong | returns Wrong |
| active-named | `:Option`, active; `Other:Wrong` | TypeError | returns Wrong | TypeError |
| active-named-unbranded | `:Option`, active; unbranded wrong payload | TypeError | accepts object | TypeError |

The first row is positive execution but cannot establish generic support.
Native `crates/lykn-lang/src/classifier/forms.rs:2790–2804` constructs a return
annotation only for a keyword, otherwise silently returns `None`. Emitted
`target/active-list-checked.js` returns `Other.Wrong` directly, with no
return check. The named control emits the authenticated Option owner check.

Public `packages/lang/classifier.js:1178–1182` retains the first return
clause node without requiring keyword shape. Its list has no `.value`;
`surface-helpers.js:1304–1315` receives undefined as the type name, and
`:1427–1440` emits its tagged-object fallback. Generated Public output
therefore rejects 42 with `expected undefined` while accepting wrong-owner
and unbranded tagged objects. Explicit owner activation does not repair this
malformed annotation path.

This is a release annotation-shape validation defect/divergence and an
implementation receiving obligation. Do not describe list return syntax as
rejected uniformly or as currently implemented. Structured annotations need a
common validated type-expression path across both compilers before teaching.
The inactive named-owner fallback is distinct existing behaviour, not evidence
that the list correctly resolved its owner.

## Other controls and design implications

- `current`, `group`, `destructure`, and `user-the` print 42 through all
  execution routes. `the` already works as a user function; any new ascription
  must preserve resolution-aware shadowing or explicitly document migration.
- `missing` rejects incomplete owner-family matching on all compilation routes.
  `field-count` rejects a second value argument to Option:Some on all routes.
  Type application must not smuggle type arguments into ordinary value arity.
- `header`, `application`, `field`, `parameter`, and `group-application`
  are read by Public but rejected during compilation by both implementations.
  Existing bind grouping and destructuring are real compatibility controls.
- `bare-keywords` prints `["Result","number","string"]` on all routes.
  The supplied `keyword-data` control compiles but fails with `ReferenceError:
  quote is not defined` on every route; it is not a successful quotation control.
- `bracket` uses `:Option<number>` as one keyword and accepts Other:Wrong on
  every execution route. Angle-bracket-looking text has no generic semantics.
- `phantom` with undeclared `:T` compiles but rejects 42 in checked native and
  Public; stripped output accepts it. `inner-name` uses a genuine local owner
  named T and prints Token in all modes. Binder lookup therefore needs explicit
  lexical identity and shadowing rules, not special treatment of capital names.

No newly reproduced fact requires abandoning list-shaped proposed types.
It does require explicit repair/migration duties for malformed annotations and
the already-valid user `the` binding. Runtime success on old syntax is never a
generic-type proof. Final design review and the Operator's syntax decision
remain separate gates.

## Reproduction

From this directory, compile `probe.lykn` to `target/probe.js` with the
integrated release executable. Invoke the result with real Deno, its integrated
`project.json`, `--cached-only --allow-read=. --allow-write=target`,
and `--allow-run=` limited to that real Lykn executable and Deno executable;
pass the Lykn executable path as the sole runner argument. Set PATH and
DENO_DIR as above. Compile/run `supplemental.lykn` the same way, restricting
its write root to `target/supplemental`. Use fresh target directories for a
new observation; preserve these original JSON records. All helper logic is in
the preserved Lykn sources.
