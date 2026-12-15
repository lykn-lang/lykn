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
            { pattern: true },
          ],
          [
            "async-formal-hoist-for-pattern.lykn",
            '["from-loop",2,2,2,"parameter"]\n',
            { pattern: true },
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
          [
            "async-formal-catch-scalar-pattern-loop.lykn",
            '[["entry","parameter","parameter"],["bare","initial"],["pattern","pattern",7],["catch-exit","loop-init","parameter"],["body-exit","parameter",7,"parameter"]]\n',
            { staged: true },
          ],
          [
            "async-formal-duplicate-function-kinds.lykn",
            '[["last","choose","parameter"],"last","parameter","[object AsyncFunction]"]\n',
            { staged: true, dead: true },
          ],
          [
            "async-formal-catch-and-function.lykn",
            '[["hoist","winner","parameter"],["inside","written","parameter"],["after","winner","parameter"]]\n',
            { staged: true, dead: true },
          ],
          [
            "async-formal-distinct-function-runtime-names.lykn",
            '[["last-dashed","camel","argument"],"last-dashed","camel","chooseOne","chooseOne__lykn0"]\n',
            { staged: true, dead: true },
          ],
          [
            "async-formal-duplicate-var-runtime-name.lykn",
            '[["last-dashed","chooseOne",null,"argument"],"last-dashed","chooseOne","set"]\n',
            { held: true },
          ],
          [
            "async-formal-catch-var-runtime-name.lykn",
            '[["dashed","chooseOne",null,"argument","set"],"dashed","chooseOne",null]\n',
            { held: true },
          ],
        ];
        for (const [filename, hoistExpected, checks = {}] of hoistCases) {
          resetMacros();
          const hoistSource = await Deno.readTextFile(
            new URL(
              `../../crates/lykn-cli/tests/fixtures/${filename}`,
              import.meta.url,
            ),
          );
          const compiled = compiler(hoistSource);
          if (checks.pattern) {
            assertStringIncludes(compiled, "async function inspect(rawArg");
            assertStringIncludes(compiled, "let item");
            assertEquals(compiled.includes("var [item"), false);
          }
          if (checks.staged) {
            assertStringIncludes(compiled, "async function inspect(rawArg");
          }
          if (checks.dead) {
            assertStringIncludes(compiled, "if (false)");
          }
          if (checks.held) {
            assertStringIncludes(compiled, "async function inspect({selection");
            assertEquals(compiled.includes("if (false)"), false);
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
            "async-formal-catch-pattern-conflict.lykn",
            "async-formal-duplicate-function-invalid-earlier.lykn",
          ]
        ) {
          resetMacros();
          const conflictSource = await Deno.readTextFile(
            new URL(
              `../../crates/lykn-cli/tests/fixtures/${filename}`,
              import.meta.url,
            ),
          );
          const compiled = compiler(conflictSource);
          if (
            filename === "async-formal-duplicate-function-invalid-earlier.lykn"
          ) {
            assertStringIncludes(compiled, "async function inspect(rawArg");
            assertStringIncludes(compiled, "if (false)");
          }
          const conflict = await executeResult(compiled);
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
    (try
      (throw "caught")
      (catch local (kernel:var local "caught-write")))
    (func choose :args () :body "first")
    (async (func choose :args () :body "last"))
    (await (Promise:resolve (array name local (await (choose)))))))`)[0];
  const expanded = expandExpr(expression, new Set(["contact"]));
  const forms = Array.isArray(expanded) ? [...expanded] : [expanded];
  const callable = forms.pop();
  const program = read(`(const contact 5)
    (const read-name pending)
    (console:log (JSON:stringify (await (read-name (object (contact (object (name "fragment"))))))))`);
  program[1].values[2] = callable;
  const javascript = compile([...forms, ...program]);
  assertStringIncludes(javascript, "let local");
  assertStringIncludes(javascript, "if (false)");
  assertEquals(javascript.includes("var local"), false);
  await execute(javascript, '["fragment","fragment","last"]\n');
});
