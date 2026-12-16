# Slice05 contracts live-byte replay

Reviewer-owned temporary artifacts: `/private/tmp/lykn-p09-s05-review.UL2Qjw/`.
Root source inputs: `/private/tmp/lykn-arc08-doc-consumer.vxClL44n/target/consumer/`.

Initial default-sandbox GET of `http://127.0.0.1:8131/` failed with curl exit 7 (`Couldn't connect ... after 0 ms`); this is a sandbox socket restriction and not evidence of listener absence. The exact GETs below succeeded under managed scoped escalation while the root-owned listener was active.

- GET `/` → `page.html`, SHA-256 `d8c45df1431b08a9613a4e24bc08fb48aa529b78641ae718fc8552e80a3f4eb5`, matching the root receipt. The page imports `/target/consumer/browser-client.js` and maps `@lykn/consl` to `/target/consumer/package/mod.js`.
- GET `/target/consumer/browser-client.js` → SHA-256 `0a7e1ffa51428f20aedcfaff7ed3dc7745a02cdc8e78c29d77f87d60bbb79393`, byte-identical (`cmp` exit 0) to retained actual `browser-client.js` and `served-client.js`.
- GET `/target/consumer/package/mod.js` → SHA-256 `cabc519aaadb41d64d067c3b693023b433bf28971de6d0d51a90a3af48aa468f`, byte-identical (`cmp` exit 0) to retained actual `package/mod.js` and `served-consl.js`.

The supplied root observation associates these staged bytes with its actual browser + Deno contract run. This byte replay alone does not tie them to the eventual final source commit; that requires clone regeneration after stable source and Book SHAs arrive.
