import { lykn } from "lang/mod.js";
import { compileLykn } from "../../packages/browser/compiler.js";

const prefix = `(import "./foreign.js" (receive))
  (type (Receipt T) :constructors ((Issued :T value) Pending))`;
const arms = `((Receipt:Issued value) value) (Receipt:Pending 0)`;

function rejects(compile, source) {
  try { compile(source); } catch (error) {
    if (!String(error).includes("non-exhaustive match")) throw error;
    return;
  }
  throw new Error("expected an open subject rejection");
}

Deno.test("generic patterns require a real fallback for foreign and copied values", () => {
  for (const compile of [lykn, compileLykn]) {
    for (const source of [
      `${prefix} (match (receive) ${arms})`,
      `${prefix} (console:log (match (receive) ((Receipt:Issued value) value)))`,
      `${prefix} (bind alias (receive)) (match alias ${arms})`,
      `${prefix} (bind :any alias (receive)) (match alias ${arms})`,
      `${prefix} (bind alias (obj :tag "Issued" :value 42)) (match alias ${arms})`,
      `${prefix} (match (receive) ${arms} (_ :when true 0))`,
      `${prefix} (func run :args (:function receive) :body (match (receive) ${arms}))`,
    ]) rejects(compile, source);
    compile(`${prefix} (match (Receipt:Issued 42) ${arms})`);
    compile(`${prefix} (match (receive) ${arms} (fallback 7))`);
  }
});

Deno.test("a frozen generic owner survives exposure through a call, alias or attempted write", () => {
  const declaration = `${prefix} (bind (:Receipt :number) held (Receipt:Issued 42))`;
  for (const compile of [lykn, compileLykn]) {
    for (const effect of ['(receive held)', '(bind alias held) (receive alias)', '(Reflect:set held "tag" "Pending")']) {
      const start = `${declaration} ${effect}`;
      compile(`${start} (console:log (match held ${arms}))`);
      try {
        compile(`${start} (console:log (match held ((Receipt:Issued _) 1)))`);
      } catch (error) {
        if (!String(error).includes("Pending")) throw error;
        continue;
      }
      throw new Error("missing variant was accepted");
    }
  }
});

Deno.test("foreign generic shape reaches the explicit fallback", async () => {
  const directory = await Deno.makeTempDir();
  try {
    await Deno.copyFile(new URL("../fixtures/pg07-foreign.js", import.meta.url), `${directory}/foreign.js`);
    const source = `${prefix} (console:log (match (receive) ${arms} (_ 7)))`;
    for (const [index, compile] of [lykn, compileLykn].entries()) {
      const file = `${directory}/consumer-${index}.mjs`;
      await Deno.writeTextFile(file, compile(source));
      const result = await new Deno.Command(Deno.execPath(), {
        args: ["run", "--no-config", "--cached-only", file], stdout: "piped", stderr: "piped",
      }).output();
      if (result.code !== 0 || new TextDecoder().decode(result.stdout).trim() !== "7") {
        throw new Error(new TextDecoder().decode(result.stderr));
      }
    }
  } finally {
    await Deno.remove(directory, { recursive: true });
  }
});

Deno.test("the runnable open receipt example needs its fallback in nested position", async () => {
  const source = await Deno.readTextFile(new URL("../../examples/surface/open-receipt.lykn", import.meta.url));
  for (const compile of [lykn, compileLykn]) {
    compile(source);
    rejects(compile, source.replace('(_ "foreign")', ""));
  }
});
