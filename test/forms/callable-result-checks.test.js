import { assertEquals, assertThrows } from "jsr:@std/assert";
import { compileLykn } from "browser/compiler.js";
import { lykn } from "lang/mod.js";

const source = `
  (bind trace #a())
  (func checked :args (:any value)
    :pre (do (trace:push "pre") true)
    :returns :number
    :post (do (trace:push "post") (= ~ 42))
    :body (trace:push "body") value)
  (func plain :args (:any value) :returns :number :body value)
  (func broad :args () :returns :any :body 42)
  (func empty :args () :returns :void :body (trace:push "void"))
  (func selected
    (:args (:number value) :pre (do (trace:push "multi-pre") true)
      :returns :number :post (do (trace:push "multi-post") (= ~ 42))
      :body (trace:push "multi-body") value)
    (:args (:string value) :body value))
  (func unguarded
    (:args (:number value) :returns :number :post true :body (JSON:stringify value))
    (:args (:string value) :body value))
  (func settled :args () :returns :number
    :post (do (trace:push "tail-post") (= ~ 42))
    :body (try 42 (finally (trace:push "finally"))))
  (bind good (checked 42))
  (try (checked "wrong") (catch error
    (if (not (instanceof error TypeError)) (throw error))
    (trace:push "TypeError")))
  (bind multi (selected 42))
  (bind fallback (selected "fallback"))
  (bind tail (settled))
  (empty)
  (console:log (JSON:stringify (array good multi fallback tail (broad) (unguarded 42) trace)))
`;

Deno.test("callable result checks preserve body, guard, post and tail order", async () => {
  for (const compile of [lykn, compileLykn]) {
    const directory = await Deno.makeTempDir({ prefix: "lykn-result-checks-" });
    try {
      const path = `${directory}/probe.mjs`;
      await Deno.writeTextFile(path, compile(source));
      const result = await new Deno.Command(Deno.execPath(), {
        args: ["run", "--no-config", "--cached-only", "--no-prompt", path],
        cwd: directory,
        stdout: "piped",
        stderr: "piped",
      }).output();
      const decode = (bytes) => new TextDecoder().decode(bytes);
      assertEquals(result.code, 0, decode(result.stderr));
      assertEquals(decode(result.stdout).trim(), JSON.stringify([
        42, 42, "fallback", 42, 42, "42",
        ["pre", "body", "post", "pre", "body", "TypeError",
          "multi-pre", "multi-body", "multi-post", "finally", "tail-post", "void"],
      ]));
    } finally {
      await Deno.remove(directory, { recursive: true });
    }
  }
});

Deno.test("statement-only function results remain diagnostic", () => {
  for (const compile of [lykn, compileLykn]) {
    for (const source of [
      "(func missing :returns :number :body (while false 1))",
      "(func missing :post true :body (while false 1))",
    ]) {
      assertThrows(() => compile(source), Error, "statement-only");
    }
  }
});
