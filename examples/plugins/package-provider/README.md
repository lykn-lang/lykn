# Publishable Lykn provider example

This project has a pure package entrypoint at `.` and a separate executable
entrypoint at `./cli`. The executable imports the named `render-greeting`
helper and reads `templates/greeting.txt` relative to its compiled module URL.
The package descriptor selects only `./cli` as a command and declares the
asset explicitly. Its runtime dependency is authored in the workspace root
`project.json` as `"path-util": "jsr:@std/path@1.1.4"`.

From this directory, use the Lykn wrappers to build, run, stage and validate:

```sh
lykn build
lykn run --no-prompt --allow-read=target/lykn/build/plugin-fixture/templates packages/plugin-fixture/cli.lykn Ada
lykn dist
lykn publish --jsr --dry-run
```

The source run prints `Hello, Ada!`. Runtime options precede the source file,
and the read grant is limited to the generated build asset directory. Dist
generates `lykn-plugin.json` from the package configuration; do not author files
inside `target/lykn/dist/`. The public `.` library export remains available to
ordinary package users and is not selected as a command.

The CLI also has diagnostic modes for the package-consumer process checks. Use
these source commands from this directory:

```sh
lykn run --no-prompt --allow-env=LYKN,LYKN_PLUGIN_CONTEXT packages/plugin-fixture/cli.lykn inspect alpha "two words"
lykn run --no-prompt --allow-env=LYKN,LYKN_PLUGIN_CONTEXT packages/plugin-fixture/cli.lykn exit17
lykn run --no-prompt --allow-env=LYKN,LYKN_PLUGIN_CONTEXT packages/plugin-fixture/cli.lykn echo
lykn run --no-prompt --allow-env=LYKN,LYKN_PLUGIN_CONTEXT packages/plugin-fixture/cli.lykn watch
```

`inspect` prints the working directory, inherited `LYKN` and
`LYKN_PLUGIN_CONTEXT` values, and exact argument vector. `lykn run` only grants
access to those environment names; it does not synthesize plugin-dispatch
values, so they may be `undefined` unless the calling shell set them. Actual
registered dispatch supplies the selected executable and five-field plugin
context. `exit17` returns numeric status 17. `echo` copies stdin to stdout.
`watch` prints `PACKAGE_PLUGIN_WATCH_READY`; its SIGINT handler prints
`PACKAGE_PLUGIN_CLEANUP` and calls `Deno.exit(0)`. In the foreground shell
control, Ctrl-C also reaches the host and the observed outer status is 130, so
the handler's requested exit status is not the shell command status. The watch
mode installs its signal listener before readiness and keeps the event loop
alive with an interval. The asset greeting mode still needs its scoped
`--allow-read` grant; these diagnostic modes do not read the asset.

The workspace's root `deno.lock` is generated from this provider's declared
runtime dependency and is committed with the source. Commit source, config and
lock changes before running the publish command, including its dry-run; the
publisher checks that the provider tree is clean.

The public package identity is `@lykn/plugin-fixture@0.1.0` under Apache-2.0.
The consumer example prepares its tool lock from the published registry
metadata. This provider's local dry-run still checks only the staged payload;
it neither publishes a package nor generates the consumer's tool lock.
