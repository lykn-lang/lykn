# Fresh-cache readiness contrary — original CDC execution

Exact clean source41a5bcedb277e5f087baf6eee956af3142c30a88. A newly created
owned /private/tmp/lykn-arc02-cold.WC8TI1 was used as DENO_DIR for its intended
cache purpose. Actual command:

```text
DENO_DIR=/private/tmp/lykn-arc02-cold.WC8TI1 cargo test -p lykn-cli --test plugins_local_override frozen_and_cached_only_registration_flags_reach_local_provider_runtime -- --exact
```

Exit101;0passed/1failed/0ignored/14filtered. Provider build succeeded, then the
correctly forwarded --cached-only refused the absent @std/path registry
manifest. This is the warm-positive test's undeclared prerequisite, not a
production policy failure or a network-sandbox DNS error. No Linux job was
started. C03 repairs the owning fixture rather than priming an ambient workflow
cache. The separately successful full gate retains its warm-host qualification.

Original cdc-cold-frozen-41a5bced.log is copied verbatim, SHA256
f1b8ac822dd7d4275ba9a74fa24037481d8b70feb8ce688794c80c25a9609b41.
