set -euo pipefail
native="$1"
source="$2"
first="$3"
fresh="$4"
"$native" compile "$source" --adt-producer-profile frozen-outer-v2 --adt-producer-owner Reading --adt-producer-out-dir "$fresh" > "$fresh.first.log" 2>&1 &
one=$!
"$native" compile "$source" --adt-producer-profile frozen-outer-v2 --adt-producer-owner Reading --adt-producer-out-dir "$fresh" > "$fresh.second.log" 2>&1 &
two=$!
first_status=0
second_status=0
wait "$one" || first_status=$?
wait "$two" || second_status=$?
[[ "$first_status:$second_status" == 0:1 || "$first_status:$second_status" == 1:0 ]]
rg -q "File exists" "$fresh.first.log" "$fresh.second.log"
cmp "$first/mod.js" "$fresh/mod.js"
cmp "$first/mod.d.ts" "$fresh/mod.d.ts"
cmp "$first/package.json" "$fresh/package.json"
printf 'Two real concurrent writers: status %s/%s, intact artifact pair and manifest.\n' "$first_status" "$second_status"
