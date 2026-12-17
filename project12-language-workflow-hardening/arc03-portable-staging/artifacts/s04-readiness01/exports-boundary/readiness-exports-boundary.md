# Missing/default exports: bounded S04 baseline lookup

2026-12-17 parent-requested additional lookup. Immutable source
`8510de1eae6b72c888e7b26dcd583d61675cd5b6`; same retained immutable
`target/tool/lykn`, SHA256
`e4fa2e300f3c43c51407c62af1fec84eca2943adbd465a1cbcd36d03f046faec`;
same Deno2.9.6 and own DENO_DIR. All Lykn/Deno calls used the exact restricted
PATH documented in readiness.md. New native `which npm node` exits1, empty
`target/logs/path-exports-boundary01.log`. No mutable product/source/Book/
planning/ref/index reads or writes, full builds, prohibited executables or
dependency installation. All commands used literal tool arguments. All old
fixtures and the disclosed historical JS command-construction breach remain.

## 1. Config default and export-helper handling

Immutable source citations:

- `crates/lykn-cli/src/config.rs:399–401`: `PackageConfig.exports` is
  `serde_json::Value` with `#[serde(default)]`, yielding Null when omitted.
  Explicit JSON null is accepted as the same Value. Actual staging below
  confirms both produce generated Deno exports:null. The struct itself does
  not supply a mod.js default or distinguish omitted from explicit null.
- `config.rs:39–44`: default PackageKind is Runtime.
- `crates/lykn-cli/src/dist.rs:250–277`: `package_exports` accepts a string
  (maps to public key '.') or object with string values; null and all other
  shapes fail `exports must be a string or object`. Object handling does not
  require a '.' entry. It still validates each public key, target suffix,
  existence, containment and regular-file status before normalizing outputs.
- `dist.rs:399–405,442`: ordinary packages without plugin metadata return
  None from validate_plugin before package_exports is called.
- `dist.rs:2089–2101`: build_dist calls staged_jsr_imports only when a workspace
  member advertises plugin metadata; validate_plugin is then called for every
  package. `staged_jsr_imports` can call package_exports at909 for matched local
  workspace mappings. These existing guarded callers are not an ordinary
  package-wide default policy.
- `dist.rs:1926–1952`: ordinary Deno metadata copies PackageConfig.exports,
  including null and helper-only objects. `dist.rs:1973–2002`: npm metadata
  advertises mod.js regardless of that value.

## 2. Bounded existing fixture/caller search

Queried immutable config.rs, dist.rs and CLI tests: dist_live_outputs,
publishing_build_each_kind, publishing_cross_package, publishing_dry_run,
publishing_real_packages, npm_dependency_metadata and source_module_imports;
also publishing fixture deno.json files and packages/lib one-level package
deno.json paths. This is not a repository-wide audit or test execution.

Concrete relevant facts/callers:

- `config.rs:1084–1087`, test_parse_package_config_default_version, parses
  `{name:'@lykn/test'}` without exports. It checks the default version only;
  it is parsing coverage, not dist/default-entry acceptance.
- `config.rs:1107–1113`, test_parse_package_config_tooling_kind, parses tooling
  metadata without exports. Again parsing only, no dist or exports assertion.
- `publishing_build_each_kind.rs:84–115`,
  build_runtime_minimal_produces_correct_dist, reads synthetic
  pkg-runtime-minimal whose deno.json explicitly declares ./mod.js, then asserts
  generated Deno exports ./mod.js.
- `publishing_build_each_kind.rs:289–314`,
  build_tooling_produces_correct_dist, uses pkg-tooling, also explicit ./mod.js.
- Runtime-with-imports at134, recursive runtime source at162–182, and both
  runtime/tooling live-output removal controls in dist_live_outputs.rs:77–128
  explicitly declare their exports. source_module_imports Fixture::new at23
  explicitly declares ./a.lykn. npm_dependency_metadata Fixture::new at24
  explicitly declares ./mod.js.
- real_packages_build_dist_succeeds at publishing_real_packages.rs:45 stages
  the real workspace. Existing packages/lib deno.json files in the selected
  one-level population all contain an exports field.
- No omitted-exports ordinary dist fixture was found in this bounded selected
  population. No exports:null configuration was found by the exact null query
  over the selected files. These negative searches do not prove absence in all
  repository tests, callers or downstream projects.

Queries used git show/git grep against the explicit immutable pin. Important
negative query: `git grep -L '"exports"' PIN --
'test/integration/publishing/**/deno.json' 'packages/*/deno.json'
'lib/*/deno.json'` returned no files. An exports:null grep over the named
selected Rust/tests/config paths and same JSON pathspecs exited1/no matches.

## 3. Actual source-only producer and manual-layout consumer

Fresh `provider02` has five dependency-free workspace members, all authored
as static source metadata and Lykn only. Each has mod.lykn exporting answer42.
The helper-only member also has nested/helper.lykn exporting helper7.

Literal `lykn dist` in provider02 exits0, stages all five, retained at
`target/logs/provider-exports-boundary01.log`.

| Member | Source exports | Kind | Generated Deno exports | Generated npm main / exports |
| --- | --- | --- | --- | --- |
| omitted-runtime | omitted | runtime | null | ./mod.js / {'.':'./mod.js'} |
| null-runtime | null | runtime | null | ./mod.js / {'.':'./mod.js'} |
| omitted-tooling | omitted | tooling | null | ./mod.js / {'.':'./mod.js'} |
| null-tooling | null | tooling | null | ./mod.js / {'.':'./mod.js'} |
| helper-only | {'./helper':'./nested/helper.js'} | runtime | source object preserved; no '.' | ./mod.js / {'.':'./mod.js'} |

Generated mod.js exists in all five. The helper-only nested helper.js also
exists. No generated metadata or JS was hand-edited.

Fresh consumer06 uses project.json exactly `{nodeModulesDir:'manual'}`, no lock
override/import map/workspace. Its package.json declares the five local package
identities at0.0.1. Native lifecycle copy put the actual unmodified generated
package directories into node_modules/@readiness. This is full-copy baseline
resolution evidence, not a files-admission or npm-packing claim.

From the owned home, literal commands and fresh logs:

```text
lykn compile consumers/exports-defaults.lykn -o target/consumer06/exports-defaults.js
lykn compile consumers/helper-only-subpath.lykn -o target/consumer06/helper-only-subpath.js
```

Both exit0; logs `compile-exports-defaults01.log` and
`compile-helper-only-subpath01.log` under target/logs. From consumer06 cwd:

| Literal command | Exit | Actual output / fresh log |
| --- | --- | --- |
| lykn run --cached-only --no-prompt exports-defaults.js | 0 | generated defaults42,42,42,42,42; run-exports-defaults01.log |
| lykn run --cached-only --no-prompt helper-only-subpath.js | 1 | ERR_PACKAGE_PATH_NOT_EXPORTED for ./helper; run-helper-only-subpath01.log |

The successful program imports each package root through genuine npm-compatible
resolution. Thus the helper-only source map currently acquires an npm default
that its source and generated Deno map do not declare, while its source-declared
helper is unavailable through generated npm exports. Omissions/null likewise
currently stage and acquire a usable npm default when mod.lykn exists.

Native deno.lock inspection after both runs exits1/no such file, retained in
`target/logs/exports-defaults-lock-after01.log`. Default lock handling remains
in place; no lock suppression or frozen claim.

## Limits for parent disposition

This establishes existing behavior and the compatibility boundary only. Making
ordinary packages call the current strict package_exports helper unconditionally
would newly reject these currently successful omitted/null cases. Whether to
preserve, infer a supported fallback, distinguish configuration forms, omit a
default, or reject them is a parent/Operator design decision, not adopted here.
Helper-only maps are structurally accepted by that helper without a required
'.'; their npm default policy also remains parent-owned.

No npm/JSR registry validation, packlist/glob investigation, full source test
suite, acceptance or fresh final arc review was performed in this bounded
correction. No claim of Deno registry publishability for exports:null.
