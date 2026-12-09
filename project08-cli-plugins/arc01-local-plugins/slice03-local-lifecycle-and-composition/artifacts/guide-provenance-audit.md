# Routed Lykn guide audit — 2026-12-08

This is a late remedial read/review, after the Operator asked about the skill
wayfinder. It does not retrospectively attest a read before implementation.
Source guidance is in the assigned `.worktrees/0.6.x`, branch
`codex/cli-plugins-local`, product `dacb3a7968c367995a6ed15f0cfff75694019cb8`.
Source AGENTS routes `skills/lykn/SKILL.md`, `docs/philosophy.md` and
`docs/guides/`. Planning is not a second source tree.

## Historical evidence and gap

S01 execution notes attest the full Lykn skill and philosophy; S02 notes name
the skill intake and module/CLI guidance; S03 records skill/source patterns.
CLI guide15 was explicitly used and updated across the slices. Those records
do not establish that the mandatory always-first guide09 was read in full,
or establish the extents of all other routed chapters. Treat guide09 as missed
in the original intake. Earlier CDC syntax lookups included TextDecoder and a
timer example; these were specific lookups, not a full-guide read.

## Actual late reads and review

Both CC (requested Luna6 High) and CDC (requested Sol6.1 High) now read all
1117 lines of `docs/guides/09-anti-patterns.md`, then re-reviewed all11 authored
Lykn files: the eight plugin fixtures and the example provider helper/main and
consumer main. No product edit, test rerun or generated-output acceptance is
claimed from this read-only audit.

CDC additionally read these actual ranges in the current source home:

- Skill selection/workflow table1–165; surface00 lines1–416 and744–1097
  (bindings, typed/zero-argument functions, threading, modules, control flow,
  expressions and void returns).
- Core idioms01 lines1–339,606–660,887–914 (immutable bindings, interpolation,
  named exports, ESM, func/fn, implicit returns, Deno and colon access).
- API design02 lines220–340, including pure importable modules and preferred
  separate exports; performance08 lines1–85 and511–572.
- Project structure10 lines85–265,339–424,482–559 (layout, module/entrypoint
  roles, I/O edges, configuration, dependencies and generated-output pipeline).
- Full Deno runtime basics12/01 and full no-Node guide14. Guide16 was inspected
  for routing/applicability by CC: IDs01/11/15/16 concern Lykn test-DSL files;
  these11 programs are live process probes/examples, with the harness in Rust.
  No authored Lykn test-DSL file or handwritten JS/Deno test harness was added.

CC independently reported the full09 read and relevant00/01/02/10/12/14
sections, and reviewed the same11 files. This is actual present audit evidence;
neither reviewer claims the entire guide corpus was loaded.

## Findings and CDC disposition

No runtime, safety or MUST-rule violation was found. Entry programs intentionally
perform top-level I/O; the API-module purity rule applies to importable helpers,
which remain pure. Typed funcs, fn callbacks, immutable bindings, ESM imports,
Deno/Web APIs, explicit permissions and compiler-owned ignored output fit the
applicable guidance. The public provider helper uses preferred `(exports greeting)`.

One SHOULD preference applies to fixture `project-helper.lykn`: it uses the
supported inline `(export (func ...))` spelling. Guide02 ID10 explicitly accepts
that compatibility form while preferring separate `(exports ...)` in new code.
CDC retains this valid compatibility input alongside the preferred public
example. This is a present nonblocking disposition, not a claim that the
original author intentionally designed compatibility coverage. No product
change or immutable candidate replacement is warranted for this preference.

The intake omission remains a process finding for the final retrospectives:
record actual mandatory guide extents before issuing future source prompts.
The audit does not close any pending Linux/arc row.
