---
slice: slice02-native-new
arc: arc08-developer-command-plugins
project: project08-cli-plugins
status: open
version: "0.1"
---

# S02 — native new

[Arc](../arc-plan.md), [ledger](ledger.md), [current prompt](cc-prompt.md).
Starts from accepted S01 source3c4c0922bb5d18845df26d9cfccd061ddf3f0fcf,
treeffdbfbe71dfec3089b8d5ec0941dd9e6aa7d573d, same task branch/worktree and CC.
Make ordinary project creation a real returning native registration while
preserving templates, copied binary, overlay discovery, diagnostics and runway.

Readiness: actual whole-crate caller query confines New validation/templates/
copy helpers to main New and its existing tests. Plugin create has its separate
CommandName parser and stays unchanged. Source inspected: full New implementation
and templates, owned unit tests, scaffold_runway's two cases, shared host,
config overlay writer/error contract and CLI ID-00. Implementation recipe in
prompt settles cwd/display, first-failure/partial-write behavior, best-effort
git init and binary/testing search precedence. No held product decision.

Source allowlist eight: main.rs, command_host/mod.rs, native/mod.rs, new
native/new.rs, new tests/native_new.rs, config.rs (narrow display-root-aware
overlay write), README.md and docs/guides/15-lykn-cli.md; all under lykn-cli
where applicable. The callable overlay helper needs pub because config is the
library crate and native providers are binary-owned: this is an additive Rust
service API with documented Errors/root-versus-display contract. Existing config
API callers retain behavior; reuse its JSON writer, no copied serializer or
CLI/SDK/schema/user-contract change. Product binary copy
remains Rust fs::copy; Unix cp is solely the concurrent Rust testfixture pattern.

Rust Args derive/returning outcomes and real-process tests follow already loaded
CLI guidance. Invocation cwd and original display spelling are separate, as in
accepted lint. Existing name validation (including accepted trailing hyphens)
does not become stricter. No engine, dependency, compiler, book or plugin-create
change. Local task candidate is slice delivery; root owns release transport.

All8 ledger rows open, corrections0/5. Durable intake/execution and original raw
results in owning `artifacts/` as necessary; CC closing report, CDC verification/
retro and bubble-up close the slice. Source/index/Git/build/test lease transfers
after concise coherent readback, under existing root GO; no new permission loop.
Before every source commit root supplies fresh target/overlap receipt. Final
full make check after final edits, normal committed package listing, independent
affected review. Full canonical binary/Linux/composition remain arc gates.

## Assignment history

- 2026-12-14 initial `cc-prompt.md`, predecessor none, ISSUED after S01
  correction1/5 close8/8, packet505e7a46. Current assignment; same CC's bounded
  readback accepted, exact8-path source/index/nativeGit/build/test/output lease
  transferred. Root/CDC output writers frozen through author completion.

## Version history

- v0.1 — 2026-12-14: source-grounded usable native-scaffold increment opened.
