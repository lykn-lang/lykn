# Current input replay — readiness only

Immutable90c own integrated bin70706b07…858eaa, Bookadf unchanged. New source-only
home /private/tmp/lykn-p12-a03-s04-readiness02 copies only committed prior
readiness01/provider01 project.json and packages, not old output. New empty
target/xdg-cache, DENO_DIR points to warm S02 CDC01 deno-cache. Strict literal
PATH is readiness02/target/tool plus pinned Deno/Cargo/system dirs; native which
npm node1/empty. No authored helper/orchestration/JSON logic or prohibited tool.

Actual producer cwd command `lykn dist`0, raw dist01.log. Nonmod's generated
metadata copied here unmodified: Deno entry/helper correct, npm mod fictional.
Four separate literal native `lykn compile` calls take committed readiness01
consumers/{base,nonmod,subpath,private}.lykn to readiness02/target/consumer/
same-name.js, each0. Consumer project.json only nodeModulesDir:manual;
package.json private/type/module and two0.0.1 dependencies, no imports/workspace/
lock override. Whole baseline dist base/nonmod copied via native cp-R.

From consumer cwd, each separate literal command is
`lykn run --cached-only --no-prompt --deny-net --deny-run NAME.js`, exact results:
base0/42, nonmod1 missing advertised mod.js, subpath1 not-exported ./helper,
private1 not-exported ./private.js from base. Native physical file checks for
base/private.js, nonmod/private.js and nonmod/nested/helper.js each0. Raw logs
here retain actual errors. Full-copy baseline is resolver evidence, not files
admission or repaired metadata. Original ignored home/logs/configs remain intact.
