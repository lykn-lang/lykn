import { assert, assertEquals, assertStringIncludes } from "jsr:@std/assert";
import { expandExpr, lykn, read } from "lang/mod.js";
import { compile } from "lang/compiler.js";
import { resetMacros } from "lang/expander.js";
import { compileLykn as browserCompileLykn } from "browser/compiler.js";

async function execute(source, expected) {
  const { code, stdout, stderr } = await executeResult(source);
  assertEquals(code, 0, stderr);
  assertEquals(stderr, "");
  assertEquals(stdout, expected);
}

async function executeResult(source) {
  const directory = await Deno.makeTempDir({ prefix: "lykn-async-formals-" });
  const path = `${directory}/output.mjs`;
  try {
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
    return {
      code: result.code,
      stdout: decoder.decode(result.stdout),
      stderr: decoder.decode(result.stderr),
    };
  } finally {
    await Deno.remove(directory, { recursive: true });
  }
}

Deno.test("async typed formal boundaries keep native promise and setup ordering", async (t) => {
  // The shared witness intentionally shadows an outer name in the callable body.
  const source = await Deno.readTextFile(
    new URL(
      "../../crates/lykn-cli/tests/fixtures/async-formal-boundaries.lykn",
      import.meta.url,
    ),
  );
  const expected = [
    '["method",[["Ada!","outer"],"body",["extra"],3,"receiver"],["get","leaf-default","later-default","pre","nested","before-await","after-call","after-await","tick-1","then-call","tick-2","settled"],1]',
    '["fn","anon",["fn-body","after-fn"],1]',
    '["selector","Error",true,["throw-get","returned-promise"]]',
    '["guard","TypeError",false,["leaf-default","later-default","returned-promise"]]',
    '["held",[7,"hoisted","outer-held"]]',
  ].join("\n") + "\n";

  for (
    const [name, compiler] of [["public", lykn], [
      "browser",
      browserCompileLykn,
    ]]
  ) {
    await t.step(name, async () => {
      resetMacros();
      try {
        await execute(compiler(source), expected);
      } finally {
        resetMacros();
      }
    });
  }
});

Deno.test("async formal await keeps its early error while nested async defaults remain admitted", async () => {
  const invalid = await Deno.readTextFile(
    `${Deno.cwd()}/test/fixtures/async-await-default-control.lykn`,
  );
  const nested = await Deno.readTextFile(
    `${Deno.cwd()}/test/fixtures/async-nested-default-control.lykn`,
  );
  for (const compiler of [lykn, browserCompileLykn]) {
    resetMacros();
    try {
      const rejected = await executeResult(compiler(invalid));
      assert(rejected.code !== 0);
      assertEquals(rejected.stdout, "");
      assertStringIncludes(rejected.stderr, "SyntaxError");
      await execute(compiler(nested), '["Ada",7]\n');
    } finally {
      resetMacros();
    }
  }
});

Deno.test("async nested formal fragment preserves await in the original async callable", async () => {
  const expression = read(`(async (fn
    ((object (alias :object contact (object :any name))))
    (await (Promise:resolve name))))`)[0];
  const expanded = expandExpr(expression, new Set(["contact"]));
  const forms = Array.isArray(expanded) ? [...expanded] : [expanded];
  const callable = forms.pop();
  const program = read(`(const contact 5)
    (const read-name pending)
    (console:log (await (read-name (object (contact (object (name "fragment")))))))`);
  program[1].values[2] = callable;
  await execute(compile([...forms, ...program]), "fragment\n");
});
