# Arc04 — Verified adopter recipes

Status: planned; no slice open or assigned. [Project plan](../project-plan.md),
[assessment/design](../artifacts/assessment-and-design.md), [ledger](ledger.md).
Source: `release/0.6.x` at `c12e0da7373079be16b7f06a6cf45687a486242c`,
`/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`. Book: separate repository at
`28d1e050a36a82c6ee5f4fc3f08737a522fae30d`. Re-pin both before dispatch.

## Capability

The remaining adopter recipes work as taught: a generated provider is tested
through its actual dependency/toolchain, literal HTTP header names survive,
and the Book's deployment command uses supported inputs and a verified artifact.
Each recipe includes the relevant source/template/guide correction when needed
and an accepted Book update. This arc is not a repository-wide documentation
cleanup, another app implementation or another Book edition project.

## Slice map

| Planned slice | Useful result and source boundary | Actual acceptance | Required Lykn Book delivery |
| --- | --- | --- | --- |
| `slice01-provider-testing-contract` | D-2612-PTST / DX08: inspect intended testing support; verify fresh `lykn plugin create` provider and retain/change template pin only on evidence; source `crates/lykn-cli/bundled/plugin-create/.../templates/project.json`, README/tests as needed | Fresh create/build/test/dist and supported local dispatch; four named generated tests execute/pass with actual selected counts; real resolved lock/pin inspected; dependency fetch failure distinguished from incompatible tests; existing generator integration test reused | `src/part6/chapter30/4-lykn-cli.md` ordinary-provider section, `src/part6/chapter29/7-running-tests.md`: reader runs the generated test suite and understands verified host/library compatibility and lock ownership |
| `slice02-literal-http-headers` | D-2612-HDRS / DX06: consistent literal Headers teaching, source guide correction where affected; no keyword remapping | Assert content-type/CORS names and values through Headers and actual shown response helper; keyword control demonstrates intentional camel conversion; retain correct Chapter38 API recipe; no claim that old live server always failed | `src/part8/chapter37/5-routes.md`, `src/part3/chapter12/3-keywords-as-keys.md`; check consistency with `src/part8/chapter38/3-api.md`: explain language identifiers versus protocol spellings with a complete response example |
| `slice03-supported-deployment-recipe` | D-2612-BDIR / DX10: replace directory-to-single-file compile example with proven workspace or explicit entrypoint/browser build recipe; source CLI guide/example corrected if needed | Run exact documented commands from clean named input; inspect server/browser artifacts and actual relocated consumer; verify command flags and strip mode on selected route; no unproven app-deployment assertion; invoke all full-stack dependencies required by this example | `src/part8/chapter38/6-deploy.md`, cross-references in `src/part6/chapter30/4-lykn-cli.md` and `src/part6/chapter31/5-deployment.md`: explain build/stage/browser/server boundaries and give a runnable recipe |

S01 and S02 can deliver independently of Arc01–03. S03 needs accepted Arc03
staging behavior and Arc02 config/native recipe for any promised native graph;
it consumes Arc01 only where the example actually exercises those forms.
Do not delay the HTTP header correction or fresh provider checks behind the
entire compiler project. All three edit Book chapter30 or nearby navigation:
coordinate one Book writer and refresh pins between slices.

## Evidence and design limits

Current source already contains `core_created_dist_relocates_and_runs_through_public_package_link`
in `crates/lykn-cli/tests/plugin_create.rs`, including four real generated test
name/count assertions. Inspect and reuse this coverage. This audit's fresh
create/build succeeded, but fresh-cache test exited1 while loading @std/path
before the four tests ran. That is an infrastructure/dependency-loading limit;
do not label testing0.5.2 incompatible or bump it to match the host version by
numerology. An unchanged correct pin may resolve PTST with verified behavior
and an updated Book compatibility lesson.

Chapter38's directory compile failure is real, but `dist` is not automatically
a browser bundler or full application deployer. Select the actual supported
recipe before drafting its replacement. Do not hand-edit generated exports,
rename generated files to match a command or introduce a broad new deployment
plugin to conceal language/toolchain failures.

For each slice run actual commands plus relevant source checks and Book changed
fences with nonzero counts, explicit failure checks, normal HTML/EPUB and
render/navigation review. Run source `make check` for source/template changes;
Book-only corrections use applicable documented Book gates, not an invented
compiler implementation claim. Authored helpers must be Lykn; no Python execution.

Arc composition uses a fresh generated provider, literal response/header example
and the taught deployment layout under one accepted language/Book revision pair.
Project closure additionally exercises the original Mycelium HTTP workflow and
relocated staged consumer; that gate cannot be inherited from these recipes.
Return an exact revision/recipe packet to Mycelium Project07 through Duncan.
Do not message other conversations/services without instruction, or take over
Chapter39, browser DOM acceptance or Project06 renderer work.

Project02 Arc16 is the coordination recipient for all Book changes. Append the
new result separately from its historical edition acceptance. CLI plugins
Project08 retains generator conversion/design and held human UAT; this arc owns
only this provider-testing compatibility check/repair. No integration or release
authority follows from finishing the recipes.

## Version history

- 2026-12-16 v1.0: Mapped provider compatibility, literal header teaching and
  executable deployment repair with complete paired Book obligations.
