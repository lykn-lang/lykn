# Canonical plugin examples and reference delivery

Date: 2026-12-08. Author: Sofie / Codex.
Status: documentation-backed comparison and design proposal, not an accepted
reference implementation or implementation assignment.

## Question and bounds

Duncan asked what other projects provide as canonical examples/reference
implementations and expressed the need for something comparable in Lykn.
This note inspects Rebar3/Cargo precedents and official kubectl, GitHub CLI and
Terraform materials. It stops at a Project08 recommendation. No external code
is executed, sample installed, plugin implemented or publication authorized.
Sources were consulted 2026-12-08; they are live references, not pinned/executed
fixtures. The Lykn planning baseline is `ae0e0bd9`.

## Official precedents

| Project | Authoring/example artifacts | Transferable lesson |
|---|---|---|
| Rebar3 | `rebar3 new plugin` skeleton and a TODO-scanner tutorial, including use from another project's config, options, provider dependencies and help. | Teach the author/consumer loop using a modest practical task. |
| kubectl | Official `sample-cli-plugin` implements namespace selection and demonstrates conventions, cli-runtime helpers, build/use and completion. | Maintain a runnable sample using public helper facilities available to extension authors. |
| GitHub CLI | `gh extension create` produces interpreted or precompiled starters; its guide covers local installation, invocation and release distribution. | Supply a supported starting path and explain development/distribution. |
| Terraform | Provider scaffold includes a sample resource/data source, examples, generated docs and acceptance-test instructions. A separate HashiCups tutorial develops a provider for a fictional coffee-service API through local use, testing and publishing. | A template and a complete worked example serve different needs; include consumer configuration and behavior checks. |
| Cargo | The inspected Cargo Book section specifies executable naming/discovery, argv, help and calling Cargo through its CLI. | A small public convention is powerful; this document does not establish one official starter template or a universal callback SDK. |

Primary references:

- [Rebar3 building plugins](https://rebar3.org/docs/tutorials/building_plugins/)
- [kubectl plugin guide](https://kubernetes.io/docs/tasks/extend-kubectl/kubectl-plugins/)
  and [official sample](https://github.com/kubernetes/sample-cli-plugin)
- [GitHub CLI creating extensions](https://docs.github.com/en/github-cli/github-cli/creating-github-cli-extensions)
- [Terraform scaffold](https://github.com/hashicorp/terraform-provider-scaffolding-framework)
  and [HashiCups walkthrough](https://developer.hashicorp.com/terraform/tutorials/providers-plugin-framework/providers-plugin-framework-provider)
- [Cargo external tools](https://doc.rust-lang.org/cargo/reference/external-tools.html#custom-subcommands)

The kubectl sample repository is synced from Kubernetes staging; its separate
GitHub location is not evidence of independently maintained source. The
Terraform scaffold's acceptance-test instructions are source claims, not proof
of a passing suite here. This is not an exhaustive survey or a CI audit.

## What Lykn should provide — proposal

A tutorial explains the steps; a starter supplies copyable structure; a
reference plugin demonstrates the provider-side public contract; a reference
consumer demonstrates dependency activation and invocation. Contract tests
check the boundary rather than relying on an example's existence.

Recommend one canonical end-to-end example, its separate consumer project and
an authoring guide walking through those actual files. A starter generator can
follow once the shape stabilizes; if delivered, test generated projects too so
the template does not become a separately drifting example. This does not
require an elaborate SDK/conformance framework before the first useful delivery.

This initial sequencing recommendation is advanced by Duncan's subsequent
recursive-scaffolding proposal below; `project-report` remains an unselected
illustration, not an additional implementation obligation.

Use a small surface-Lykn tool provisionally called `project-report`, reading
consumer metadata/source inventory and printing or writing a deterministic
report. Illustrative future commands:

```text
lykn project-report summary
lykn project-report write --output ./target/project-report.json
```

Its name, behavior and syntax remain proposals. Keep it modest, inspectable and
runnable without Bitwig, external services, hardware or credentials. Exercise a
normal declared dependency and a packaged data/template asset: those make the
distributed-package boundary meaningful. Select any actual dependency later
under Lykn's dependency/no-Node policy; this note adds none.

If the chosen contract supports both library and CLI exports, demonstrate that
a library import does not execute the command program. Do not make a library
export mandatory for all tools merely because the reference includes one.

The provider must be an ordinary Lykn project using public configuration,
commands and any public SDK. No compiler-private Rust calls, hidden registrar
or test-only activation privileges. A separate consumer supplies ordinary pins,
activation and inputs. Source homes/repository arrangement remain undecided.
Physical separation alone is insufficient: test the staged package boundary,
not only an author source-path shortcut.

## Candidate evidence obligations

| Witness | What the reference/consumer should establish |
|---|---|
| Author build | Lykn source builds/stages through normal public tooling, with source-only authored trees. |
| Local development | The consumer command uses the selected local provider, observes an edit and restores the committed pin when unlinked. |
| Distribution | The staged artifact retains executable export, static metadata, dependency closure and data assets. |
| Consumer preparation | A fresh consumer prepares the declared tool through the supported distribution mechanism. Repository CI need not require a public release. |
| Invocation | Arguments/context, help policy, permissions, output and status match the public contract. |
| Independence | Tool preparation/simple reporting do not require a successful consumer product build. |
| Repeatability | Prepared locked/offline behavior uses no private author path or accidental unpinned PATH provider. |
| Composition | The authoring guide's dependency/activation/invocation sequence uses the reference artifacts exercised by CI. |

A staged-artifact witness does not establish public registry installation.
Include a distinct registry/installation witness if that route is promised;
publication remains separately authorized. Keep local, staged and registry
evidence distinct.

Put negative controls in test fixtures: name collisions, incompatible protocol,
missing exports/metadata/assets, broken overrides, cache misses and consumer
syntax errors. The readable teaching example need not contain deliberate faults.
If standalone executable providers are also promised, give that adapter an
equivalent small fixture; the Lykn-source example alone cannot prove both paths.

## Bitwig and project delivery

Recommend the generic example as the maintained authoring reference, and Bitwig
as the first real downstream integration testing the same public contract.
Bitwig can expose additional needs without receiving private core shortcuts.

Track reference delivery and consumer composition explicitly in the eventual
approved project definition of done and ledger. Grow the reference with the
first usable increment; do not postpone it to a final documentation-only arc.
Deliverable guidance/examples belong in the chosen source/docs home, not solely
in planning research. No implementation home, arc or slice is opened here.

P08-12 tracks this proposed obligation pending detailed design. No reference
code, independent evidence or completed criterion is claimed by this note.

## Duncan's follow-up — a scaffold that creates a runnable plugin

Duncan endorsed the generic-reference plus Bitwig-integration approach and
proposed `lykn plugin create` to generate a new plugin project. He suggested an
end-to-end test that creates a plugin and invokes `lykn test-plugin test-command`.
Record this as the desired scaffolding direction and a concrete acceptance
scenario, while keeping exact generation/activation and command ownership for
design. It is not authority to implement or open an arc/slice.

The proposed user-facing creation command is:

```text
lykn plugin create test-plugin
```

The scaffolder itself could fill the generic canonical-reference role: a useful
Lykn tool with packaged templates whose output is another ordinary Lykn plugin.
That would remove the need to invent an unrelated generic example solely for
demonstration. Bitwig retains its role as the real downstream integration.
Whether the scaffolder is the selected reference remains a design recommendation.

### One bounded generation-and-consumption witness

Proposed test, not an executed transcript:

1. Start with an empty temporary destination and the actual CLI/scaffolder under
   test. Invoke `lykn plugin create test-plugin`, without overwriting another
   project or borrowing a pre-existing hand-authored child fixture.
2. Check the generated name, public configuration, Lykn entrypoint, template
   assets and runnable tests. Build/test/stage the generated project through
   normal Lykn commands using its own dependencies and config.
3. In a separate temporary consumer, declare and activate the staged child via
   the same public local-package mechanism offered to users. The exact command
   or configuration syntax for activation is still undecided. This step must
   not be hidden behind an internal registry insertion.
4. Invoke `lykn test-plugin test-command` from that consumer. Assert a specific
   child-produced result with its chosen identity, relevant arguments/context
   and expected exit status. Successful process creation or existence of files
   alone is insufficient. Include a distinctive input to distinguish a real
   child invocation from a canned host response.
5. Check that library import alone does not run the command if the template
   exposes both forms, and that source trees contain no generated JS outside
   ignored build homes. Use the agreed output/cleanup and permission policy.

This is one generation followed by consumption. The child starter's ordinary
tests need not generate another child; the scaffold integration suite owns this
test, with an explicit stopping point. A first-generation test does not prove
arbitrary-depth self-reproduction or public registry installation. If either is
later promised, it needs its own bounded witness. CI can exercise staged/local
artifacts without publishing them publicly.

### Bootstrap and namespace question

The two architectural possibilities must stay distinct:

- A core-owned `plugin` management namespace whose `create` operation invokes
  a bundled Lykn scaffolder through the provider runner/public context contract.
- An ordinary supplied plugin that claims the top-level name `plugin` and is
  discovered/activated through the extension registry.

Recommendation: retain explicit core ownership of any management namespace,
while implementing generation logic/templates in Lykn. This allows predictable
bootstrap availability and preserves the core non-conflict requirement. A
core-owned facade delegating to a tool does not permit arbitrary third parties
to register over the reserved name. The generated child must still prove the
normal external registration path, without facade privileges.

Bundling, versions, upgrades and runtime requirements of that scaffolder must
be specified. Do not assume it can be installed by calling itself, or that a
fresh CLI already has a registry-backed tool cached. Reuse the selected public
execution contract and keep command-name ownership separate from implementation
language. No namespace ownership or shipping mechanism is selected by this note.

P08-13 tracks the requested creation-and-execution witness. P08-12 retains the
broader canonical reference/consumer/guidance obligation; they are complementary,
not two claims that a single successful spawn proves the complete plugin system.
