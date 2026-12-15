import {
  assert,
  assertEquals,
  assertStringIncludes,
  assertThrows,
} from "jsr:@std/assert";
import { expandExpr, lykn, read } from "lang/mod.js";
import { compile } from "lang/compiler.js";
import { resetMacros } from "lang/expander.js";
import { compileLykn as browserCompileLykn } from "browser/compiler.js";

async function execute(source) {
  const directory = await Deno.makeTempDir({
    prefix: "lykn-generator-formals-",
  });
  try {
    const path = `${directory}/output.mjs`;
    await Deno.writeTextFile(path, `${source}\n`);
    const result = await new Deno.Command(Deno.execPath(), {
      args: [
        "run",
        "--no-config",
        "--no-prompt",
        "--no-npm",
        "--cached-only",
        path,
      ],
      cwd: directory,
      stdout: "piped",
      stderr: "piped",
    }).output();
    const decoder = new TextDecoder();
    assertEquals(result.code, 0, decoder.decode(result.stderr));
    assertEquals(decoder.decode(result.stderr), "");
    return decoder.decode(result.stdout);
  } finally {
    await Deno.remove(directory, { recursive: true });
  }
}

const fixture = (name) =>
  Deno.readTextFile(
    new URL(`../../crates/lykn-cli/tests/fixtures/${name}`, import.meta.url),
  );

Deno.test("generator typed object formals preserve call and resume boundaries", async (t) => {
  const source = await fixture("generator-formal-boundaries.lykn");
  const keySource = await fixture("generator-computed-key.lykn");
  for (
    const [name, compiler] of [["public", lykn], [
      "browser",
      browserCompileLykn,
    ]]
  ) {
    await t.step(name, async () => {
      resetMacros();
      try {
        const unsafeFormal = `(kernel:function* witness
            ((rest (object (alias (computed (++ Array:isArray)) value))))
            (yield value))`;
        const unsafeCatch = `(kernel:try
          (throw (object (nested (object))))
          (catch (object (nested (default
            (object (alias (computed (++ Array:isArray)) value)) (object))))
            (console:log value)))`;
        assertThrows(
          () => compiler(unsafeFormal),
          Error,
          "host-contract v2: write to protected slot Array.isArray",
        );
        resetMacros();
        assertThrows(
          () => compiler(unsafeCatch),
          Error,
          "host-contract v2: write to protected slot Array.isArray",
        );
        resetMacros();
        const localFormal = `(kernel:function* witness
          (Array (rest (object (alias (computed (kernel:= Array:isArray (obj))) value))))
          (yield value))
          (bind local (obj :isArray 1))
          (bind iterator (witness local))
          (console:log (JSON:stringify (array (typeof local:isArray) (iterator:next))))`;
        assertEquals(
          await execute(compiler(localFormal)),
          '["object",{"done":false}]\n',
        );
        resetMacros();
        const generated = compiler(source);
        assertStringIncludes(generated, "function* readLeaf(rawArg");
        assertStringIncludes(generated, "async function* readAsync(rawArg");
        assertStringIncludes(generated, '"length"');
        const observed = JSON.parse(await execute(generated));
        assertEquals(observed, [
          "get",
          "get",
          "get",
          [
            "created",
            1,
            1,
            1,
            "[object GeneratorFunction]",
            "[object AsyncGeneratorFunction]",
            true,
          ],
          ["sync-error", true],
          ["async-error", true],
          ["null-at-call", "TypeError"],
          ["cancel", { value: "done", done: true }],
          "pre",
          "pre",
          ["first", { value: 10, done: false }, { value: 20, done: false }, {
            value: 11,
            done: false,
          }, { value: 21, done: false }],
          ["copy", { value: [10, "receiver", 2, true], done: false }],
          ["guard", "TypeError"],
          "async-pre",
          ["async", true, { value: 10, done: false }],
          ["async-guard", "TypeError"],
        ]);
        resetMacros();
        assertEquals(await execute(compiler(keySource)), '["selected",42]\n');
        resetMacros();
        const holds = compiler(await fixture("generator-formal-holds.lykn"));
        assertEquals(holds.includes("rawArg"), false);
        assertEquals(
          await execute(holds),
          '[{"value":1,"done":false},{"value":2,"done":false},{"value":3,"done":false},{"value":9,"done":false}]\n',
        );
        resetMacros();
        const own = compiler(await fixture("generator-own-property.lykn"));
        assertStringIncludes(own, "function* staged(rawArg");
        assertEquals(await execute(own), '[[],{"value":4,"done":false}]\n');
      } finally {
        resetMacros();
      }
    });
  }
});

Deno.test("generator typed object fragment stages its original callable", async () => {
  resetMacros();
  try {
    const expression = read(`(genfn
      ((object (alias :object selection (object :any leaf))))
      (yield leaf))`)[0];
    const expanded = expandExpr(expression, new Set(["selection"]));
    const forms = Array.isArray(expanded) ? [...expanded] : [expanded];
    const callable = forms.pop();
    const program = read(`(const selection 5)
      (const read-leaf pending)
      (const iterator (read-leaf (object (selection (object (leaf "fragment"))))))
      (console:log (JSON:stringify (iterator:next)))`);
    program[1].values[2] = callable;
    const generated = compile([...forms, ...program]);
    assertStringIncludes(generated, "function* (rawArg");
    assertEquals(
      await execute(generated),
      '{"value":"fragment","done":false}\n',
    );
  } finally {
    resetMacros();
  }
});
