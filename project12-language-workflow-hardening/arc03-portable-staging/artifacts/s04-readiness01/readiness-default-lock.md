# S04 readiness correction: supported default lock handling

2026-12-17 bounded parent-requested correction. Original fixtures, generated
outputs, logs and readiness.md remain intact. No product/source/Book/planning,
index or ref writes. Literal direct tool calls only; no newly authored dynamic
command construction. Same immutable binary and Deno2.9.6, exact restricted PATH
and own DENO_DIR as readiness.md. No npm/Node or dependency installation.

## Fresh fixture

New `target/consumer05/project.json` contains exactly:

```json
{"nodeModulesDir":"manual"}
```

Its new static consumer `package.json` contains:

```json
{"private":true,"type":"module","dependencies":{"@readiness/control":"0.0.1"}}
```

There is no `lock` setting, imports map, workspace masking, config inheritance
or lock override in consumer05. Native lifecycle copy brought the previously
admitted control payload (entry.js, nested/helper.js, private.js, package.json)
from consumer04 into `consumer05/node_modules/@readiness/control`. The control
manifest is the separately labelled crafted metadata, not a claimed generated
S04 repair. The JS bytes remain genuine unedited compiler outputs.

## Actual commands and results

Literal compilation from the owned readiness home:

```text
lykn compile consumers/control.lykn -o target/consumer05/control.js
lykn compile consumers/control-private.lykn -o target/consumer05/control-private.js
```

Both exit0; fresh logs:
`target/logs/compile-default-lock-control01.log` and
`target/logs/compile-default-lock-private01.log`.

Native `ls -l` of consumer05/deno.lock immediately before execution exits1:
no such file (`target/logs/default-lock-before01.log`).

In the new consumer05 cwd, using the same exact restricted environment:

| Literal command | Exit | Fresh log | Actual observation |
| --- | --- | --- | --- |
| `lykn run --cached-only --no-prompt control.js` | 0 | `target/logs/run-default-lock-control01.log` | `object control 42 7`; imports the default package and public nested helper by bare specifier |
| `lykn run --cached-only --no-prompt control-private.js` | 1 | `target/logs/run-default-lock-private01.log` | ERR_PACKAGE_PATH_NOT_EXPORTED for physically present `./private.js` |

Native `ls -l` of consumer05/deno.lock immediately after both executions also
exits1: no such file (`target/logs/default-lock-after01.log`).

## Conclusion and limits

The equivalent default/public-subpath/private controls work with supported
default lock handling; `lock:false` is unnecessary and should be omitted from
the recommended S04 fixture. On this pinned dependency-free local manual-layout
case Deno naturally created no lockfile. A frozen reopen after natural lock
creation was therefore not exercised; no lockfile was fabricated or suppression
flag added. This result does not establish registry dependency lock behavior,
frozen registry resolution, npm packing, or candidate acceptance.

The prior `lock:false` fixtures remain historical evidence with their original
identity. This addendum supplies the requested new default-lock proof without
changing their meaning.
