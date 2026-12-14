# Arc07 S02 — native Rust fmt through the shared host

2026-12-14; issued under the existing whole-arc Autonomous authorization.
[Arc](../arc-plan.md), [ledger](ledger.md), current assignment [correction01](cc-prompt-iteration01.md).
Input is accepted S01/source9ff6e5f1c6759a9f2cdc261043c95e5ba782dc7e,
tree14288c6c72840a1392ffc7088abe5fed97a3826d, clean dedicated
`codex/cli-command-catalogue`. No new context/model or first-arc intake.
Final acceptedaf817e59f5b04f3d7eb35d8da866ac5ff46b3009/tree84a01a9881e323b6284004a676557cbb6a612e9c
has actual Macfullmake0/[CDC12native0](cdc-verification.md) plus exactnormal
Ubuntu6/6/native_fmt5/5 physicalcase. CLOSED8/8; [close](closing-report.md)/[retro](cdc-retrospective.md).
All source/output leases returned; no current author source assignment is active.

## Usable result and actual source

`fmt` is the first genuinely registered statically linked Rust shipped
provider. Core check/compile/run remain tightly bound; ten other roots retain
explicit Legacy bindings for Arcs08–10. Root/nested help, aliases, third-party
providers and ordinary formatter behavior remain. No book/Arc08/UAT work.

Current main155–168 declares Fmt; main413 routes it centrally; main653–700
implements its file loop. Host229lines owns sorted Clap metadata, protection,
runtime/help clones and typed origin/backend. Main384–403 parses its prepared
tree then calls `Cli::from_arg_matches`; native selection must precede that
conversion once the Fmt enum variant is removed. External selection/main550–637
already checks ownership/disabled diagnostics before existing Discovery launch.
Formatter/reader engines remain unchanged library modules. The public formatter
uses PathBuf files, -w/--write, -c/--check, with check precedence and no-files1.

## Settled implementation recipe

1. Add private `command_host/native/mod.rs` and `native/fmt.rs`. A small static
   `NativeRegistration` pairs canonical name, `fn() -> clap::Command` parser
   factory and typed handler. Register only fmt; no SDK/runtime/dynamic ABI.
   `FmtArgs` derives Clap Args (providing FromArgMatches), preserving existing field docs,
   PathBuf vector and -w/-c flags. Its factory uses augment_args on `fmt` with
   the existing description. No hand parser or unused future provider API.
2. Catalogue construction adds the registered factories before recursive build/
   sorting, then reflects the actual tree. Add NativeRust backend; origin stays
   Shipped independently. Classify core3/nativefmt1/legacy10/hosthelp. Protect
   actual names/aliases as before; project metadata remains render-only.
3. Use a private typed `CommandOutcome` carrying the numeric exit code and a
   native invocation context containing only the native invocation Path.
   Shared host execution handles two invocation families: registered Native
   (typed matches/context) and Project (existing opaque provider/root/cwd/
   executable/tail). Native handler returns Result<CommandOutcome, clap::Error>;
   fmt's existing file diagnostics return failure outcomes, not process exit.
   Project execution moves the existing launch-result/diagnostic/code mapping
   unchanged into the same host: numeric child code unchanged, no-code1,
   context/config2, infrastructure1. No new launch/preparation implementation.
4. After prepared Clap parse, select/execute registered native BEFORE
   `Cli::from_arg_matches`; executable boundary owns error/exit handling.
   Other core/legacy variants retain typed dispatch. Project selection keeps
   protected/disabled/unknown order, then calls shared execution. Remove
   Commands::Fmt, its old match arm and cmd_fmt entirely. No giant new switch
   over all command names and no legacy formatter callback.
5. Move the formatter loop into native fmt, using existing reader/formatter.
   Resolve operands from native invocation cwd without changing global cwd;
   retain original operands in diagnostics. Preserve exact stdout/stderr, ordered
   multi-file/first-error behavior, writes, check counts, both-flag precedence,
   no-files1 and parse/unknown-flag2. Native PathBuf/OsString context is never
   eagerly serialized as external UTF8 JSON. Existing project context stays v1.
6. Add proportionate real process tests and a registered-handler return test;
   update actual source README/CLI guide, package inclusion and classification
   tests. No dependency/lock/engine/config/schema/grant/workflow/book changes.

Generic private names may improve without changing this route. The invocation
families are for actual host dispatch, not test hooks. Native handler has no
process::exit or Discovery/legacy callback. Existing legacy helpers remain
explicitly temporary and otherwise unchanged.

## Falsifiers and preservation proof

- A test executes the actual fmt registration through shared host on a real
  temporary file and observes returned typed success plus expected bytes.
  Complete source review excludes old central paths. Identical public output
  alone cannot prove migration; no new debug option/hook-only machinery.
- New native_fmt process target groups ordinary stdout/multi-file behavior;
  write/check/both flags with exact bytes/streams/status; no-files/read/parse/
  unknown-flag/first-error behavior; typed known help; and copied installed CLI.
  Specify expected formatted bytes independently, not via formatter under test.
- Copy the built binary outside checkout using existing Unix external-cp /
  non-Unix fs::copy convention (no inherited writable-fd ETXTBSY). Child has
  empty PATH, empty/no-project cwd, NO_COLOR1/remove FORCE_COLOR. Real Unicode/
  spaces and nested caller-relative operands work without Deno/workspace.
- The full non-UTF8 cwd/existing operand/roothelp case is explicitly Linux:
  initial Mac fixture mkdir returned EILSEQ before launch (native101,3pass/1fail).
  Preserve it unchanged there; actual Linux execution is mandatory before arc
  acceptance. A common Unix raw nonexistent nonUTF8 operand→readerror1 control
  proves argument bytes reach native file I/O, not successful Mac filename/cwd
  operation. No runtime skip/ignore or weaker Linux assertion. Retain existing external
  unrepresentable_context_path_fails_before_spawn behavior and native tail test.
- Reuse S01 full plugins_executable controls, updating only interim description
  to native fmt where needed; exact root/nested arrays remain unchanged. Preserve
  core typed help and all10 legacy roots. No assertion weakening/test farm.

Focused: current host/native units, full native_fmt process target, existing
external-context rejection unit and full plugins_executable. At final committed
candidate run normal package-list and ONE unchanged make check with complete
direct raw and original native completion objects; derive actual populations.
No post-focus edits without invalidating affected proof. Independent CDC affected
reproduction follows returned leases. Final Linux/arc composition/delivery are
arc-level gates, not a new slice or implied green platform.

## Ownership, reading and closure

Same retained Luna6/high CC; Sol6.1/high CDC independently reviews. Root owns
network/fresh source checks/reconciliation/final transport; same final verifier
independently composes the arc. Readback and explicit named lease precede edits.
Source manifest and exact reading are in prompt. Required Rust CLI/type/error/
testing and Lykn source-only rules are already loaded; apply them to native
context/typed return/cold proof, without rereading unrelated history.

CC writes only its execution/direct raw and proposed close; CDC owns all
canonical acceptance/retro/bubble-up. Artifacts on need, no readiness packet.
All helpers/validator/orchestration logic must be Lykn; product Rust tests and
direct native CLI are proper. Correction budget1/5 used. Return leases before long
appends. No contributor remote actions or old witness budgets. Root disposes
concrete final transport/normal CI effects under current standing authority.

|Assignment|Predecessor|State|
|---|---|---|
|cc-prompt.md|accepted S01/source9ff|Issued/readback accepted; draft implementation8paths. First native_fmt101 from Mac fixture mkdir/EILSEQ before product launch,3other cases pass.|
|cc-prompt-iteration01.md|uncommitted8path draft/initial native_fmt raw|Completedaf817: Macfullmake0/independent12native0, exactUbuntu6/6/native_fmt5 physicalcase, final8/8close/retro. Original101/interimwarning/limits retained; used1/5.|
