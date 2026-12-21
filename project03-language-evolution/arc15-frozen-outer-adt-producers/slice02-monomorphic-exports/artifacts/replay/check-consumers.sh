set -euo pipefail
native="$1"
baseline="$2"
root="$3"
cd "$root"
mkdir -p target/f1-export-trial
"$native" check outcome.lykn --adt-producer-profile frozen-outer-v2 --adt-producer-owner Outcome
"$native" compile outcome.lykn --adt-producer-profile frozen-outer-v2 --adt-producer-owner Outcome --adt-producer-out-dir target/f1-export-trial/producer
deno check --cached-only --no-config frozen-consumer.ts
outcome=$(deno run --cached-only --no-config frozen-consumer.ts)
test "$outcome" = '3 4 false'
printf 'Book consumer: %s\n' "$outcome"
cp frozen-consumer.ts frozen-consumer-bad.ts
printf '\nbefore.count = 4;\n' >> frozen-consumer-bad.ts
if deno check --cached-only --no-config frozen-consumer-bad.ts > book-readonly.log 2>&1; then exit 1; fi
rg 'TS2540.*count' book-readonly.log
cd consumers
mkdir -p node_modules/@lykn-trial ordinary default-control target/lykn/dist
produce() {
  "$native" compile "$root/mixed-reading.lykn" --adt-producer-profile frozen-outer-v2 --adt-producer-owner Reading "$@"
}
produce --adt-producer-out-dir node_modules/@lykn-trial/frozen-outer
produce --adt-producer-out-dir separate
produce --strip-assertions --adt-producer-out-dir stripped
"$native" compile "$root/mixed-reading.lykn" -o ordinary/mod.js
"$baseline" compile "$root/mixed-reading.lykn" -o default-control/mod.js
cmp ordinary/mod.js default-control/mod.js
cmp ordinary/mod.d.ts default-control/mod.d.ts
cmp stripped/mod.d.ts node_modules/@lykn-trial/frozen-outer/mod.d.ts
node runtime.mjs
deno run --cached-only --no-config --node-modules-dir=manual runtime.mjs
deno check --cached-only --no-config --node-modules-dir=manual strict.ts
deno run --cached-only --no-config --node-modules-dir=manual strict.ts
if deno check --cached-only --no-config --node-modules-dir=manual readonly-rejected.ts > readonly-rejected.log 2>&1; then exit 1; fi
rg 'TS2540.*measurement' readonly-rejected.log
if deno check --cached-only --no-config --node-modules-dir=manual owner-rejected.ts > owner-rejected.log 2>&1; then exit 1; fi
rg 'TS(2322|2741)' owner-rejected.log
deno eval 'import {Reading} from "./stripped/mod.js"; const sample=Reading.Recorded({count:1}); if (!Object.isFrozen(sample) || !Object.isFrozen(Reading.Missing)) throw Error("strip changed outer freezing"); console.log("stripped freezing preserved");'
private=node_modules/@lykn-trial/frozen-outer
before=$(shasum -a 256 "$private"/mod.js "$private"/mod.d.ts "$private"/package.json)
if produce --adt-producer-out-dir "$private" > existing.log 2>&1; then exit 1; fi
test "$before" = "$(shasum -a 256 "$private"/mod.js "$private"/mod.d.ts "$private"/package.json)"
if produce --adt-producer-out-dir target/lykn/dist/probe > reserved.log 2>&1; then exit 1; fi
test ! -e target/lykn/dist/probe
if "$native" compile "$root/frozen-collision.lykn" --adt-producer-profile frozen-outer-v2 --adt-producer-owner Reading --adt-producer-out-dir collision > collision.log 2>&1; then exit 1; fi
rg '__lykn_adt_v2_case_Reading_Recorded' collision.log
test ! -e collision
deno eval 'const manifest = JSON.parse(Deno.readTextFileSync(Deno.args[0])); const conditions = manifest.exports["."]; if (manifest.private !== true || manifest.type !== "module" || Object.keys(conditions).join(",") !== "types,import" || conditions.types !== "./mod.d.ts" || conditions.import !== "./mod.js") throw Error("unexpected package manifest");' "$private/package.json"
cat "$private/package.json"
printf 'Artifact isolation and default byte control succeeded.\n'
