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
    '["method",[["Ada!","outer"],"body",["extra"],3,"receiver","receiver"],["get","leaf-default","later-default","pre","nested","before-await","after-call","after-await","tick-1","then-call","tick-2","settled"],1]',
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
        resetMacros();
        const hoistCases = [
          [
            "async-formal-hoist-baseline.lykn",
            '[["parameter","undefined","parameter"],["body-item","inner",["parameter","outer","outside-helper"],"body-item"]]\n',
          ],
          [
            "async-formal-hoist-function-var.lykn",
            '[["hoisted","item"],"hoisted","overwritten","parameter"]\n',
          ],
          [
            "async-formal-hoist-overlap.lykn",
            '[["parameter","hoisted","item"],"parameter","hoisted"]\n',
          ],
          ["async-formal-hoist-guard.lykn", '["returned","TypeError"]\n'],
          [
            "async-formal-hoist-duplicate.lykn",
            '["parameter","last","last"]\n',
          ],
          [
            "async-formal-hoist-catch-var.lykn",
            '["parameter","caught","inside","undefined"]\n',
          ],
          [
            "async-formal-hoist-typed-function.lykn",
            "TypeError inspect: arg 'item' expected string, got function\n",
          ],
          ["async-formal-hoist-sibling-shadow.lykn", '["parameter","var"]\n'],
          [
            "async-formal-hoist-patterns-and-loop.lykn",
            '["body",4,5,6,[],2,2,2,"parameter",[["parameter","undefined","undefined"],"source","property-default","array-default","init","test"]]\n',
          ],
          [
            "async-formal-hoist-for-pattern.lykn",
            '["from-loop",2,2,2,"parameter"]\n',
          ],
          ["async-formal-hoist-elision-rest.lykn", "[5,6,[8,9]]\n"],
          [
            "async-formal-hoist-for-header-in.lykn",
            '["parameter",true]\n',
          ],
          [
            "async-formal-hoist-nested-header-in.lykn",
            '["parameter",true]\n',
          ],
          [
            "async-formal-hoist-arrow-header-in.lykn",
            '["parameter",true]\n',
          ],
        ];
        for (const [filename, hoistExpected] of hoistCases) {
          resetMacros();
          const hoistSource = await Deno.readTextFile(
            new URL(
              `../../crates/lykn-cli/tests/fixtures/${filename}`,
              import.meta.url,
            ),
          );
          const compiled = compiler(hoistSource);
          if (
            [
              "async-formal-hoist-patterns-and-loop.lykn",
              "async-formal-hoist-for-pattern.lykn",
            ].includes(filename)
          ) {
            assertStringIncludes(compiled, "async function inspect(rawArg");
            assertStringIncludes(compiled, "let item");
            assertEquals(compiled.includes("var [item"), false);
          }
          await execute(compiled, hoistExpected);
        }
        resetMacros();
        for (
          const filename of [
            "async-formal-hoist-conflict.lykn",
            "async-formal-hoist-loop-conflict.lykn",
            "async-formal-hoist-var-expression.lykn",
            "async-formal-hoist-no-init-pattern.lykn",
            "async-formal-hoist-pattern-collision.lykn",
            "async-formal-hoist-nested-init-var.lykn",
            "async-formal-hoist-member-target.lykn",
          ]
        ) {
          resetMacros();
          const conflictSource = await Deno.readTextFile(
            new URL(
              `../../crates/lykn-cli/tests/fixtures/${filename}`,
              import.meta.url,
            ),
          );
          const conflict = await executeResult(compiler(conflictSource));
          assert(conflict.code !== 0);
          assertEquals(conflict.stdout, "");
          assertStringIncludes(conflict.stderr, "SyntaxError");
        }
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
    (kernel:var (object (alias :value local)) (obj :value name))
    (await (Promise:resolve (array name local)))))`)[0];
  const expanded = expandExpr(expression, new Set(["contact"]));
  const forms = Array.isArray(expanded) ? [...expanded] : [expanded];
  const callable = forms.pop();
  const program = read(`(const contact 5)
    (const read-name pending)
    (console:log (JSON:stringify (await (read-name (object (contact (object (name "fragment"))))))))`);
  program[1].values[2] = callable;
  const javascript = compile([...forms, ...program]);
  assertStringIncludes(javascript, "let local");
  assertEquals(javascript.includes("var local"), false);
  await execute(javascript, '["fragment","fragment"]\n');
});
