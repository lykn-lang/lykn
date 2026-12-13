# S03 approved v2 schema/consent contract — implementation pending

2026-12-12. Root reviewed the full [original proposal](schema-proposal.md) at
planning30deef29 and explicitly approved this bounded design, with the five
clarifications below. The original proposal remains unchanged as history.
S02 is actively implementing; S03 coding/assignment still requires its exact
independently locally reviewed predecessor and refreshed integration seams.
Current source metadata/descriptor remain v1; design acceptance is not delivery.

## Root's binding review clarifications

1. New name/resource/list/text limits apply only to v2 metadata. Do not add new
   restrictions to legacy/manual/v1 inputs. Share lexical validation faithfully;
   the v2 hint length check must not narrow host --as/registration validation.
2. Bare-export fallback applies only to an actually advertised executable export
   with no matching declaration. A matching declaration's required consent cannot
   be bypassed by --entrypoint, --as or omission of --command.
3. --command chooses installation metadata/profile, not a provider subcommand or
   injected argv. It adds no stable declaration ID to context v1. Suggestions
   sharing an export still run the same program; provider owns its explicit tail.
4. Requiring --grant even when --runtime-arg covers the resource is a deliberate
   declaration-acknowledgment rule. Report missing explicit consent, never falsely
   claim the permission is absent. Prefer --grant in normal docs; --runtime-arg
   stays advanced additional policy, without a coverage-analysis engine.
5. Exact token matching/no ancestor inference, meaningful explicit . project-dir
   consent and existing filesystem-root refusal remain binding. Preserve safe
   untrusted-resource quoting and actual runtime success/denial tests.

No further Operator approval loop is needed for these resolved choices. This
does not grant publication/remote action or waive S02/local/platform/close gates.

## Scope and version boundaries

Source `lykn.plugin` and generated `lykn-plugin.json` gain schema version2.
Version1 remains strict and unchanged, including rejecting any commands field
even null/empty. No other version bump: consumer catalogue1, five-field context1,
tool lock1, package SemVer ordinary. Hosts without v2 support reject it; no
invented0.6 release floor. No JavaScript lifecycle host or compiler grammar/SDK.

Keep entrypoints/assets representations: source entrypoints is a list of public
export keys; descriptor entrypoints maps those keys to emitted JS targets.
Descriptor also retains package/packageVersion. All existing source/build/dist/
verified-inventory identity/export/regular-file/asset checks remain. New hosts
read v1/v2 explicitly, never accept unknown fields speculatively.

## Exact command declaration

V2 adds optional commands, a list with0–32 entries. Absent/empty means existing
export/package-basename fallback behavior. Null is invalid. Each strict entry:

| Field | Type / v2 limit | Meaning |
|---|---|---|
| name | Required ASCII string,1–128 bytes; current host lexical grammar `[a-z][a-z0-9-]*`. | Suggested command name and unique metadata selector. Actual selected host name still checks built core/alias reservations. |
| entrypoint | Required clean export-key string. | Must be in advertised executable entrypoints and actual public exports; no new executable target. |
| summary | Optional non-null string,1–160 Unicode scalar values, nonblank, no terminal/line/bidi formatting controls. | Static one-line help. Omitted uses Run SELECTED_NAME plugin. No interpolation, terminal commands or dynamic defaults. |
| capabilities | Optional list with0–32 strict requests; omitted empty, null invalid. | All listed requests for the selected declaration are required explicit extra grants. No optional/yes/force field. |

Reject duplicate command names, duplicate normalized requests within a command,
unknown fields/kinds, and malformed declarations anywhere, including unselected
commands. Multiple suggestions for one export are allowed and require selection;
they do not introduce subcommand arguments or new context fields. Read+write on
one path are distinct requests, not an implicit combined grant.

Selection (one command per add):

1. --command NAME selects that exact advertised declaration. If --entrypoint is
   also supplied, it must match; --as overrides only the installed name.
2. Without --command, explicit --entrypoint filters declarations for that export.
   One match infers it, multiple require --command. No match retains explicit
   bare-export fallback ONLY if that executable export is actually advertised;
   matching declarations' required consent can never be skipped.
3. With neither selector, infer the sole declaration; multiple require --command
   or a uniquely filtering --entrypoint. No declarations uses v1 selection.
4. --as alone cannot identify one of multiple declarations. Unsupported/missing
   --command on v1/no-hints input is a clear refusal, not an invented suggestion.

Provider summary stays static across --as; only the fallback uses selected name.
Core-name suggestions can be admitted as metadata lexical names, but installing
that reserved name fails unless consumer explicitly selects a valid --as. The
shared lexical validator must stay aligned with current host validation.

## Requests and deterministic consent

Only these tagged request objects are admitted; every object denies unknown
fields. No raw runtimeArgs, shell/code, assets category, run/FFI/sys/import/all,
wildcard resource or broad yes/force consent exists in this schema.

| kind | Required fields | Resource grammar / mapping |
|---|---|---|
| read | base:"consumer", path:STRING | Normalized consumer-relative path maps to bounded --allow-read scope. |
| write | base:"consumer", path:STRING | Same path vocabulary maps to bounded --allow-write scope. |
| env | name:STRING |1–128 ASCII bytes, existing explicit env-name grammar; maps to --allow-env. |
| net | host:STRING |1–259 ASCII bytes, existing explicit HOST[:PORT] grammar, numeric port0–65535; maps to --allow-net. Initial grammar inherits existing IPv6/wildcard limitations. |

Path strings1–4096 UTF8 bytes: optional single leading ./ normalizes away;
otherwise clean nonempty slash-separated relative components, no absolute/drive/
backslash, control, empty component, parent traversal, wildcard or comma. A
literal . explicitly requests the consumer project directory; it is allowed,
requires matching consent and is never a default. Directories need no trailing
slash. Consumer is the only path base, not an environment/home/provider/cache
expansion language. Existing-target/lexical filesystem-root refusal still applies
at installation; standard Deno scope semantics and later filesystem changes are
not replaced by a new confinement guarantee.

For new summary/resource text, excluded controls are Unicode control characters
plus U+061C, U+200E/F, U+2028/29, U+202A–E and U+2066–9. Ordinary Unicode text
and paths remain supported; this is not general confusable detection or a new
restriction on legacy manual/v1 metadata fields.

Declared assets and LYKN/LYKN_PLUGIN_CONTEXT are host-derived defaults, not extra
requests. Reject those reserved env names in capabilities with a hint
that context is supplied automatically. No provider metadata can change their
values. Ordinary v1/manual/explicit consumer runtime-policy behavior stays intact.

Consent syntax is repeated `--grant=CATEGORY=RESOURCE`, with read/write resources
using the displayed normalized consumer-relative path, env the exact name, net
the exact displayed host/port. Split category at the first =; preserve resource
bytes. Match selected requests exactly (normalized path spelling); no ancestor/
wildcard inference or environment expansion. Duplicate/unrequested/unsupported
grant tokens refuse. Every requested resource must be explicitly supplied.
Path normalization is the stated optional leading ./ removal; env/host tokens
keep their displayed spelling, without case folding or port-text reformatting.
Existing --runtime-arg remains for additional consumer-owned bounded permissions;
it does not silently replace the new declaration-consent step, even if its scope
is broader. This keeps consent exact without implementing Deno permission-set
coverage analysis. All generated grants still pass current bounded validation.

Without required consent, both add and dry-run show selected declaration,
derived/default versus extra resources and exact missing grant tokens, then exit2
before activation/preparation writes. Metadata reads can remain static/scratch.
Call this missing explicit declaration consent even if advanced runtime policy
already covers the resource; do not falsely diagnose absent permission.
No provider source is run to discover defaults. Render untrusted resources as
data or correctly quoted single arguments; never print an unquoted executable
shell template containing metadata. Error/help text has no terminal controls.

## Three accepted design examples

Existing v1 source remains:

```json
{"version":1,"entrypoints":["./cli"],"assets":["templates/greeting.txt"]}
```

V2 canonical starter needs only derived assets/context, so ordinary plugin add
has no extra consent flag:

```json
{
  "version":2,
  "entrypoints":["./cli"],
  "assets":["templates/greeting.txt"],
  "commands":[{"name":"greeter","entrypoint":"./cli","summary":"Greet a person"}]
}
```

V2 extra consumer resource example:

```json
{
  "version":2,
  "entrypoints":["./cli"],
  "assets":[],
  "commands":[{
    "name":"configured-greeter",
    "entrypoint":"./cli",
    "capabilities":[
      {"kind":"read","base":"consumer","path":"config/greeting.txt"},
      {"kind":"env","name":"GREETING_STYLE"}
    ]
  }]
}
```

For that trusted literal example: plugin add SOURCE
--grant=read=config/greeting.txt --grant=env=GREETING_STYLE. The installer does
not invent config/greeting.txt or an application-settings schema; the provider
owns its domain configuration. Dist descriptor carries the same commands while
entrypoints stays its compiled export map and package identity stays exact.

## Approved bounded implementation direction

Current config.rs PluginMetadata is a strict serde struct; package_store.rs
Descriptor is separately strict. Preserve a common admitted representation with
version/entrypoints/assets plus optional commands, using a small typed raw
deserialize wrapper for each format. For a present commands field deserialize
a Vec directly into Some (so null errors); absent defaults None. Then reject
commands-present on v1 and unsupported versions before admission. Derived serde
still catches duplicate fields and unknown data. Revalidate constructed Rust
values in semantic build/dist admission too. No lossy Value round-trip, global
serde feature, general schema framework or compiler API change is needed.

Carry common typed declarations through source admission/build metadata/dist
descriptor and S02 verified inspection. Selection/policy planning remains before
activation; reuse S02 transaction/snapshots/guard/metadata-integrity binding.
Update ordinary bundled generator/templates and their generated starter to v2.
Keep paired @lykn/plugin-fixture0.1.0 provider/consumer as truthful public-v1
provenance; generated starter/bundled source are maintained v2 references, with
exact advanced metadata examples in the guide. Do not mutate/relabel/republish
the immutable public fixture or claim current public v2 proof.

Keep the existing output-validity/freshness boundary: normal build carries v2
metadata, but no compiled-source freshness hash/cache redesign is introduced.
Authors rebuild after source or metadata edits; admission still reports the
actual regular-file/inventory/asset checks rather than claiming unseen freshness.

Required acceptance: v1 local and actual public package unchanged; v2 local/
build/dist/generated separate consumer; duplicate/unknown/version/traversal/
unsupported/contradictory requests and help injection refuse before activation;
default/inferred/explicit selectors and aliases; missing/extra consent no writes/
no execution; actual path/env/net/write grant successes and undeclared denials;
same source/descriptor decoding and native verified-package staged v2 lane,
explicitly not actual JSR publication. Re-run affected S01/S02/canonical-provider
frontends and unchanged full gates. Current platform/fresh final batch/human
endpoints stay open under the sequence.

Root has dispositioned the exact schema/limits, selector/fallback and consent
rules above. Before a coding prompt, refresh actual independently locally
reviewed S02 integration seams; retain its original transaction/policy contract
and all final platform/independent/human gates. No S03 source is delivered by
this accepted design record.
