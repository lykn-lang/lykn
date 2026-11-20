# S07 correction06 independent replay preparation

Inputs are byte copies from planning commit 95269b7b. Their SHA-256
values and tool versions are retained under logs/. Separate expected
stdout files capture exact numeric values and trailing newline.

Evidence root: /private/tmp/lykn-s07-cdc-06.jS0TSz.

After exclusive handback, verify immutable source identity, exact two
paths and trailers, and clean source. Copy the matched release binary
and record SHA-256. Use the independently prepared owned directories:

```sh
export TMPDIR=/private/tmp/lykn-s07-cdc-06.jS0TSz/tmp
export XDG_CONFIG_HOME=/private/tmp/lykn-s07-cdc-06.jS0TSz/xdg/config
export XDG_CACHE_HOME=/private/tmp/lykn-s07-cdc-06.jS0TSz/xdg/cache
export XDG_DATA_HOME=/private/tmp/lykn-s07-cdc-06.jS0TSz/xdg/data
export XDG_STATE_HOME=/private/tmp/lykn-s07-cdc-06.jS0TSz/xdg/state
export NPM_CONFIG_CACHE=/private/tmp/lykn-s07-cdc-06.jS0TSz/npm-cache
export DENO_DIR=/Users/oubiwann/Library/Caches/deno
export LYKN_MACRO_DEPENDENCIES_EVIDENCE_DIR=/private/tmp/lykn-s07-cdc-06.jS0TSz/m6
```

Direct CLI compile each archived fixture, then
`deno run --no-config --no-remote --cached-only --no-npm --deny-net --no-prompt`
on the generated module. Keep separate stdout/stderr/status bytes for
both stages, verify generated JavaScript and byte-compare expected
stdout. Require all six before initiating aggregate acceptance.

Focused planner, discard and CLI suites use the existing Cargo test
targets. The one canonical full invocation is `make check` with docs
from its existing recipe. Keep direct unpiped logs and status for
`make check`, `make check-cited-paths`, and `make bundle-size-check`.
Do not infer actual M6 work from the harness line. Verify isolated
materialization and strict child commands/status/config, actual owned
XDG and no fallback, exact eight test paths and 78/78, and all 15
canonical/embedded/materialized comparisons. The warm Deno package
cache is distinct from the M6 child's fresh owned XDG materialization.
