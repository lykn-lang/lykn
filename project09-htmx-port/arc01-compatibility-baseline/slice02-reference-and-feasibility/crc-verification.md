# Independent reference and feasibility verification

Luna/high reviewer `/root/htmx_baseline_review` reproduced the package and
failed-control checks in a separately copied workspace and reviewed Sol/high
coordinator browser receipts on 2026-12-13. Luna/high author
`/root/htmx_feasibility_cc` built the original fixture. The source pin was
Lykn release/0.6.x `2d0470ea3ecddfe63bad77eeb062815021bf7314`.

- HF-01 met. Inspected the in-app receipt for one native click, selected
  fragment, untouched sibling, zero decoys, the fixture message and terminal
  close after one physical connection. This is the coordinator's browser run.
- HF-02 met. Inspected the ESM and classic browser receipts and matching
  client hashes. Independently checked generated ESM and classic JavaScript,
  and confirmed that Deno rejects the prior invalid arrow callback. The
  original upstream/ESM server hash starts `846aee`. The later classic
  server hash starts `919fd2`. Evidence preserves both.
- HF-03 met for the Lykn/Deno staging path. Independent build/dist exited
  zero. The real staged Deno consumer resolved both entrypoints and the
  shared relative helper. Deno run on a separately staged package with a
  missing sibling failed with exit 1. Generated npm `package.json` exposes
  only root.
- HF-04 met. Independently reproduced resolver counts 1, 3 and 4 including
  the consumer, actual bundles, retained bodies and all three runtime outputs.

The arc browser gate initially remained open because the changed-expectation
check was missing from the submitted receipts. The reviewer then reran the
comparator and observed true/exit 0 for the recorded fragment and false/exit 1
when changing just its expected value. Browser actions were inspected from the
actual receipts. The changed-expectation, package and compiler checks were
independently reproduced.

The [closing report](closing-report.md) and [reproduction recipe](artifacts/reproduction.md)
carry the evidence to the arc with explicit boundaries on browser coverage and
distribution. The reviewer confirmed the observed mechanics are sufficient
for Arc02 under the existing source and package direction.
